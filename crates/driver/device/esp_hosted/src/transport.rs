/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The SDIO link to the coprocessor: a thread that sends queued packets as the
 * coprocessor has buffers for them, and one that reads what it signals.
 */

use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::ptr::NonNull;
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use devkit::device::netif::{Frame, TransmitError};
use devkit::executor::{block_on, sleep, timeout};
use devkit::hal::gpio::OutputPin;
use devkit::hal::sdio::Card;
use devkit::hal::sdmmc::{Buffer, CardInterrupt, Config, Host, SharedHost};
use devkit::hal::{Error, Result};
use devkit::heap::Caps;
use devkit::sync::{Mutex, OnceLock, Receiver, Semaphore, Sender, Signal, Spinlock, channel};
use devkit::thread;
use devkit::time::{Duration, Instant};
use devkit::{error, info, warn};

use crate::wire::{self, Header, If};

const FUNCTION: u8 = 1;
const BLOCK: usize = 512;
const TX_BUF_NUM: usize = 8;
const CONTROL_BUF_NUM: usize = 4;
/// The last receive buffers of the coprocessor, which data leaves to control
/// packets.
const CONTROL_TOKENS: u32 = 2;
const RX_STREAM_MAX: usize = 32 * 1024;
const RX_BUF_NUM: usize = 4;
const PRIORITY: u32 = 20;
const STACK_SIZE: usize = 8192;
/// The coprocessor raises no interrupt when it frees receive buffers, so the
/// sender polls for them.
const TOKEN_POLL: Duration = Duration::from_micros(300);
const INIT_TIMEOUT: Duration = Duration::from_secs(5);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(4);
const CONNECT_RETRY: Duration = Duration::from_millis(100);
const RESET_PULSE: Duration = Duration::from_millis(10);
const START_ATTEMPTS: usize = 3;
const STATUS_LEN: usize = (wire::REG_PKT_LEN - wire::REG_TOKEN_RDATA + 4) as usize;
const ERROR_BACKOFF: Duration = Duration::from_millis(10);
const LOG_LINE: usize = 256;

pub fn padded(len: usize) -> usize {
    len.div_ceil(BLOCK) * BLOCK
}

/// Where received packets go, on the receiving thread.
pub trait Receivers: Send + Sync {
    fn serial(&self, payload: &[u8], flags: u8);

    fn station(&self, frame: Frame);

    /// A station frame can be queued again after `Busy`.
    fn transmit_ready(&self);
}

struct Item {
    buffer: Buffer,
    len: usize,
    control: bool,
}

struct Lane {
    free_tx: Sender<Buffer>,
    free_rx: Receiver<Buffer>,
    queue_tx: Sender<Item>,
    queue_rx: Receiver<Item>,
}

impl Lane {
    // DMA out of PSRAM costs about half again per block written, so what is
    // sent stays in internal memory; what is received barely notices.
    fn new<H: Host>(host: &SharedHost<H>, count: usize) -> Result<Self> {
        let (free_tx, free_rx) = channel(count);
        let (queue_tx, queue_rx) = channel(count);
        for _ in 0..count {
            let buffer = host.layout().allocate(padded(wire::BUF_SIZE), Caps::INTERNAL).map_err(|_| no_memory())?;
            let _ = free_tx.try_send(buffer);
        }
        Ok(Self { free_tx, free_rx, queue_tx, queue_rx })
    }
}

/// A receive buffer whose station frames may be kept: it is read into again
/// once all of them are dropped.
struct RxBuf {
    buffer: Spinlock<Option<Buffer>>,
    index: usize,
    holds: AtomicU32,
    free: Sender<usize>,
}

impl RxBuf {
    fn release(&self) {
        if self.holds.fetch_sub(1, Ordering::AcqRel) == 1 {
            let _ = self.free.try_send(self.index);
        }
    }
}

struct Started {
    threads: bool,
}

pub struct Transport<H, P> {
    host: Arc<SharedHost<H>>,
    slot: Config,
    reset: Mutex<P>,
    card: Spinlock<Option<Arc<Card<H>>>>,
    linked: Signal<()>,
    receivers: OnceLock<Arc<dyn Receivers>>,
    control: OnceLock<Lane>,
    data: OnceLock<Lane>,
    pending: Semaphore,
    start: Mutex<Started>,
    ready: AtomicBool,
    init: Signal<()>,
    ext_caps: AtomicU32,
    tokens: AtomicU32,
    tx_count: AtomicU32,
    rx_bytes: AtomicU32,
    /// A station frame found no buffer.
    data_waiting: AtomicBool,
}

