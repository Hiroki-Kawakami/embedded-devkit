/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The RPC client. One request is in flight at a time; a response whose uid is
 * not that of the request is dropped rather than given to the next caller.
 */

use alloc::vec::Vec;
use core::ops::Range;
use core::sync::atomic::{AtomicU32, Ordering};

use devkit::executor::timeout;
use devkit::hal::gpio::OutputPin;
use devkit::hal::sdmmc::Host;
use devkit::hal::{Error, Result};
use devkit::sync::{Mutex, Signal};
use devkit::time::Duration;
use devkit::{error, warn};

use crate::proto::pb::{Encode, Message};
use crate::proto::{Rpc, RpcId, RpcPayload, RpcType};
use crate::transport::Transport;
use crate::wire::{self, If};

pub const TIMEOUT: Duration = Duration::from_secs(5);

const TLV_HEADER_LEN: usize = 3 + wire::SERIAL_EP_RSP.len() + 3;

pub struct Response {
    data: Vec<u8>,
    message: Range<usize>,
}

struct Assembly {
    data: Vec<u8>,
    overflow: bool,
}

pub struct Client {
    uid: Mutex<u32>,
    pending: AtomicU32,
    response: Signal<Response>,
    assembly: Mutex<Assembly>,
}

impl Client {
    pub fn new() -> Self {
        Self {
            uid: Mutex::new(0),
            pending: AtomicU32::new(0),
            response: Signal::new(),
            assembly: Mutex::new(Assembly { data: Vec::new(), overflow: false }),
        }
    }

    /// `pick` takes the result out of the payload of the response; `None`
    /// there is `Bus`. `Unsupported` if the coprocessor does not know the
    /// request.
    pub async fn call<T, H: Host, P: OutputPin>(
        &self,
        transport: &Transport<H, P>,
        id: RpcId,
        payload: Option<RpcPayload<'_>>,
        wait: Duration,
        pick: impl FnOnce(&RpcPayload<'_>) -> Option<Result<T>>,
    ) -> Result<T> {
        let mut uid = self.uid.lock_async().await;
        *uid = uid.wrapping_add(1).max(1);
        let request = Rpc { msg_type: RpcType::Req, msg_id: id, uid: *uid, payload };
        let mut buffer = alloc::vec![0; TLV_HEADER_LEN + request.encoded_len()];
        request.encode(&mut buffer[TLV_HEADER_LEN..]);

        self.response.try_take();
        self.pending.store(*uid, Ordering::Release);
        let response = match send_serial(transport, &mut buffer).await {
            Ok(()) => match timeout(wait, self.response.wait_async()).await {
                Ok(response) => Ok(response),
                Err(_) => {
                    error!("no response to request {}", id.0);
                    Err(Error::Timeout)
                }
            },
            Err(error) => Err(error),
        };
        self.pending.store(0, Ordering::Release);
        drop(uid);

        let response = response?;
        let rpc = Rpc::decode(&response.data[response.message.clone()]).map_err(|_| Error::Bus)?;
        if rpc.msg_id == RpcId::Resp_Base {
            return Err(Error::Unsupported);
        }
        rpc.payload.as_ref().and_then(pick).unwrap_or(Err(Error::Bus))
    }

    /// On the receiving thread. `on_event` gets the events of the coprocessor.
    pub fn on_serial(&self, payload: &[u8], flags: u8, on_event: impl FnOnce(&Rpc<'_>)) {
        let mut assembly = self.assembly.lock();
        if !assembly.overflow {
            if assembly.data.len() + payload.len() > wire::MAX_SERIAL {
                assembly.overflow = true;
            } else {
                assembly.data.extend_from_slice(payload);
            }
        }
        if flags & wire::FLAG_MORE_FRAGMENT != 0 {
            return;
        }
        if assembly.overflow {
            warn!("an RPC message over {} bytes dropped", wire::MAX_SERIAL);
            assembly.data.clear();
        } else {
            let data = core::mem::take(&mut assembly.data);
            if let Some(mut data) = self.deliver(data, on_event) {
                data.clear();
                assembly.data = data;
            }
        }
        assembly.overflow = false;
    }

    /// Gives the buffer back unless it went to a caller.
    fn deliver(&self, data: Vec<u8>, on_event: impl FnOnce(&Rpc<'_>)) -> Option<Vec<u8>> {
        let p = &data;
        if p.len() < TLV_HEADER_LEN || p[0] != wire::SERIAL_TLV_EP {
            return Some(data);
        }
        let at = 3 + usize::from(u16::from_le_bytes([p[1], p[2]]));
        if at + 3 > p.len() || p[at] != wire::SERIAL_TLV_DATA {
            return Some(data);
        }
        let len = usize::from(u16::from_le_bytes([p[at + 1], p[at + 2]]));
        let message = at + 3..at + 3 + len;
        if len == 0 || message.end > p.len() {
            return Some(data);
        }
        let Ok(rpc) = Rpc::decode(&p[message.clone()]) else {
            warn!("an RPC message that does not decode dropped");
            return Some(data);
        };
        if rpc.msg_type == RpcType::Event {
            on_event(&rpc);
            return Some(data);
        }
        if rpc.msg_type == RpcType::Resp && rpc.uid != 0 && rpc.uid == self.pending.load(Ordering::Acquire) {
            self.pending.store(0, Ordering::Release);
            self.response.signal(Response { data, message });
            return None;
        }
        warn!("a stale response {} dropped", rpc.msg_id.0);
        Some(data)
    }
}

async fn send_serial<H: Host, P: OutputPin>(transport: &Transport<H, P>, buffer: &mut [u8]) -> Result<()> {
    if buffer.len() > wire::MAX_SERIAL {
        return Err(Error::InvalidArgument);
    }
    let len = buffer.len() - TLV_HEADER_LEN;
    let endpoint = wire::SERIAL_EP_RSP;
    buffer[0] = wire::SERIAL_TLV_EP;
    buffer[1..3].copy_from_slice(&(endpoint.len() as u16).to_le_bytes());
    buffer[3..3 + endpoint.len()].copy_from_slice(endpoint);
    let at = 3 + endpoint.len();
    buffer[at] = wire::SERIAL_TLV_DATA;
    buffer[at + 1..at + 3].copy_from_slice(&(len as u16).to_le_bytes());

    let mut chunks = buffer.chunks(wire::MAX_PAYLOAD).peekable();
    while let Some(chunk) = chunks.next() {
        let flags = if chunks.peek().is_some() { wire::FLAG_MORE_FRAGMENT } else { 0 };
        transport.send(If::Serial, flags, chunk).await?;
    }
    Ok(())
}

/// The status of a response, an `esp_err_t`.
pub fn status(code: i32) -> Result<()> {
    if code == 0 {
        Ok(())
    } else {
        error!("the coprocessor failed with 0x{code:x}");
        Err(Error::Bus)
    }
}