impl<H: Host, P: OutputPin> Transport<H, P> {
    pub fn new(host: Arc<SharedHost<H>>, slot: Config, reset: P) -> Self {
        Self {
            host,
            slot,
            reset: Mutex::new(reset),
            card: Spinlock::new(None),
            linked: Signal::new(),
            receivers: OnceLock::new(),
            control: OnceLock::new(),
            data: OnceLock::new(),
            pending: Semaphore::new(0, (TX_BUF_NUM + CONTROL_BUF_NUM) as u32),
            start: Mutex::new(Started { threads: false }),
            ready: AtomicBool::new(false),
            init: Signal::new(),
            ext_caps: AtomicU32::new(0),
            tokens: AtomicU32::new(0),
            tx_count: AtomicU32::new(0),
            rx_bytes: AtomicU32::new(0),
            data_waiting: AtomicBool::new(false),
        }
    }

    pub fn set_receivers(&self, receivers: Arc<dyn Receivers>) {
        let _ = self.receivers.set(receivers);
    }

    pub fn ready(&self) -> bool {
        self.ready.load(Ordering::Acquire)
    }

    /// `wire::EXT_CAP_*` that the coprocessor advertised.
    pub fn ext_caps(&self) -> u32 {
        self.ext_caps.load(Ordering::Acquire)
    }

    /// Resets the coprocessor and returns once it reported that it is up. Does
    /// nothing if it is up.
    pub async fn start(self: &Arc<Self>) -> Result<()> {
        let mut started = self.start.lock_async().await;
        if self.ready() {
            return Ok(());
        }
        if !started.threads {
            let _ = self.control.set(Lane::new(&self.host, CONTROL_BUF_NUM)?);
            let _ = self.data.set(Lane::new(&self.host, TX_BUF_NUM)?);
            self.spawn("hosted_tx", |this| block_on(this.send_loop()))?;
            let receive = Receive::new(&self.host)?;
            self.spawn("hosted_rx", move |this| block_on(this.receive_loop(receive)))?;
            started.threads = true;
        }
        for _ in 0..START_ATTEMPTS {
            self.ready.store(false, Ordering::Release);
            self.rx_bytes.store(0, Ordering::Relaxed);
            self.tx_count.store(0, Ordering::Relaxed);
            self.tokens.store(0, Ordering::Relaxed);
            self.ext_caps.store(0, Ordering::Relaxed);
            self.init.try_take();
            let card = match self.connect().await {
                Ok(card) => card,
                Err(error) => {
                    warn!("the coprocessor does not respond: {error:?}");
                    continue;
                }
            };
            if let Err(error) = card.write_byte(FUNCTION, wire::REG_H2S_INT, 1 << wire::H2S_OPEN_DATA_PATH).await {
                warn!("opening the data path: {error:?}");
            }
            self.card.with(|slot| *slot = Some(card));
            self.linked.signal(());
            if timeout(INIT_TIMEOUT, self.init.wait_async()).await.is_ok() {
                return Ok(());
            }
            warn!("no INIT event from the coprocessor");
        }
        Err(Error::Timeout)
    }

    fn spawn(self: &Arc<Self>, name: &str, f: impl FnOnce(Arc<Self>) + Send + 'static) -> Result<()> {
        let this = self.clone();
        thread::Builder::new()
            .name(name)
            .priority(PRIORITY)
            .stack_size(STACK_SIZE)
            .spawn(move || f(this))
            .map(|_| ())
            .map_err(|_| no_memory())
    }

    async fn connect(&self) -> Result<Arc<Card<H>>> {
        {
            let mut reset = self.reset.lock_async().await;
            reset.set(false).await?;
            sleep(RESET_PULSE).await;
            reset.set(true).await?;
        }
        let deadline = Instant::now() + CONNECT_TIMEOUT;
        loop {
            match self.init_card().await {
                Ok(card) => return Ok(Arc::new(card)),
                Err(error) if Instant::now() >= deadline => return Err(error),
                Err(_) => sleep(CONNECT_RETRY).await,
            }
        }
    }

    async fn init_card(&self) -> Result<Card<H>> {
        let mut card = Card::init(self.host.clone(), self.slot).await?;
        card.enable_function(FUNCTION).await?;
        card.enable_interrupts(1 << FUNCTION).await?;
        card.set_block_size(0, BLOCK as u16).await?;
        card.set_block_size(FUNCTION, BLOCK as u16).await?;
        Ok(card)
    }

    fn lane(&self, if_type: If) -> &Lane {
        let lane = if if_type.is_control() { &self.control } else { &self.data };
        match lane.get() {
            Some(lane) => lane,
            None => unreachable!(),
        }
    }

    /// Copies `data`, waiting for a buffer. Before the link is up, only the
    /// private events of the link go.
    pub async fn send(&self, if_type: If, flags: u8, data: &[u8]) -> Result<()> {
        if data.len() > wire::MAX_PAYLOAD {
            return Err(Error::InvalidArgument);
        }
        if (!self.ready() && if_type != If::Priv) || self.control.get().is_none() {
            return Err(Error::Closed);
        }
        let lane = self.lane(if_type);
        let Some(buffer) = lane.free_rx.recv_async().await else { return Err(Error::Closed) };
        self.queue(buffer, if_type, flags, data);
        Ok(())
    }

    /// Copies a station frame, if there is a buffer for it.
    pub fn try_send(&self, data: &[u8]) -> core::result::Result<(), TransmitError> {
        if !self.ready() || data.len() > wire::MAX_PAYLOAD {
            return Err(TransmitError::Down);
        }
        let lane = self.lane(If::Sta);
        let Some(buffer) = lane.free_rx.try_recv() else {
            self.data_waiting.store(true, Ordering::Release);
            return Err(TransmitError::Busy);
        };
        self.queue(buffer, If::Sta, 0, data);
        Ok(())
    }

    fn queue(&self, mut buffer: Buffer, if_type: If, flags: u8, data: &[u8]) {
        let bytes = buffer.bytes_mut();
        let header = Header { if_type: if_type as u8, flags, len: data.len() as u16, offset: wire::HEADER_LEN as u16, pkt_type: 0 };
        header.write(bytes);
        bytes[wire::HEADER_LEN..wire::HEADER_LEN + data.len()].copy_from_slice(data);
        let item = Item { buffer, len: wire::HEADER_LEN + data.len(), control: if_type.is_control() };
        if let Err(item) = self.lane(if_type).queue_tx.try_send(item) {
            self.free(item.buffer, item.control);
            return;
        }
        self.pending.give();
    }

    fn free(&self, buffer: Buffer, control: bool) {
        let lane = self.lane(if control { If::Serial } else { If::Sta });
        let _ = lane.free_tx.try_send(buffer);
        if !control
            && self.data_waiting.swap(false, Ordering::AcqRel)
            && let Some(receivers) = self.receivers.get()
        {
            receivers.transmit_ready();
        }
    }

    fn card(&self) -> Option<Arc<Card<H>>> {
        self.card.with(|card| card.clone())
    }

    async fn send_loop(self: Arc<Self>) {
        let mut held: [Option<Item>; 2] = [None, None];
        let mut small = None;
        loop {
            let control_waiting = peek(&mut held[0], &self.lane(If::Serial).queue_rx);
            let data_waiting = peek(&mut held[1], &self.lane(If::Sta).queue_rx);
            if !control_waiting && !data_waiting {
                self.pending.take_async().await;
                continue;
            }
            let Some(card) = self.card() else {
                sleep(ERROR_BACKOFF).await;
                continue;
            };
            if !control_waiting && !self.have_tokens(&card, &mut small, 1 + CONTROL_TOKENS).await {
                sleep(TOKEN_POLL).await;
                continue;
            }
            let Some(mut item) = pop(&mut held, usize::MAX, &self.lane(If::Serial).queue_rx, &self.lane(If::Sta).queue_rx) else {
                continue;
            };
            if self.ext_caps() & wire::EXT_CAP_RX_AGGR != 0 {
                while let Some(next) =
                    pop(&mut held, wire::BUF_SIZE - item.len, &self.lane(If::Serial).queue_rx, &self.lane(If::Sta).queue_rx)
                {
                    let len = item.len;
                    item.buffer.bytes_mut()[len..len + next.len].copy_from_slice(&next.buffer.bytes()[..next.len]);
                    item.len += next.len;
                    self.free(next.buffer, next.control);
                }
            }
            let need = item.len.div_ceil(wire::BUF_SIZE) as u32;
            while !self.have_tokens(&card, &mut small, need).await {
                sleep(TOKEN_POLL).await;
            }
            let address = wire::DATA_END_ADDR - item.len as u32;
            let (result, buffer) = card.write(FUNCTION, address, true, item.buffer, padded(item.len)).await;
            match result {
                Ok(()) => {
                    let count = self.tx_count.load(Ordering::Relaxed);
                    self.tx_count.store(count.wrapping_add(need) & wire::TOKEN_MASK, Ordering::Relaxed);
                }
                Err(error) => error!("writing {} bytes: {error:?}", item.len),
            }
            self.free(buffer, item.control);
        }
    }

    async fn have_tokens(&self, card: &Card<H>, small: &mut Option<Buffer>, need: u32) -> bool {
        let available = |tokens: u32| (tokens.wrapping_sub(self.tx_count.load(Ordering::Relaxed)) & wire::TOKEN_MASK) >= need;
        if available(self.tokens.load(Ordering::Relaxed)) {
            return true;
        }
        let buffer = match small.take() {
            Some(buffer) => buffer,
            None => match self.host.layout().allocate(BLOCK, Caps::INTERNAL) {
                Ok(buffer) => buffer,
                Err(_) => return false,
            },
        };
        let (result, buffer) = card.read(FUNCTION, wire::REG_TOKEN_RDATA, true, buffer, 4).await;
        let word = u32::from_le_bytes([buffer.bytes()[0], buffer.bytes()[1], buffer.bytes()[2], buffer.bytes()[3]]);
        *small = Some(buffer);
        if result.is_err() {
            return false;
        }
        let tokens = (word >> 16) & wire::TOKEN_MASK;
        self.tokens.store(tokens, Ordering::Relaxed);
        available(tokens)
    }

    async fn receive_loop(self: Arc<Self>, mut receive: Receive) {
        let mut interrupt: Option<(usize, H::CardInterrupt)> = None;
        loop {
            let Some(card) = self.card() else {
                self.linked.wait_async().await;
                continue;
            };
            let key = Arc::as_ptr(&card).addr();
            if interrupt.as_ref().is_none_or(|(of, _)| *of != key) {
                match card.card_interrupt().await {
                    Ok(waiter) => interrupt = Some((key, waiter)),
                    Err(error) => {
                        error!("the interrupt of the card: {error:?}");
                        sleep(ERROR_BACKOFF).await;
                        continue;
                    }
                }
            }
            if let Some((_, waiter)) = &interrupt
                && waiter.wait().await.is_err()
            {
                continue;
            }
            if let Err(error) = self.receive(&card, &mut receive).await {
                error!("receiving: {error:?}");
                sleep(ERROR_BACKOFF).await;
            }
        }
    }

    async fn receive(&self, card: &Card<H>, receive: &mut Receive) -> Result<()> {
        let Some(small) = receive.small.take() else { return Err(no_memory()) };
        let (result, small) = card.read(FUNCTION, wire::REG_TOKEN_RDATA, true, small, STATUS_LEN).await;
        let word = |reg: u32| {
            let at = (reg - wire::REG_TOKEN_RDATA) as usize;
            u32::from_le_bytes([small.bytes()[at], small.bytes()[at + 1], small.bytes()[at + 2], small.bytes()[at + 3]])
        };
        let (token, int_raw, pkt_len) = (word(wire::REG_TOKEN_RDATA), word(wire::REG_INT_RAW), word(wire::REG_PKT_LEN));
        receive.small = Some(small);
        result?;
        self.tokens.store((token >> 16) & wire::TOKEN_MASK, Ordering::Relaxed);
        for (i, byte) in int_raw.to_le_bytes().into_iter().enumerate() {
            if byte != 0 {
                card.write_byte(FUNCTION, wire::REG_INT_CLR + i as u32, byte).await?;
            }
        }
        if int_raw & wire::S2H_NEW_PACKET == 0 {
            return Ok(());
        }
        let rx_bytes = self.rx_bytes.load(Ordering::Relaxed);
        let len = ((pkt_len & wire::PKT_LEN_MASK).wrapping_sub(rx_bytes) & wire::PKT_LEN_MASK) as usize;
        if len == 0 {
            return Ok(());
        }
        if len > RX_STREAM_MAX {
            error!("a stream of {len} bytes is longer than the buffers");
            self.rx_bytes.store(pkt_len & wire::PKT_LEN_MASK, Ordering::Relaxed);
            return Ok(());
        }
        let lent = receive.free.try_recv().map(|index| receive.bufs[index]);
        let buffer = match lent {
            Some(lent) => {
                lent.holds.store(1, Ordering::Relaxed);
                lent.buffer.with(Option::take)
            }
            None => receive.spare.take(),
        };
        let Some(buffer) = buffer else { return Err(no_memory()) };
        let address = wire::DATA_END_ADDR - len as u32;
        let (result, buffer) = card.read(FUNCTION, address, true, buffer, padded(len)).await;
        self.rx_bytes.store((rx_bytes + len as u32) & wire::PKT_LEN_MASK, Ordering::Relaxed);
        if let Err(error) = result {
            error!("reading {len} bytes: {error:?}");
        } else {
            self.dispatch(&buffer.bytes()[..len], lent, &mut receive.log).await;
        }
        match lent {
            Some(lent) => {
                lent.buffer.with(|slot| *slot = Some(buffer));
                lent.release();
            }
            None => receive.spare = Some(buffer),
        }
        Ok(())
    }

    async fn dispatch(&self, mut stream: &[u8], lent: Option<&'static RxBuf>, log: &mut LogLine) {
        let Some(receivers) = self.receivers.get() else { return };
        while stream.len() >= wire::HEADER_LEN {
            let header = Header::read(stream);
            let total = usize::from(header.offset) + usize::from(header.len);
            if usize::from(header.offset) != wire::HEADER_LEN
                || header.len == 0
                || usize::from(header.len) > wire::MAX_PAYLOAD
                || total > stream.len()
            {
                warn!("a malformed stream, {} bytes dropped", stream.len());
                return;
            }
            let payload = &stream[wire::HEADER_LEN..total];
            match If::from_u8(header.if_type) {
                Some(If::Sta) => receivers.station(frame(payload, lent)),
                Some(If::Serial) => receivers.serial(payload, header.flags),
                Some(If::Priv) => self.on_private(payload).await,
                Some(If::Log) => log.push(payload),
                _ => {}
            }
            stream = &stream[total..];
        }
    }

    async fn on_private(&self, event: &[u8]) {
        if event.len() < 2 || event[0] != wire::PRIV_EVENT_INIT || usize::from(event[1]) > event.len() - 2 {
            return;
        }
        let end = 2 + usize::from(event[1]);
        let (mut chip, mut caps, mut version, mut ext) = (None, None, 0u32, 0u32);
        let mut at = 2;
        while at + 2 <= end {
            let (tag, len) = (event[at], usize::from(event[at + 1]));
            if at + 2 + len > end {
                break;
            }
            let value = &event[at + 2..at + 2 + len];
            match (tag, len) {
                (wire::TLV_CHIP_ID, 1) => chip = Some(value[0]),
                (wire::TLV_CAPABILITY, 1) => caps = Some(value[0]),
                (wire::TLV_EXT_CAPS, 4) => ext = u32::from_le_bytes([value[0], value[1], value[2], value[3]]),
                (wire::TLV_FW_VERSION, 4) => version = u32::from_le_bytes([value[0], value[1], value[2], 0]),
                _ => {}
            }
            at += 2 + len;
        }
        info!(
            "coprocessor chip 0x{:02x}, capabilities 0x{:02x}, extensions 0x{ext:02x}, firmware {}.{}.{}",
            chip.unwrap_or(0xff),
            caps.unwrap_or(0xff),
            version >> 16,
            (version >> 8) & 0xff,
            version & 0xff
        );
        self.ext_caps.store(ext, Ordering::Release);
        if chip != Some(wire::CHIP_ID_C6) {
            error!("the coprocessor is of a chip that is not supported");
            return;
        }
        const CONFIG: [u8; 17] = [
            wire::PRIV_EVENT_INIT, 15,
            wire::TLV_HOST_CAPABILITIES, 1, 0,
            wire::TLV_RCVD_CHIP_ID, 1, wire::CHIP_ID_C6,
            wire::TLV_SLV_TEST_RAW_TP, 1, 0,
            wire::TLV_THROTTLE_HIGH, 1, 80,
            wire::TLV_THROTTLE_LOW, 1, 60,
        ];
        if let Err(error) = self.send(If::Priv, 0, &CONFIG).await {
            error!("configuring the coprocessor: {error:?}");
        }
        self.ready.store(true, Ordering::Release);
        self.init.signal(());
    }
}

/// What the receiving thread owns.
struct Receive {
    small: Option<Buffer>,
    bufs: [&'static RxBuf; RX_BUF_NUM],
    free: Receiver<usize>,
    spare: Option<Buffer>,
    log: LogLine,
}

impl Receive {
    /// Frames go up still in the buffer they were read into, so there are
    /// several; while all are kept, the spare is read into and its frames
    /// copied out.
    fn new<H: Host>(host: &SharedHost<H>) -> Result<Self> {
        let layout = host.layout();
        let allocate = |len, caps| layout.allocate(len, caps).map_err(|_| no_memory());
        let (free_tx, free) = channel(RX_BUF_NUM);
        let mut bufs = Vec::with_capacity(RX_BUF_NUM);
        for index in 0..RX_BUF_NUM {
            let buffer = allocate(padded(RX_STREAM_MAX), Caps::EXTERNAL)
                .or_else(|_| allocate(padded(RX_STREAM_MAX), Caps::empty()))?;
            let buf: &'static RxBuf = Box::leak(Box::new(RxBuf {
                buffer: Spinlock::new(Some(buffer)),
                index,
                holds: AtomicU32::new(0),
                free: free_tx.clone(),
            }));
            let _ = free_tx.try_send(index);
            bufs.push(buf);
        }
        let Ok(bufs) = <[&'static RxBuf; RX_BUF_NUM]>::try_from(bufs) else { unreachable!() };
        let spare = allocate(padded(RX_STREAM_MAX), Caps::empty())?;
        Ok(Self { small: Some(allocate(BLOCK, Caps::INTERNAL)?), bufs, free, spare: Some(spare), log: LogLine::new() })
    }
}

/// A frame of `payload`, kept in its receive buffer if it has one.
fn frame(payload: &[u8], lent: Option<&'static RxBuf>) -> Frame {
    unsafe fn release(_: NonNull<u8>, _: usize, buf: usize) {
        unsafe { &*(buf as *const RxBuf) }.release();
    }
    match (lent, NonNull::new(payload.as_ptr().cast_mut())) {
        (Some(buf), Some(ptr)) => {
            buf.holds.fetch_add(1, Ordering::Relaxed);
            unsafe { Frame::from_raw(ptr, payload.len(), core::ptr::from_ref(buf).addr(), release) }
        }
        _ => Frame::from(Box::<[u8]>::from(payload)),
    }
}

fn peek(slot: &mut Option<Item>, queue: &Receiver<Item>) -> bool {
    if slot.is_none() {
        *slot = queue.try_recv();
    }
    slot.is_some()
}

fn pop(held: &mut [Option<Item>; 2], room: usize, control: &Receiver<Item>, data: &Receiver<Item>) -> Option<Item> {
    for (slot, queue) in held.iter_mut().zip([control, data]) {
        if peek(slot, queue) && slot.as_ref().is_some_and(|item| item.len <= room) {
            return slot.take();
        }
    }
    None
}

fn no_memory() -> Error {
    error!("out of memory");
    Error::Unsupported
}

/// Whole lines of the coprocessor's log, for the console.
struct LogLine {
    buf: [u8; LOG_LINE],
    len: usize,
}

impl LogLine {
    fn new() -> Self {
        Self { buf: [0; LOG_LINE], len: 0 }
    }

    fn push(&mut self, data: &[u8]) {
        for &byte in data {
            if byte != b'\n' && byte != b'\r' && self.len < LOG_LINE {
                self.buf[self.len] = byte;
                self.len += 1;
            }
            if byte == b'\n' || self.len == LOG_LINE {
                if self.len != 0 {
                    let text = core::str::from_utf8(&self.buf[..self.len]).unwrap_or("(not UTF-8)");
                    info!("coprocessor: {text}");
                }
                self.len = 0;
            }
        }
    }
}
