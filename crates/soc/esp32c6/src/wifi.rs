/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The Wi-Fi MAC as a soft MAC.
 */

use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, AtomicI8, AtomicU8, AtomicU32, Ordering};

use devkit::claim::InUse;
use devkit::executor::timeout;
use devkit::hal::wlan::{
    Aggregated, BlockAck, Capabilities, Cipher, Contention, Delivery, Filter, HeCapabilities, HeGi, HeLink,
    HtCapabilities, LegacyRate, Mac, Rate, Received, Secondary, Width,
};
use devkit::hal::{Error, Result};
use devkit::reg::{RW, Reg};
use devkit::sync::{Mutex, Signal, Spinlock};
use devkit::time::{Duration, Instant, spin};

use crate::interrupt::{Interrupt, Source};
use crate::modem::{self, Module};
use crate::phy;

const MAC: usize = 0x600a_4000;
const PWR: usize = 0x600a_d000;

const BSSID_LO: usize = 0x000;
const BSSID_HI: usize = 0x004;
const ADDR_LO: usize = 0x05c;
const ADDR_HI: usize = 0x060;
const RX_FILTER: usize = 0x0d8;
const STA: usize = 0;
const SNIFFER: usize = 3;

const RX_CTRL: usize = 0x080;
const RX_BASE: usize = 0x084;
const RX_NEXT: usize = 0x088;
const RX_LAST: usize = 0x08c;
const RX_ADDR_HIGH: usize = 0xc70;
const RX_ENABLE: u32 = 1 << 31;
const RX_RELOAD: u32 = 1 << 0;

const INT_ENA: usize = 0xc40;
const INT_ST: usize = 0xc48;
const INT_CLR: usize = 0xc4c;
const INT_TX_DONE: u32 = 1 << 7;
const INT_COLLISION: u32 = 1 << 8;
const INT_RX: u32 = 1 << 14;
const INT_TX_TIMEOUT: u32 = 1 << 19;
const INT_FATAL: u32 = 1 << 21;
const INT_ENABLED: u32 = 0x19a8_79e0;

const HALT: usize = 0xca8;
const HALT_ALL: u32 = 0x00ff_1000;
const HALT_BUSY: u32 = 0x6000;
const TX_FAILED: usize = 0xcb0;
const TX_FAILED_CLR: usize = 0xcac;
const TX_DONE_CLR: usize = 0xcb4;
const TX_DONE: usize = 0xcb8;

const TXQ_C: usize = 0xd60;
const TXQ_B: usize = 0x1488;
const TXQ: u32 = 1 << 0;
const TXQ_GO: u32 = 0xc000_0000;
const TX_STATUS: usize = TXQ_B + 0x60;

const SNIFFER_ENABLE: u32 = 1 << 17;
const SNIFFER_CHECKS: u32 = 0x38f;

const RX_BUFFERS: usize = 12;
const RX_BUFFER_SIZE: usize = 0x6a4;
const RX_HEADER: usize = 0x5c;
const RX_SIG_LEN: usize = 0x54;
const RX_STATE: usize = 0x58;
/// The rate code in [4:0], and in [7:6] 0 for non-HT, 1 for HT.
const RX_RATE: usize = 0x01;
/// HT-SIG for HT, as `TXQ_B + 0x0c` takes it; HE-SIG-A1 for HE.
const RX_SIG: usize = 0x04;
/// [3:0]: 4 HE SU, 5 HE MU, 6 HE ER SU, 7 HE TB.
const RX_FORMAT: usize = 0x27;
const FORMAT_HE_SU: u8 = 4;
const FORMAT_HE_ER_SU: u8 = 6;
const HT_SIG_MCS: u32 = 0x7f;
const HT_SIG_40: u32 = 1 << 7;
const HT_SIG_LENGTH_SHIFT: u32 = 8;
/// Smoothing, not sounding and the reserved bit.
const HT_SIG_FIXED: u32 = 7 << 24;
const HT_SIG_AGGREGATE: u32 = 1 << 27;
const HT_SIG_SHORT_GI: u32 = 1 << 31;
/// In microseconds of `TSF`, as the frame started.
const RX_TIME: usize = 0x0c;
const TSF: usize = 0x000;
const RX_STATE_UNDECRYPTED: u8 = 0xc6;
const FCS: usize = 4;

const DESC_SIZE_MASK: u32 = 0x3fff;
const DESC_LENGTH_SHIFT: u32 = 14;
const DESC_SOSF: u32 = 1 << 29;
const DESC_EOF: u32 = 1 << 30;
const DESC_OWNER: u32 = 1 << 31;

const TX_PREFIX: usize = 8;
/// Of the prefix's fourth byte: an S-MPDU, whose delimiter asks for an Ack.
const PREFIX_SINGLE: u8 = 1;
const ACK_NONE: u32 = 0;
const ACK_NORMAL: u32 = 1;
const ACK_BLOCK: u32 = 2;
const BLOCK_ACK_REQUEST: u8 = 0x84;
const FORMAT_HT: u32 = 1 << 25;
const TX_STATUS_40: u32 = 3 << 25;
/// [19:16] TID, [15:4] the starting sequence number.
const BLOCK_ACK_START: usize = TXQ_B + 0x54;
const BLOCK_ACK_LOW: usize = TXQ_B + 0x50;
const BLOCK_ACK_HIGH: usize = TXQ_B + 0x4c;
const AGGREGATE_MAX: usize = 64;
/// Of an A-MPDU at 40 MHz, in bytes, by MCS; at 20 MHz, half.
const AGGREGATE_LIMIT: [u32; 8] = [6490, 9600, 19200, 25600, 43200, 50000, 57600, 65535];
/// The shortest subframe, in bytes, for Minimum MPDU Start Spacing codes 5 to
/// 7, at 20 and 40 MHz; below 5, `SUBFRAME_MIN`.
const SPACING_LENGTH: [[u32; 2]; 3] = [[40, 76], [76, 152], [148, 300]];
const SUBFRAME_MIN: u32 = 20;
/// Of Minimum MPDU Start Spacing codes, rounded up to whole µs.
const SPACING_US: [u32; 8] = [0, 1, 1, 1, 2, 4, 8, 16];
/// Of HE-MCS 0 to 9 on a 242-tone RU, in units of 100 kb/s, by guard
/// interval of `HeGi`.
const HE_RATES: [[u32; 10]; 3] = [
    [86, 172, 258, 344, 516, 688, 774, 860, 1032, 1147],
    [81, 163, 244, 325, 488, 650, 731, 813, 975, 1083],
    [73, 146, 219, 293, 439, 585, 658, 731, 878, 975],
];
const HE_BITS_PER_SYMBOL: [u32; 10] = [117, 234, 351, 468, 702, 936, 1053, 1170, 1404, 1560];
/// In units of 0.1 µs, by guard interval: of the HE SU preamble, of a symbol,
/// and the longest PPDU.
const HE_PREAMBLE: [u32; 3] = [280, 312, 320];
const HE_SYMBOL: [u32; 3] = [136, 144, 160];
const PPDU_MAX_TIME: u32 = 54_840;
const FORMAT_HE: u32 = 2 << 25;
const HE_MAX_MCS: u8 = 9;
/// HE SU with beam change, to the AP, the reserved bits as 1 and TXOP
/// unspecified, in HE-SIG-A1 and its TXOP bits.
const HE_SIG_A1: u32 = 1 | 1 << 1 | 1 << 2 | 1 << 14 | 0x3f << 26;
/// The rest of TXOP, BCC, the LDPC extra symbol and reserved bits, then ER SU
/// at bit 10 and the length from bit 11.
const HE_SIG_A2: u32 = 1 | 1 << 2 | 1 << 8;
const HE_SIG_A2_ER_SU: u32 = 1 << 10;
const HE_SIG_A2_LENGTH_SHIFT: u32 = 11;
/// HE MAC and PHY Capabilities Information, as ESP-IDF offers them.
const HE_MAC_CAPABILITIES: [u8; 6] = [0x03, 0x18, 0x94, 0x4a, 0x10, 0x80];
const HE_PHY_CAPABILITIES: [u8; 11] = [0x00, 0x10, 0x8a, 0x1b, 0x0d, 0xc0, 0x1f, 0x00, 0x00, 0x82, 0x01];
const DELIMITER: u32 = 4;
/// Up to the Sequence Control field.
const MAC_HEADER: usize = 24;

/// Agreement n at `RX_BA - 0x28 * n`; those after `RX_BA_SLOTS` are of the
/// AP interface.
const RX_BA: usize = 0x290;
const RX_BA_STROBE: usize = 0x2b4;
const RX_BA_SLOTS: usize = 4;
/// Whatever the agreement's buffer size, as ESP-IDF writes it.
const RX_BA_WINDOW: u32 = 64;
const RX_BA_ON: u32 = 0xc000_0005;

/// Entry n at `KEYS + 0x28 * n`: the group keys in the first
/// `GROUP_ENTRIES`, the pairwise ones after, as ESP-IDF places them.
const KEYS: usize = 0x1800;
const KEY_ENTRIES: usize = 25;
const GROUP_ENTRIES: usize = 4;
const KEY_VALID: usize = 0x814;
const KEY_PAIRWISE: u32 = 3 << 21;
const KEY_GROUP: u32 = 6 << 21;
/// Decryption of data and of robust management frames, of the station's
/// interface.
const CRYPTO_STA: usize = 0x800;
const CRYPTO_ON: u32 = 0x0003_0103;
const CRYPTO_WEP: u32 = 1 << 28;
/// For `TXQ_B`, for a frame that the hardware does not protect: entry 0,
/// which it does not use without the Protected bit.
const KEY_NONE: u32 = 0;
const KEY_SHIFT: u32 = 17;
const PROTECTED: u8 = 0x40;

/// [31] on, [28] partial color, [27] color on, [26:21] the BSS Color.
const HE_BSS: usize = 0x020;
/// [26:16] the AID, of the station's interface.
const HE_AID: usize = 0x004;
const HE_AID_TRIGGER: usize = 0x038;
/// [29] and [28]: doze through PPDUs of other BSS Colors.
const HE_INTRA_PPDU_PS: usize = 0x0a0;
/// [2:0] the Default PE Duration.
const HE_OPTIONS: usize = 0xc80;
/// [10]: ER SU allowed.
const HE_OPTIONS_ACK: usize = 0xc7c;
/// Five 5-bit fields of µs, one per modulation.
const HE_PADDING: usize = 0xc90;
const CIPHERS: [Cipher; 6] = [Cipher::Wep40, Cipher::Wep104, Cipher::Tkip, Cipher::Ccmp128, Cipher::Gcmp128, Cipher::Gcmp256];
const RATE_CODES: usize = 43;
const RESPONSE_POWER_FIRST: usize = 0x408;
const RESPONSE_POWER_LAST: usize = 0x42c;
const TX_WAIT: Duration = Duration::from_millis(100);
const RELOAD_WAIT: Duration = Duration::from_millis(10);
const PHY_TRACK_PERIOD: Duration = Duration::from_secs(1);
const TIMEOUTS_BEFORE_RESET: u32 = 3;
const CONTENTION: Contention = Contention { aifsn: 2, cw_min: 3, cw_max: 63 };

const TX_POWER_TABLE: [(usize, u32); 13] = [
    (0x408, 0x0000_1414),
    (0x40c, 0x0001_1414),
    (0x410, 0x0005_1414),
    (0x414, 0x000b_1411),
    (0x418, 0x000a_1412),
    (0x41c, 0x0009_1412),
    (0x420, 0x0090_1312),
    (0x424, 0x0091_1312),
    (0x428, 0x0092_1312),
    (0x42c, 0x0092_1312),
    (0x430, 0x1313_1313),
    (0x434, 0x1212_1313),
    (0x438, 0x0f0f_0f11),
];

/// Frames that match get reserved buffers when the others are full.
const RESERVED_MATCHES: [(u32, u32, u32); 6] = [
    (0x23006, 0x0608, 0xffff),
    (0x23006, 0x0808, 0xffff),
    (0x23006, 0x8e88, 0xffff),
    (0x2301c, 0x4400_4300, 0xffff_ffff),
    (0x2301c, 0x4300_4400, 0xffff_ffff),
    (0x23011, 0x01, 0xff),
];

fn reg(offset: usize) -> Reg<u32, RW> {
    unsafe { Reg::new(MAC + offset) }
}

fn pwr(offset: usize) -> Reg<u32, RW> {
    unsafe { Reg::new(PWR + offset) }
}

fn set(offset: usize, mask: u32) {
    let r = reg(offset);
    r.write_value(r.read() | mask);
}

fn clear(offset: usize, mask: u32) {
    let r = reg(offset);
    r.write_value(r.read() & !mask);
}

fn field(offset: usize, shift: u32, width: u32, value: u32) {
    let r = reg(offset);
    let mask = ((1u64 << width) - 1) as u32;
    r.write_value(r.read() & !(mask << shift) | (value & mask) << shift);
}

#[repr(C, align(4))]
struct Descriptor {
    w0: u32,
    buf: u32,
    next: u32,
}

fn desc_read(d: *const Descriptor) -> (u32, u32, u32) {
    unsafe { (core::ptr::read_volatile(&(*d).w0), (*d).buf, core::ptr::read_volatile(&(*d).next)) }
}

struct Rx {
    descriptors: Box<[Descriptor]>,
    _buffers: Vec<Box<[u8]>>,
    head: *mut Descriptor,
    tail: *mut Descriptor,
}

unsafe impl Send for Rx {}

impl Rx {
    fn new() -> Self {
        let mut buffers: Vec<Box<[u8]>> = (0..RX_BUFFERS).map(|_| vec![0u8; RX_BUFFER_SIZE + 4].into_boxed_slice()).collect();
        let mut descriptors: Box<[Descriptor]> =
            (0..RX_BUFFERS).map(|_| Descriptor { w0: 0, buf: 0, next: 0 }).collect();
        let base = descriptors.as_mut_ptr();
        for (i, buffer) in buffers.iter_mut().enumerate() {
            let next = if i + 1 < RX_BUFFERS { unsafe { base.add(i + 1) as u32 } } else { 0 };
            descriptors[i] = Descriptor { w0: fresh(RX_BUFFER_SIZE as u32), buf: buffer.as_mut_ptr() as u32, next };
        }
        let tail = unsafe { base.add(RX_BUFFERS - 1) };
        Self { descriptors, _buffers: buffers, head: base, tail }
    }

    fn base(&self) -> u32 {
        self.descriptors.as_ptr() as u32
    }

    fn take(&mut self, channel: u8, trailer: &dyn Fn(&[u8]) -> usize) -> Option<Option<Received>> {
        let first = self.head;
        if first.is_null() {
            return None;
        }
        let mut last = first;
        let mut count = 1;
        loop {
            let (w0, _, next) = desc_read(last);
            if w0 & DESC_EOF != 0 {
                break;
            }
            let next = next as *mut Descriptor;
            if next.is_null() || count == RX_BUFFERS {
                return None;
            }
            last = next;
            count += 1;
        }
        let mut data = Vec::new();
        let mut d = first;
        loop {
            let (w0, buf, next) = desc_read(d);
            let len = ((w0 >> DESC_LENGTH_SHIFT) & DESC_SIZE_MASK) as usize;
            data.extend_from_slice(unsafe { core::slice::from_raw_parts(buf as *const u8, len.min(RX_BUFFER_SIZE)) });
            if d == last {
                break;
            }
            d = next as *mut Descriptor;
        }
        self.head = desc_read(last).2 as *mut Descriptor;
        unsafe { core::ptr::write_volatile(&mut (*last).next, 0) };
        self.give_back(first, last);
        Some(parse(&data, channel, trailer))
    }

    fn give_back(&mut self, first: *mut Descriptor, last: *mut Descriptor) {
        let mut d = first;
        loop {
            unsafe {
                let w0 = core::ptr::read_volatile(&(*d).w0);
                core::ptr::write_volatile(&mut (*d).w0, fresh(w0 & DESC_SIZE_MASK));
            }
            if d == last {
                break;
            }
            d = desc_read(d).2 as *mut Descriptor;
        }
        if self.head.is_null() {
            self.head = first;
            reg(RX_BASE).write_value(first as u32);
        } else {
            unsafe { core::ptr::write_volatile(&mut (*self.tail).next, first as u32) };
            set(RX_CTRL, RX_RELOAD);
            let start = devkit::time::Instant::now();
            while reg(RX_CTRL).read() & RX_RELOAD != 0 {
                if start.elapsed() > RELOAD_WAIT {
                    devkit::error!("wifi: RX reload stuck");
                    break;
                }
            }
            if reg(RX_NEXT).read() == 0 {
                let stopped = last_completed();
                if stopped != last as u32 {
                    let next = desc_read(stopped as *const Descriptor).2;
                    if next != 0 {
                        reg(RX_BASE).write_value(next);
                    }
                }
            }
        }
        self.tail = last;
    }
}

const fn fresh(size: u32) -> u32 {
    DESC_OWNER | size << DESC_LENGTH_SHIFT | size
}

fn last_completed() -> u32 {
    reg(RX_LAST).read() & 0x000f_ffff | reg(RX_ADDR_HIGH).read() & 0xfff0_0000
}

/// `trailer` tells the length of the MIC of a protected frame.
fn parse(data: &[u8], channel: u8, trailer: &dyn Fn(&[u8]) -> usize) -> Option<Received> {
    if data.len() < RX_HEADER {
        return None;
    }
    let sig_len = (u16::from_le_bytes([data[RX_SIG_LEN], data[RX_SIG_LEN + 1]]) & 0x3fff) as usize;
    let state = data[RX_STATE];
    if state != 0 && state != RX_STATE_UNDECRYPTED {
        return None;
    }
    let decrypted = state == 0 && data.get(RX_HEADER + 1).is_some_and(|flags| flags & PROTECTED != 0);
    // The MIC of what the hardware decrypted is left out of the buffer, but
    // not of the length on the air.
    let mic = if decrypted { trailer(&data[RX_HEADER..]) } else { 0 };
    let end = (RX_HEADER + sig_len.checked_sub(FCS + mic)?).min(data.len());
    let word = |at: usize| u32::from_le_bytes([data[at], data[at + 1], data[at + 2], data[at + 3]]);
    let age = pwr(TSF).read().wrapping_sub(word(RX_TIME));
    let at = Instant::now().checked_sub(Duration::from_micros(age.into())).unwrap_or_else(Instant::now);
    let sig = word(RX_SIG);
    let (rate, aggregated) = match data[RX_RATE] >> 6 {
        0 => (legacy_rate(data[RX_RATE] & 0x1f).map(Rate::Legacy), false),
        1 => {
            let mcs = (sig & HT_SIG_MCS) as u8;
            let width = if sig & HT_SIG_40 != 0 { Width::Mhz40 } else { Width::Mhz20 };
            ((mcs <= 7).then_some(Rate::Ht { mcs, width, short_gi: sig & HT_SIG_SHORT_GI != 0 }), sig & HT_SIG_AGGREGATE != 0)
        }
        _ => {
            let format = data[RX_FORMAT] & 0xf;
            let mcs = (sig >> 3 & 0xf) as u8;
            let gi = match sig >> 21 & 3 {
                0 | 1 => HeGi::Gi08Ltf2x,
                2 => HeGi::Gi16Ltf2x,
                _ => HeGi::Gi32Ltf4x,
            };
            let su = (format == FORMAT_HE_SU || format == FORMAT_HE_ER_SU) && mcs <= 11;
            let rate = Rate::He { mcs, gi, dcm: sig & 1 << 7 != 0, er_su: format == FORMAT_HE_ER_SU };
            (su.then_some(rate), true)
        }
    };
    let frame = data[RX_HEADER..end].to_vec();
    Some(Received { frame, rssi: data[0] as i8, channel, at, rate, aggregated, decrypted })
}

struct Tx {
    descriptors: Box<[Descriptor]>,
}

unsafe impl Send for Tx {}

struct Shared {
    rx: Mutex<Option<Rx>>,
    tx: Mutex<Tx>,
    rx_ready: Signal<()>,
    tx_ready: Signal<()>,
    tx_done: AtomicU32,
    tx_failed: AtomicU32,
    channel: AtomicU8,
    secondary: Spinlock<Secondary>,
    tables: Spinlock<Tables>,
    sniffer_default: AtomicU32,
    run: AtomicU32,
    powers: Spinlock<[[i8; 2]; RATE_CODES]>,
    max_power: AtomicI8,
    contention: Spinlock<Contention>,
    on: AtomicBool,
    asleep: AtomicBool,
    filter: Spinlock<Filter>,
    fatal: AtomicBool,
    timeouts: AtomicU32,
    state: Mutex<State>,
}

struct State {
    interrupt: Option<Interrupt>,
    started: bool,
}

/// What the MAC holds of agreements and keys, and what is to be written to it
/// once it is on and awake.
struct Tables {
    /// Of a peer and TID, from a sequence number.
    block_acks: [Option<([u8; 6], u8, u16)>; RX_BA_SLOTS],
    keys: [Option<Key>; KEY_ENTRIES],
    he: Option<HeLink>,
    pending_block_acks: u8,
    pending_keys: u32,
    pending_he: bool,
}

impl Tables {
    const EMPTY: Self = Self {
        block_acks: [None; RX_BA_SLOTS],
        keys: [None; KEY_ENTRIES],
        he: None,
        pending_block_acks: 0,
        pending_keys: 0,
        pending_he: false,
    };

    /// The entry of the pairwise key of the receiver of a protected frame.
    fn key_of(&self, frame: &[u8]) -> Option<usize> {
        if frame.get(1).is_none_or(|flags| flags & PROTECTED == 0) {
            return None;
        }
        let receiver = frame.get(4..10)?;
        self.keys.iter().position(|k| k.is_some_and(|k| !k.group && k.peer == receiver))
    }

    /// Of a frame that the hardware decrypted: the length of its MIC, from the
    /// key of its transmitter and, to a group, of its key ID.
    fn trailer(&self, frame: &[u8]) -> usize {
        let (Some(receiver), Some(transmitter)) = (frame.get(4..10), frame.get(10..16)) else { return 0 };
        let group = receiver[0] & 1 != 0;
        let mut header = MAC_HEADER;
        if frame[0] & 0x0c == 0x08 {
            if frame[0] & 0x80 != 0 {
                header += 2;
            }
            if frame[1] & 3 == 3 {
                header += 6;
            }
        }
        let key_id = frame.get(header + 3).map_or(0, |b| b >> 6);
        self.keys
            .iter()
            .flatten()
            .find(|k| k.group == group && k.peer == transmitter && (!group || k.key_id == key_id))
            .map_or(0, |k| k.cipher.overhead().1)
    }
}

#[derive(Clone, Copy)]
struct Key {
    peer: [u8; 6],
    key_id: u8,
    group: bool,
    cipher: Cipher,
    bytes: [u8; 32],
    len: usize,
}

/// The Wi-Fi MAC of the chip, of which there is one.
pub struct Wifi {
    shared: &'static Shared,
}

static CLAIMED: AtomicU8 = AtomicU8::new(0);

impl Wifi {
    /// The first start of each boot calibrates the PHY in full.
    pub fn new() -> core::result::Result<Self, InUse> {
        if CLAIMED.swap(1, Ordering::AcqRel) != 0 {
            return Err(InUse);
        }
        let shared = Box::leak(Box::new(Shared {
            rx: Mutex::new(None),
            tx: Mutex::new(Tx {
                descriptors: (0..AGGREGATE_MAX).map(|_| Descriptor { w0: 0, buf: 0, next: 0 }).collect(),
            }),
            rx_ready: Signal::new(),
            tx_ready: Signal::new(),
            tx_done: AtomicU32::new(0),
            tx_failed: AtomicU32::new(0),
            channel: AtomicU8::new(1),
            secondary: Spinlock::new(Secondary::None),
            tables: Spinlock::new(Tables::EMPTY),
            sniffer_default: AtomicU32::new(0),
            run: AtomicU32::new(0),
            powers: Spinlock::new([[0; 2]; RATE_CODES]),
            max_power: AtomicI8::new(i8::MAX),
            contention: Spinlock::new(CONTENTION),
            on: AtomicBool::new(false),
            asleep: AtomicBool::new(false),
            filter: Spinlock::new(Filter::Off),
            fatal: AtomicBool::new(false),
            timeouts: AtomicU32::new(0),
            state: Mutex::new(State { interrupt: None, started: false }),
        }));
        Ok(Self { shared })
    }
}

unsafe fn handler(arg: *mut ()) {
    let shared = unsafe { &*(arg as *const Shared) };
    loop {
        let status = reg(INT_ST).read();
        if status == 0 {
            return;
        }
        reg(INT_CLR).write_value(status);
        if status & INT_RX != 0 {
            shared.rx_ready.signal(());
        }
        if status & INT_TX_DONE != 0 {
            let done = reg(TX_DONE).read() & 0x7ff;
            set(TX_DONE_CLR, done);
            shared.tx_done.fetch_or(done, Ordering::AcqRel);
            shared.tx_ready.signal(());
        }
        if status & (INT_TX_TIMEOUT | INT_COLLISION) != 0 {
            let failed = reg(TX_FAILED).read();
            set(TX_FAILED_CLR, failed);
            shared.tx_failed.fetch_or((failed >> 16 & 0xff) | (failed & 0x7ff), Ordering::AcqRel);
            shared.tx_ready.signal(());
        }
        if status & INT_FATAL != 0 {
            reg(INT_ENA).write_value(reg(INT_ENA).read() & !INT_FATAL);
            shared.fatal.store(true, Ordering::Release);
            shared.rx_ready.signal(());
            shared.tx_ready.signal(());
        }
    }
}

fn halt() {
    set(HALT, HALT_ALL);
    spin(Duration::from_micros(20));
    let start = devkit::time::Instant::now();
    while reg(HALT).read() & HALT_BUSY != 0 && start.elapsed() < Duration::from_millis(10) {}
    spin(Duration::from_micros(5));
}

fn release() {
    clear(HALT, HALT_ALL);
}

fn set_address(i: usize, address: [u8; 6]) {
    reg(ADDR_LO + 8 * i).write_value(u32::from_le_bytes([address[0], address[1], address[2], address[3]]));
    reg(ADDR_HI + 8 * i).write_value(u32::from(address[4]) | u32::from(address[5]) << 8 | 1 << 16);
}

fn set_bssid(i: usize, bssid: [u8; 6]) {
    clear(BSSID_HI + 8 * i, 1 << 31);
    reg(BSSID_LO + 8 * i).write_value(u32::from_le_bytes([bssid[0], bssid[1], bssid[2], bssid[3]]));
    field(BSSID_HI + 8 * i, 0, 16, u32::from(bssid[4]) | u32::from(bssid[5]) << 8);
    set(BSSID_HI + 8 * i, 1 << 31);
}

fn set_policy(i: usize, beacons: bool, bssid: bool) {
    let filter = RX_FILTER + 4 * i;
    if beacons { set(filter, 0x410) } else { clear(filter, 0x410) }
    field(BSSID_HI + 8 * i, 30, 2, 0);
    clear(filter, 0x40);
    if bssid { set(BSSID_HI + 8 * i, 1 << 31) } else { clear(BSSID_HI + 8 * i, 1 << 31) }
}

fn set_unicast_bssid_check(i: usize, on: bool) {
    if on { set(RX_FILTER + 4 * i, 0x102) } else { clear(RX_FILTER + 4 * i, 0x102) }
}

fn init_txrx() {
    set(0xc8c, 0x8080_a000);
    set(0xc8c, 0x1000);
    set(0xc8c, 0x1000_0000);
    clear(0xc98, 0x8);
    for offset in [0x0f8, 0x0fc, 0x100, 0x104] {
        field(offset, 16, 16, 0);
    }
    set(0x0f8, 1 << 24);
    set(0x0fc, 1 << 24);
    set(0x0f8, 1 << 26);
    set(0x0fc, 1 << 26);
    set(0xc8c, 0x200);
    set(0x110, 0x11);
    set(0x114, 1 << 31);
    field(0x114, 20, 8, 0x1b);
    set(0xc9c, 0x3);
    field(0xc58, 10, 11, 0x48d);
    field(0xc58, 0, 10, 0x0a0);
    field(0xc58, 21, 10, 0x05e);
    field(0xc54, 21, 10, 0x0a0);
    field(0xc54, 10, 11, 0x276);
    set_ack_rates();
    field(0xc1c, 0, 12, 0x011);
    set(0xc1c, 3 << 30);
    field(0xc20, 0, 12, 0x0f0);
    field(0xc24, 0, 12, 0x0f0);
    field(0xca4, 4, 4, 0x4);
    set(0xc60, 0xffff_0000);
    set(0x308, 0x2);
    clear(RX_CTRL, RX_ENABLE);
}

fn set_ack_rates() {
    reg(0x440).write_value(0x0009_0a0b);
    reg(0x44c).write_value(0x0009_0a0b);
    reg(0x444).write_value(0x0005_0100);
    reg(0x450).write_value(0x0005_0100);
}

fn init_he() {
    clear(0xc80, 3 << 30);
    clear(0xc78, 1 << 21 | 1 << 23);
    set(0xc78, 1 << 19);
    field(0xc78, 8, 8, 0x71);
    field(0xc78, 1, 7, 0x10);
    field(0xc78, 16, 3, 5);
    set(0x474, 1 << 31);
    field(0x470, 12, 12, 0x801);
    let r = reg(0xde0);
    let count = (r.read() >> 20 & 0x1f) + 1;
    field(0xde0, 20, 5, count);
    clear(0x09c, 4);
    set(0x09c, 8);
    for shift in [21, 14, 7, 0] {
        field(0x458, shift, 7, 0x20);
    }
    let bb = unsafe { Reg::<u32, RW>::new(0x600a_7128) };
    bb.write_value(bb.read() & 0x00ff_ffff | 0xd2 << 24);
    field(0x10c, 18, 2, 2);
    field(0x048, 2, 6, 0x3c);
    clear(0xc2c, 1 << 12);
    clear(0xdf8, 3 << 14);
    for (offset, value) in TX_POWER_TABLE {
        reg(offset).write_value(value);
    }
    set(0xc7c, 0x400);
    field(0x400, 4, 6, 0x35);
    clear(0x400, 1 << 0);
    field(0xc80, 3, 9, 0x17c);
    for offset in (0x15f0..=0x17cc).step_by(4) {
        reg(offset).write_value(0);
    }
    for offset in [0xd60, 0xd50, 0xd40, 0xd30] {
        clear(offset, 1 << 30);
    }
    set(0xc98, 4);
    set(0xcbc, 1 << 31);
    set(0xc88, 3);
    field(0x2d4, 30, 2, 1);
    set(0x038, 1 << 22);
    field(0x038, 11, 11, 0x7fd);
    set(0x03c, 1 << 11 | 1 << 23);
    field(0x03c, 0, 11, 0);
    field(0x03c, 12, 11, 0);
    field(0xc84, 25, 7, 0x07);
    field(0xc84, 18, 7, 0x1f);
    set(0x400, 1 << 17);
    clear(0x020, 1 << 8 | 1 << 17);
    set_unicast_bssid_check(2, false);
    set_bssid(2, [0; 6]);
    set_address(2, [0; 6]);
    set_policy(2, false, false);
    for offset in [0x02c, 0x020] {
        clear(offset, 0x100);
        set(offset, 0x1fe00);
        clear(offset, 0xff);
    }
    field(0x034, 16, 8, 0);
    field(0x028, 16, 8, 0);
    for k in 0..8 {
        clear(0xd64 - 0x10 * k, 4);
    }
    clear(0x020, 1 << 17);
    field(0x020, 9, 8, 0xff);
}

fn init_reserved_buffers() {
    for (i, (kind, value, mask)) in RESERVED_MATCHES.iter().enumerate() {
        reg(0x120 + 4 * i).write_value(*kind);
        reg(0x13c + 4 * i).write_value(*value);
        reg(0x158 + 4 * i).write_value(*mask);
    }
    set(0x11c, 0x3f00);
    set(0x11c, 0x7e);
    set(0x098, 1 << 27);
}

fn init_antennas() {
    for k in 0..8 {
        let offset = 0x14bc - 0x74 * k;
        clear(offset, 0x1f);
        set(offset, 0x20);
    }
    clear(0x2cc, 7);
    set(0x2cc, 0x20);
}

fn init(rx_base: u32) {
    set(0xddc, 0x2);
    let start = devkit::time::Instant::now();
    while reg(0xddc).read() & 1 == 0 && start.elapsed() < Duration::from_millis(10) {}
    reg(INT_ENA).write_value(0);
    reg(INT_CLR).write_value(u32::MAX);
    init_txrx();
    for i in 0..4 {
        let filter = RX_FILTER + 4 * i;
        set(filter, 0x280);
        clear(filter, 0x400);
        set(filter, 0x5);
        clear(filter, 0x2040);
        if i < 3 {
            set_policy(i, false, false);
        }
    }
    field(0x07c, 0, 8, 0);
    reg(RX_BASE).write_value(rx_base);
    init_he();
    init_reserved_buffers();
    phy::disable_low_rate();
    set_ack_rates();
    field(0xc1c, 0, 12, 0x011);
    init_antennas();
    reg(INT_ENA).write_value(INT_ENABLED);
    set(0xc8c, 0x1000_0000);
    field(0x098, 0, 8, 1);
    field(0x098, 8, 8, 1);
    set(RX_CTRL, 1 << 27);
    let r = pwr(0x030);
    r.write_value(r.read() | 1 << 27);
    let r = pwr(0x070);
    r.write_value(r.read() & !0x3ffff | modem::slow_clock_period() & 0x3ffff);
    set(0xdd8, 0x20);
    field(0x2fc, 0, 8, 0);
    field(0xdd8, 0, 4, 1);
}

/// The code of the rate and of the rate of the response to it.
fn rate_code(rate: Rate) -> (u32, u32) {
    match rate {
        Rate::Legacy(rate) => match rate {
            LegacyRate::Mbps1 => (0x0, 0x0),
            LegacyRate::Mbps2 => (0x1, 0x0),
            LegacyRate::Mbps5_5 => (0x2, 0x0),
            LegacyRate::Mbps11 => (0x3, 0x0),
            LegacyRate::Mbps6 => (0xb, 0xb),
            LegacyRate::Mbps9 => (0xf, 0xb),
            LegacyRate::Mbps12 => (0xa, 0xa),
            LegacyRate::Mbps18 => (0xe, 0xa),
            LegacyRate::Mbps24 => (0x9, 0x9),
            LegacyRate::Mbps36 => (0xd, 0x9),
            LegacyRate::Mbps48 => (0x8, 0x9),
            LegacyRate::Mbps54 => (0xc, 0x9),
        },
        Rate::Ht { mcs, short_gi, .. } => (u32::from(mcs) + if short_gi { 0x1a } else { 0x10 }, response_code(mcs)),
        Rate::He { mcs, .. } => (u32::from(mcs) + 0x10, response_code(mcs)),
    }
}

fn response_code(mcs: u8) -> u32 {
    match mcs {
        0 => 0xb,
        1 | 2 => 0xa,
        _ => 0x9,
    }
}

fn he_gi(gi: HeGi) -> usize {
    match gi {
        HeGi::Gi08Ltf2x => 0,
        HeGi::Gi16Ltf2x => 1,
        HeGi::Gi32Ltf4x => 2,
    }
}

/// The shortest HE subframe for a Minimum MPDU Start Spacing code.
fn he_spacing_length(spacing: u8, mcs: u8, gi: HeGi, dcm: bool) -> u32 {
    let rate = HE_RATES[he_gi(gi)][usize::from(mcs)] / if dcm { 2 } else { 1 };
    (SPACING_US[usize::from(spacing & 7)] * rate).div_ceil(80)
}

/// Of an HE A-MPDU, in bytes: what fits in the longest PPDU.
fn he_limit(mcs: u8, gi: HeGi, dcm: bool) -> u32 {
    let g = he_gi(gi);
    let symbols = (PPDU_MAX_TIME - HE_PREAMBLE[g]) / HE_SYMBOL[g];
    let bits = symbols * HE_BITS_PER_SYMBOL[usize::from(mcs)] / if dcm { 2 } else { 1 };
    ((bits - 22) / 8).min(0xffff)
}

fn legacy_rate(code: u8) -> Option<LegacyRate> {
    Some(match code {
        0x0 => LegacyRate::Mbps1,
        0x1 | 0x5 => LegacyRate::Mbps2,
        0x2 | 0x6 => LegacyRate::Mbps5_5,
        0x3 | 0x7 => LegacyRate::Mbps11,
        0x8 => LegacyRate::Mbps48,
        0x9 => LegacyRate::Mbps24,
        0xa => LegacyRate::Mbps12,
        0xb => LegacyRate::Mbps6,
        0xc => LegacyRate::Mbps54,
        0xd => LegacyRate::Mbps36,
        0xe => LegacyRate::Mbps18,
        0xf => LegacyRate::Mbps9,
        _ => return None,
    })
}

struct Ppdu {
    /// Of the PSDU, with the FCS.
    length: u32,
    rate: Rate,
    ack: u32,
    aggregate: Option<Layout>,
    /// Its entry in the key table, or `KEY_NONE`.
    key: u32,
}

struct Layout {
    subframes: u32,
    /// The subframes and length if it goes at 20 MHz, from a 40 MHz one.
    narrow: Option<(u32, u32)>,
    /// The shortest subframe.
    spacing: u32,
}

fn write_he(link: Option<HeLink>) {
    let Some(link) = link else {
        field(HE_BSS, 21, 8, 0);
        clear(HE_BSS, 1 << 31);
        clear(HE_INTRA_PPDU_PS, 3 << 28);
        field(HE_AID, 16, 11, 0);
        field(HE_AID_TRIGGER, 0, 11, 0);
        return;
    };
    set(HE_BSS, 1 << 31);
    clear(HE_BSS, 3 << 29);
    let color = link.color.map_or(0, |c| 1 << 6 | u32::from(c & 0x3f));
    field(HE_BSS, 21, 8, color | u32::from(link.partial_color) << 7);
    set(HE_INTRA_PPDU_PS, 3 << 28);
    field(HE_AID, 16, 11, u32::from(link.aid));
    field(HE_AID_TRIGGER, 0, 11, u32::from(link.aid));
    field(HE_OPTIONS, 0, 3, u32::from(link.default_pe));
    let us = u32::from(link.padding_us & 0x1f);
    reg(HE_PADDING).write_value(us | us << 5 | us << 10 | us << 15 | us << 20);
    if link.er_su { set(HE_OPTIONS_ACK, 1 << 10) } else { clear(HE_OPTIONS_ACK, 1 << 10) }
}

/// Without keys, protected frames pass undecrypted: with decryption on, they
/// would be dropped.
fn crypto_config(keys: &[Option<Key>]) -> u32 {
    if keys.iter().all(Option::is_none) {
        return 0;
    }
    let wep = keys.iter().flatten().any(|k| matches!(k.cipher, Cipher::Wep40 | Cipher::Wep104));
    CRYPTO_ON | if wep { CRYPTO_WEP } else { 0 }
}

/// Of the transmission that just ended.
fn block_ack(rssi: i8) -> BlockAck {
    BlockAck {
        start: (reg(BLOCK_ACK_START).read() >> 4 & 0xfff) as u16,
        bitmap: u64::from(reg(BLOCK_ACK_LOW).read()) | u64::from(reg(BLOCK_ACK_HIGH).read()) << 32,
        rssi,
    }
}

fn spacing_length(spacing: u8, width: Width) -> u32 {
    match spacing {
        5..=7 => SPACING_LENGTH[usize::from(spacing - 5)][usize::from(width == Width::Mhz40)],
        _ => SUBFRAME_MIN,
    }
}

impl Shared {
    async fn start(&'static self) -> Result<()> {
        let mut state = self.state.lock_async().await;
        if state.started {
            return Ok(());
        }
        modem::enable(Module::Wifi);
        modem::set_wifi_initialized(true);
        phy::enable();
        self.powers.with(|powers| {
            for (code, power) in powers.iter_mut().enumerate() {
                *power = phy::max_power(code as u8);
            }
        });
        let rx = self.bring_up(1, Secondary::None);
        self.on.store(true, Ordering::Release);
        *self.rx.lock_async().await = Some(rx);
        self.filter.with(|filter| *filter = Filter::Off);
        if state.interrupt.is_none() {
            let arg = self as *const Shared as *mut ();
            state.interrupt = Some(unsafe { Interrupt::new(Source::WifiMac, None, handler, arg) }.map_err(Error::from)?);
        }
        if let Some(interrupt) = &state.interrupt {
            interrupt.enable();
        }
        self.sniffer_default.store(reg(RX_FILTER + 4 * SNIFFER).read(), Ordering::Relaxed);
        state.started = true;
        let run = self.run.fetch_add(1, Ordering::AcqRel) + 1;
        devkit::executor::spawner().await.spawn(async move {
            loop {
                devkit::executor::sleep(PHY_TRACK_PERIOD).await;
                let state = self.state.lock_async().await;
                if !state.started || self.run.load(Ordering::Acquire) != run {
                    return;
                }
                if !self.asleep.load(Ordering::Acquire) {
                    phy::track();
                }
            }
        });
        Ok(())
    }

    /// Resets the MAC and sets it up again on `channel`, with the PHY as it is.
    fn bring_up(&self, channel: u8, secondary: Secondary) -> Rx {
        modem::reset_wifi_mac();
        clear(RX_CTRL, RX_ENABLE);
        release();
        self.retune(channel, secondary);
        let rx = Rx::new();
        init(rx.base());
        self.set_response_powers();
        let address = modem::mac_address(0);
        set_address(STA, address);
        set_bssid(STA, address);
        set_policy(STA, false, true);
        set_unicast_bssid_check(STA, false);
        reg(KEY_VALID).write_value(0);
        reg(CRYPTO_STA).write_value(0);
        self.tables.with(|tables| {
            tables.pending_block_acks = tables.block_acks.iter().enumerate().filter(|(_, a)| a.is_some()).fold(0, |m, (i, _)| m | 1 << i);
            tables.pending_keys = tables.keys.iter().enumerate().filter(|(_, k)| k.is_some()).fold(0, |m, (i, _)| m | 1 << i);
            tables.pending_he = tables.he.is_some();
            self.write_pending(tables);
        });
        rx
    }

    /// After an error of the MAC, or transmissions that do not end: what
    /// was received and not taken yet is lost.
    async fn rebuild(&self) {
        let state = self.state.lock_async().await;
        if !state.started {
            return;
        }
        devkit::warn!("wifi: resetting the MAC");
        self.on.store(false, Ordering::Release);
        reg(INT_ENA).write_value(0);
        halt();
        let mut rx = self.rx.lock_async().await;
        let secondary = self.secondary.with(|s| *s);
        *rx = Some(self.bring_up(self.channel.load(Ordering::Relaxed), secondary));
        drop(rx);
        self.on.store(true, Ordering::Release);
        self.timeouts.store(0, Ordering::Relaxed);
        let filter = self.filter.with(|filter| *filter);
        self.set_filter(filter);
    }

    async fn stop(&self) {
        let mut state = self.state.lock_async().await;
        if !state.started {
            return;
        }
        self.on.store(false, Ordering::Release);
        clear(RX_CTRL, RX_ENABLE);
        reg(INT_ENA).write_value(0);
        halt();
        state.interrupt = None;
        *self.rx.lock_async().await = None;
        self.tables.with(|tables| *tables = Tables::EMPTY);
        if !self.asleep.swap(false, Ordering::AcqRel) {
            phy::disable();
            modem::disable(Module::Wifi);
        }
        state.started = false;
    }

    /// As ESP-IDF's modem sleep: the MAC halted, then the PHY and the clocks
    /// of the Wi-Fi off; the MAC's state is kept.
    async fn set_awake(&self, awake: bool) -> Result<()> {
        let state = self.state.lock_async().await;
        if !state.started {
            return Err(Error::Unsupported);
        }
        if self.asleep.load(Ordering::Acquire) != awake {
            return Ok(());
        }
        if awake {
            modem::enable(Module::Wifi);
            phy::enable();
            release();
            self.tables.with(|tables| {
                self.asleep.store(false, Ordering::Release);
                self.write_pending(tables);
            });
        } else {
            self.tables.with(|_| self.asleep.store(true, Ordering::Release));
            halt();
            phy::disable();
            modem::disable(Module::Wifi);
        }
        Ok(())
    }

    /// Of a rate by its code, in dBm.
    fn power(&self, code: u32, width: Width) -> u32 {
        let power = self.powers.with(|powers| powers.get(code as usize).map_or(0, |p| p[usize::from(width == Width::Mhz40)]));
        power.min(self.max_power.load(Ordering::Relaxed)).max(0) as u32
    }

    fn set_response_powers(&self) {
        for offset in (RESPONSE_POWER_FIRST..=RESPONSE_POWER_LAST).step_by(4) {
            let code = reg(offset).read() >> 16 & 0x3f;
            field(offset, 8, 6, self.power(code, Width::Mhz20));
        }
    }

    fn retune(&self, channel: u8, secondary: Secondary) {
        halt();
        let above = match secondary {
            Secondary::None => None,
            Secondary::Above => Some(true),
            Secondary::Below => Some(false),
        };
        phy::set_channel(channel, above);
        match above {
            None => clear(0x118, 1 << 8),
            Some(above) => {
                set(0x118, 1 << 8);
                if above { clear(0x118, 1 << 7) } else { set(0x118, 1 << 7) }
            }
        }
        release();
        self.channel.store(channel, Ordering::Relaxed);
        self.secondary.with(|s| *s = secondary);
    }

    fn write_rx_block_ack(&self, slot: usize, agreement: Option<([u8; 6], u8, u16)>) {
        let base = RX_BA - 0x28 * slot;
        clear(base, 1 << 31);
        reg(base + 0x18).write_value(0);
        reg(base + 0x20).write_value(0);
        let Some((peer, tid, start)) = agreement else {
            set(base, 1 << 31);
            reg(base).write_value(0);
            return;
        };
        reg(base + 8).write_value(u32::from_le_bytes([peer[0], peer[1], peer[2], peer[3]]));
        reg(base + 4).write_value(u32::from(peer[4]) | u32::from(peer[5]) << 8 | RX_BA_WINDOW << 18);
        reg(base + 0x10).write_value(u32::from(start) & 0xfff);
        set(RX_BA_STROBE, 1 << slot);
        reg(base).write_value(RX_BA_ON | u32::from(tid & 0xf) << 12);
    }

    fn write_key(&self, entry: usize, key: Option<Key>, crypto: u32) {
        let base = KEYS + 0x28 * entry;
        clear(KEY_VALID, 1 << entry);
        for word in 0..10 {
            reg(base + 4 * word).write_value(0);
        }
        if let Some(key) = key {
            let (code, flags) = match key.cipher {
                Cipher::Wep40 => (1 << 18, 7 << 21),
                Cipher::Wep104 => (1 << 18 | 1 << 16, 7 << 21),
                Cipher::Tkip => (2 << 18, 0),
                Cipher::Ccmp128 => (3 << 18, 0),
                Cipher::Gcmp128 => (5 << 18, 0),
                Cipher::Gcmp256 => (5 << 18 | 1 << 26, 0),
            };
            let usage = if flags != 0 { flags } else if key.group { KEY_GROUP } else { KEY_PAIRWISE };
            let peer = key.peer;
            reg(base).write_value(u32::from_le_bytes([peer[0], peer[1], peer[2], peer[3]]));
            let id = u32::from(key.key_id & 3);
            reg(base + 4).write_value(u32::from(peer[4]) | u32::from(peer[5]) << 8 | code | usage | u32::from(id != 3) << 27 | id << 30);
            set(KEY_VALID, 1 << entry);
            for (i, word) in key.bytes[..key.len.next_multiple_of(4)].chunks(4).enumerate() {
                reg(base + 8 + 4 * i).write_value(u32::from_le_bytes([word[0], word[1], word[2], word[3]]));
            }
        }
        reg(CRYPTO_STA).write_value(crypto);
    }

    /// With the lock of the tables, which keeps the MAC from sleeping
    /// meanwhile.
    fn writable(&self) -> bool {
        self.on.load(Ordering::Acquire) && !self.asleep.load(Ordering::Acquire)
    }

    fn write_pending(&self, tables: &mut Tables) {
        for slot in 0..RX_BA_SLOTS {
            if tables.pending_block_acks & 1 << slot != 0 {
                self.write_rx_block_ack(slot, tables.block_acks[slot]);
            }
        }
        let crypto = crypto_config(&tables.keys);
        for entry in 0..KEY_ENTRIES {
            if tables.pending_keys & 1 << entry != 0 {
                self.write_key(entry, tables.keys[entry], crypto);
            }
        }
        if tables.pending_he {
            write_he(tables.he);
        }
        tables.pending_block_acks = 0;
        tables.pending_keys = 0;
        tables.pending_he = false;
    }

    fn set_he(&self, link: Option<HeLink>) {
        self.tables.with(|tables| {
            tables.he = link;
            if self.writable() {
                write_he(link);
            } else {
                tables.pending_he = true;
            }
        });
    }

    fn put_rx_block_ack(&self, tables: &mut Tables, slot: usize, agreement: Option<([u8; 6], u8, u16)>) {
        tables.block_acks[slot] = agreement;
        if self.writable() {
            self.write_rx_block_ack(slot, agreement);
        } else {
            tables.pending_block_acks |= 1 << slot;
        }
    }

    fn put_key(&self, tables: &mut Tables, entry: usize, key: Option<Key>) {
        tables.keys[entry] = key;
        if self.writable() {
            self.write_key(entry, key, crypto_config(&tables.keys));
        } else {
            tables.pending_keys |= 1 << entry;
        }
    }

    fn add_rx_block_ack(&self, peer: [u8; 6], tid: u8, start: u16) -> Result<()> {
        self.tables.with(|tables| {
            let slot = tables
                .block_acks
                .iter()
                .position(|s| s.is_some_and(|(p, t, _)| p == peer && t == tid))
                .or_else(|| tables.block_acks.iter().position(Option::is_none))
                .ok_or(Error::InUse)?;
            self.put_rx_block_ack(tables, slot, Some((peer, tid, start)));
            Ok(())
        })
    }

    fn remove_rx_block_ack(&self, peer: [u8; 6], tid: u8) {
        self.tables.with(|tables| {
            if let Some(slot) = tables.block_acks.iter().position(|s| s.is_some_and(|(p, t, _)| p == peer && t == tid)) {
                self.put_rx_block_ack(tables, slot, None);
            }
        });
    }

    fn key_entry(&self, frame: &[u8]) -> u32 {
        self.tables.with(|tables| tables.key_of(frame)).map_or(KEY_NONE, |entry| entry as u32)
    }

    fn add_key(&self, peer: [u8; 6], key_id: u8, group: bool, cipher: Cipher, bytes: &[u8]) -> Result<()> {
        let len = match cipher {
            Cipher::Wep40 => 5,
            Cipher::Wep104 => 13,
            Cipher::Ccmp128 | Cipher::Gcmp128 => 16,
            Cipher::Tkip | Cipher::Gcmp256 => 32,
        };
        if bytes.len() != len || key_id > 3 {
            return Err(Error::InvalidArgument);
        }
        let mut key = Key { peer, key_id, group, cipher, bytes: [0; 32], len };
        key.bytes[..len].copy_from_slice(bytes);
        self.tables.with(|tables| {
            let range = if group { 0..GROUP_ENTRIES } else { GROUP_ENTRIES..KEY_ENTRIES };
            let same = |k: &Option<Key>| k.is_some_and(|k| k.peer == peer && k.key_id == key_id && k.group == group);
            let entry = range
                .clone()
                .find(|&e| same(&tables.keys[e]))
                .or_else(|| range.clone().find(|&e| tables.keys[e].is_none()))
                .ok_or(Error::InUse)?;
            self.put_key(tables, entry, Some(key));
            Ok(())
        })
    }

    fn remove_key(&self, peer: [u8; 6], key_id: u8, group: bool) {
        self.tables.with(|tables| {
            let entry = tables.keys.iter().position(|k| k.is_some_and(|k| k.peer == peer && k.key_id == key_id && k.group == group));
            if let Some(entry) = entry {
                self.put_key(tables, entry, None);
            }
        });
    }

    fn set_filter(&self, filter: Filter) {
        self.filter.with(|now| *now = filter);
        let sniffer = RX_FILTER + 4 * SNIFFER;
        reg(sniffer).write_value(self.sniffer_default.load(Ordering::Relaxed));
        let own = modem::mac_address(0);
        match filter {
            Filter::Off => {
                clear(RX_CTRL, RX_ENABLE);
                return;
            }
            Filter::Scan => {
                set_bssid(STA, own);
                set_policy(STA, true, true);
                set_unicast_bssid_check(STA, false);
            }
            Filter::Bss(bssid) => {
                set_bssid(STA, bssid);
                set_policy(STA, false, true);
                set_unicast_bssid_check(STA, true);
            }
            Filter::Monitor => {
                set_bssid(STA, own);
                set_policy(STA, false, true);
                set_unicast_bssid_check(STA, false);
                set(sniffer, SNIFFER_ENABLE);
                clear(sniffer, SNIFFER_CHECKS);
            }
        }
        set(RX_CTRL, RX_ENABLE);
    }

    fn check(&self, rate: Rate) -> Result<()> {
        match rate {
            Rate::Ht { mcs, width, .. }
                if mcs > 7 || width == Width::Mhz40 && self.secondary.with(|s| *s) == Secondary::None =>
            {
                Err(Error::InvalidArgument)
            }
            Rate::He { mcs, dcm, er_su, .. } if mcs > HE_MAX_MCS || dcm && mcs > 1 || er_su && mcs > 2 => {
                Err(Error::InvalidArgument)
            }
            _ => Ok(()),
        }
    }

    async fn ready(&self) -> Result<devkit::sync::MutexGuard<'_, Tx>> {
        if self.asleep.load(Ordering::Acquire) {
            return Err(Error::Unsupported);
        }
        let tx = self.tx.lock_async().await;
        if self.fatal.swap(false, Ordering::AcqRel) {
            devkit::error!("wifi: MAC error");
            self.rebuild().await;
        }
        Ok(tx)
    }

    fn contention(&self) -> (u32, u32, u32) {
        let contention = self.contention.with(|c| *c);
        let cw_max = u32::from(contention.cw_max.min(1023));
        (u32::from(contention.aifsn.min(15)), u32::from(contention.cw_min).min(cw_max), cw_max)
    }

    /// Sends the descriptors from `first` once, and returns whether it ended
    /// without a failure of the MAC, and its status.
    async fn send_once(&self, first: u32, ppdu: &Ppdu, aifsn: u32, window: u32) -> Result<(bool, u32)> {
        let (code, response) = rate_code(ppdu.rate);
        let backoff = modem::random() % (window + 1);
        self.tx_done.fetch_and(!TXQ, Ordering::AcqRel);
        self.tx_failed.fetch_and(!TXQ, Ordering::AcqRel);
        let _ = self.tx_ready.try_take();
        reg(TXQ_C + 8).write_value(aifsn << 24 | backoff << 12 | 0x3ff);
        reg(TXQ_C + 0xc).write_value(first & 0xfffff | 0x60_0000 | ppdu.ack << 24);
        match ppdu.rate {
            Rate::Legacy(_) => {
                reg(TXQ_B).write_value(ppdu.length & 0xfff | code << 12 | ppdu.key << KEY_SHIFT);
                clear(TXQ_C + 4, 8);
                reg(TXQ_B + 0x34).write_value(1 << 22 | response << 6 | 4);
                let power = self.power(code, Width::Mhz20)
                    | self.power(response, Width::Mhz20) << 16
                    | self.power(response, Width::Mhz40) << 24;
                reg(TXQ_B + 0x24).write_value(power);
                reg(TXQ_B + 8).write_value(1 << 20);
                clear(TXQ_C, 1 << 31);
            }
            Rate::Ht { mcs, width, short_gi } => {
                let (subframes, narrow, spacing) = match &ppdu.aggregate {
                    Some(layout) => (layout.subframes, layout.narrow, layout.spacing),
                    None => (0, None, 0),
                };
                let (before, sig_length) = narrow.unwrap_or((subframes, ppdu.length));
                clear(TXQ_C, 1 << 31);
                reg(TXQ_B).write_value(code << 12 & 0x1_f000 | ppdu.key << KEY_SHIFT | FORMAT_HT);
                clear(TXQ_C + 4, 8);
                let mut sig = u32::from(mcs) | (sig_length & 0xffff) << HT_SIG_LENGTH_SHIFT | HT_SIG_FIXED;
                if width == Width::Mhz40 {
                    sig |= HT_SIG_40;
                }
                if ppdu.aggregate.is_some() {
                    sig |= HT_SIG_AGGREGATE;
                }
                if short_gi {
                    sig |= HT_SIG_SHORT_GI;
                }
                reg(TXQ_B + 0xc).write_value(sig);
                reg(TXQ_B + 0x28).write_value(before | subframes << 7 | before << 14);
                reg(TXQ_C).write_value(spacing | spacing << 10 | spacing << 20);
                reg(TXQ_B + 0x34).write_value(1 << 22 | response << 6 | 4);
                let lengths = if narrow.is_some() { 2 } else { 1 };
                reg(TXQ_B + 0x30).write_value(ppdu.length & 0xffff | lengths << 22 | (u32::from(mcs) & 0xf) << 28);
                let entry = if short_gi { code - 10 } else { code };
                let power = self.power(entry, Width::Mhz20)
                    | self.power(entry, Width::Mhz40) << 8
                    | self.power(response, Width::Mhz20) << 16
                    | self.power(response, Width::Mhz40) << 24;
                reg(TXQ_B + 0x24).write_value(power);
                reg(TXQ_B + 8).write_value(1 << 20);
            }
            Rate::He { mcs, gi, dcm, er_su } => {
                let (subframes, spacing) = ppdu.aggregate.as_ref().map_or((1, 0), |layout| (layout.subframes, layout.spacing));
                let color = self.tables.with(|tables| tables.he.and_then(|he| he.color));
                clear(TXQ_C, 1 << 31);
                reg(TXQ_B).write_value(code << 12 & 0x1_f000 | ppdu.key << KEY_SHIFT | FORMAT_HE);
                clear(TXQ_C + 4, 8);
                let gi_ltf = he_gi(gi) as u32 + 1;
                let mut a1 = HE_SIG_A1 | u32::from(mcs) << 3 | u32::from(color.unwrap_or(0) & 0x3f) << 8 | gi_ltf << 21;
                if dcm {
                    a1 |= 1 << 7;
                }
                reg(TXQ_B + 0x18).write_value(a1);
                let a2 = HE_SIG_A2 | if er_su { HE_SIG_A2_ER_SU } else { 0 } | (ppdu.length & 0x1_ffff) << HE_SIG_A2_LENGTH_SHIFT;
                reg(TXQ_B + 0x1c).write_value(a2);
                reg(TXQ_B + 0x28).write_value(subframes | subframes << 7 | subframes << 14);
                reg(TXQ_C).write_value(spacing | spacing << 10 | spacing << 20);
                reg(TXQ_B + 0x34).write_value(1 << 22 | response << 6 | 4);
                let power = self.power(code, Width::Mhz20)
                    | self.power(code, Width::Mhz40) << 8
                    | self.power(response, Width::Mhz20) << 16
                    | self.power(response, Width::Mhz40) << 24;
                reg(TXQ_B + 0x24).write_value(power);
                reg(TXQ_B + 8).write_value(1 << 20);
            }
        }
        set(TXQ_C + 0xc, TXQ_GO);
        let finished = timeout(TX_WAIT, async {
            loop {
                if self.tx_done.load(Ordering::Acquire) & TXQ != 0 {
                    return true;
                }
                if self.tx_failed.load(Ordering::Acquire) & TXQ != 0 {
                    return false;
                }
                self.tx_ready.wait_async().await;
            }
        })
        .await;
        let Ok(done) = finished else {
            clear(TXQ_C + 0xc, TXQ_GO);
            if self.timeouts.fetch_add(1, Ordering::AcqRel) + 1 >= TIMEOUTS_BEFORE_RESET {
                self.rebuild().await;
            }
            return Err(Error::Timeout);
        };
        self.timeouts.store(0, Ordering::Relaxed);
        Ok((done, reg(TX_STATUS).read()))
    }

    async fn transmit(&self, frame: &[u8], attempts: &[(Rate, u8)]) -> Result<Delivery> {
        if attempts.is_empty() || frame.len() < 10 || frame.len() + FCS > 0xfff {
            return Err(Error::InvalidArgument);
        }
        for &(rate, _) in attempts {
            self.check(rate)?;
        }
        let mut tx = self.ready().await?;
        let unicast = frame[4] & 1 == 0;
        let key = self.key_entry(frame);
        let length = (frame.len() + FCS) as u32;
        let mut buffer = vec![0u8; TX_PREFIX + frame.len() + FCS];
        buffer[..4].copy_from_slice(&(length & 0x3fff).to_le_bytes());
        buffer[TX_PREFIX..TX_PREFIX + frame.len()].copy_from_slice(frame);
        let descriptor = tx.descriptors.as_mut_ptr() as usize;
        let seq = frame.get(22..24).map_or(0, |s| (u16::from_le_bytes([s[0], s[1]]) >> 4) as u8);
        let (aifsn, mut window, cw_max) = self.contention();
        let mut first = true;
        for &(rate, tries) in attempts {
            // HE data goes as an A-MPDU of one MPDU.
            let he = matches!(rate, Rate::He { .. });
            for _ in 0..tries {
                if !first {
                    buffer[TX_PREFIX + 1] |= 0x08;
                }
                first = false;
                buffer[2] = if he { seq } else { 0 };
                buffer[3] = if he { PREFIX_SINGLE } else { 0 };
                let total = buffer.len() as u32;
                unsafe {
                    core::ptr::write_volatile(
                        descriptor as *mut Descriptor,
                        Descriptor { w0: DESC_OWNER | DESC_EOF | total << DESC_LENGTH_SHIFT | total, buf: buffer.as_ptr() as u32, next: 0 },
                    );
                }
                let ack = match frame[0] {
                    _ if !unicast => ACK_NONE,
                    BLOCK_ACK_REQUEST => ACK_BLOCK,
                    _ => ACK_NORMAL,
                };
                let ppdu = if he {
                    let layout = Layout { subframes: 1, narrow: None, spacing: 0 };
                    Ppdu { length: length + DELIMITER, rate, ack, aggregate: Some(layout), key }
                } else {
                    Ppdu { length, rate, ack, aggregate: None, key }
                };
                let (done, status) = self.send_once(descriptor as u32, &ppdu, aifsn, window).await?;
                if !unicast {
                    return Ok(Delivery::Sent);
                }
                if done && status >> 12 & 0xf == 0 {
                    let rssi = (status >> 16) as u8 as i8;
                    return Ok(match ack {
                        ACK_BLOCK => Delivery::BlockAcked(block_ack(rssi)),
                        _ => Delivery::Acked { rssi },
                    });
                }
                window = (window * 2 + 1).min(cw_max);
            }
        }
        Ok(Delivery::NotAcked)
    }

    async fn transmit_aggregate(&self, frames: &[&[u8]], rate: Rate, spacing: u8) -> Result<Aggregated> {
        let (width, wide, limit, shortest) = match rate {
            Rate::Ht { mcs, width, .. } => {
                let wide = AGGREGATE_LIMIT[usize::from(mcs) & 7];
                (width, wide, if width == Width::Mhz40 { wide } else { wide / 2 }, spacing_length(spacing, width))
            }
            Rate::He { mcs, gi, dcm, .. } if mcs <= HE_MAX_MCS => {
                let limit = he_limit(mcs, gi, dcm);
                (Width::Mhz20, limit, limit, he_spacing_length(spacing, mcs, gi, dcm))
            }
            _ => return Err(Error::InvalidArgument),
        };
        let he = matches!(rate, Rate::He { .. });
        if frames.is_empty() || frames.iter().any(|f| f.len() < MAC_HEADER || f.len() + FCS > 0xfff) {
            return Err(Error::InvalidArgument);
        }
        self.check(rate)?;
        let mut tx = self.ready().await?;
        let mut buffers: Vec<Vec<u8>> = Vec::new();
        let mut total = 0;
        let mut trailing = 0;
        let mut narrow = None;
        for frame in frames.iter().take(AGGREGATE_MAX) {
            let psdu = (frame.len() + FCS) as u32;
            let padded = psdu.next_multiple_of(4);
            let delimited = (psdu + DELIMITER).next_multiple_of(4);
            let pad = shortest.saturating_sub(delimited) / 4;
            let subframe = DELIMITER + padded + DELIMITER * pad;
            if total + subframe > limit && !buffers.is_empty() {
                break;
            }
            if width == Width::Mhz40 && narrow.is_none() && total + subframe > wide / 2 && !buffers.is_empty() {
                narrow = Some((buffers.len() as u32, total - trailing));
            }
            trailing = padded - psdu + DELIMITER * pad;
            total += subframe;
            let seq = u16::from_le_bytes([frame[22], frame[23]]) >> 4;
            let mut buffer = vec![0u8; TX_PREFIX + frame.len() + FCS];
            buffer[..4].copy_from_slice(&(psdu & 0x3fff | u32::from(seq & 0xff) << 16).to_le_bytes());
            buffer[4] = pad as u8;
            buffer[5] = if he { 0 } else { pad as u8 };
            buffer[TX_PREFIX..TX_PREFIX + frame.len()].copy_from_slice(frame);
            buffers.push(buffer);
        }
        let count = buffers.len();
        let base = tx.descriptors.as_mut_ptr() as usize;
        let at = |i: usize| (base + i * core::mem::size_of::<Descriptor>()) as *mut Descriptor;
        for (i, buffer) in buffers.iter().enumerate() {
            let size = buffer.len() as u32;
            let last = i + 1 == count || narrow.is_some_and(|(before, _)| before as usize == i + 1);
            let next = if i + 1 == count { 0 } else { at(i + 1) as u32 };
            let w0 = DESC_OWNER | DESC_SOSF | if last { DESC_EOF } else { 0 } | size << DESC_LENGTH_SHIFT | size;
            unsafe { core::ptr::write_volatile(at(i), Descriptor { w0, buf: buffer.as_ptr() as u32, next }) };
        }
        let layout = Layout { subframes: count as u32, narrow, spacing: shortest };
        let key = self.key_entry(frames[0]);
        let ppdu = Ppdu { length: total - trailing, rate, ack: ACK_BLOCK, aggregate: Some(layout), key };
        let (aifsn, window, _) = self.contention();
        let (done, status) = self.send_once(base as u32, &ppdu, aifsn, window).await?;
        let sent = match narrow {
            Some((before, _)) if status & TX_STATUS_40 == 0 => before as usize,
            _ => count,
        };
        let block_ack = (done && status >> 12 & 0xf == 0).then(|| block_ack((status >> 16) as u8 as i8));
        drop(buffers);
        Ok(Aggregated { sent, block_ack })
    }

    async fn receive(&self) -> Received {
        loop {
            if self.fatal.swap(false, Ordering::AcqRel) {
                devkit::error!("wifi: MAC error");
                self.rebuild().await;
            }
            {
                let mut rx = self.rx.lock_async().await;
                if let Some(rx) = rx.as_mut() {
                    let trailer = |frame: &[u8]| self.tables.with(|tables| tables.trailer(frame));
                    while let Some(received) = rx.take(self.channel.load(Ordering::Relaxed), &trailer) {
                        if let Some(received) = received {
                            return received;
                        }
                    }
                }
            }
            self.rx_ready.wait_async().await;
        }
    }
}

impl Mac for Wifi {
    fn address(&self) -> [u8; 6] {
        modem::mac_address(0)
    }

    async fn start(&self) -> Result<()> {
        self.shared.start().await
    }

    async fn stop(&self) {
        self.shared.stop().await
    }

    fn capabilities(&self) -> Capabilities {
        Capabilities {
            ht: Some(HtCapabilities {
                width_40: true,
                short_gi_20: true,
                short_gi_40: true,
                rx_stbc: true,
                max_ampdu_exponent: 0,
                min_mpdu_spacing: 0,
                rx_block_acks: RX_BA_SLOTS as u8,
            }),
            he: Some(HeCapabilities { mac: HE_MAC_CAPABILITIES, phy: HE_PHY_CAPABILITIES, max_mcs: HE_MAX_MCS }),
            ciphers: &CIPHERS,
        }
    }

    async fn set_channel(&self, channel: u8, secondary: Secondary) -> Result<()> {
        let fits = match secondary {
            Secondary::None => (1..=14).contains(&channel),
            Secondary::Above => (1..=9).contains(&channel),
            Secondary::Below => (5..=13).contains(&channel),
        };
        if !fits {
            return Err(Error::InvalidArgument);
        }
        let state = self.shared.state.lock_async().await;
        if !state.started {
            return Err(Error::Unsupported);
        }
        self.shared.retune(channel, secondary);
        Ok(())
    }

    fn set_filter(&self, filter: Filter) {
        self.shared.set_filter(filter);
    }

    fn set_max_power(&self, dbm: i8) {
        self.shared.max_power.store(dbm, Ordering::Relaxed);
        if self.shared.on.load(Ordering::Acquire) {
            self.shared.set_response_powers();
        }
    }

    fn set_contention(&self, contention: Option<Contention>) {
        self.shared.contention.with(|c| *c = contention.unwrap_or(CONTENTION));
    }

    async fn set_awake(&self, awake: bool) -> Result<()> {
        self.shared.set_awake(awake).await
    }

    async fn transmit(&self, frame: &[u8], attempts: &[(Rate, u8)]) -> Result<Delivery> {
        self.shared.transmit(frame, attempts).await
    }

    async fn transmit_aggregate(&self, frames: &[&[u8]], rate: Rate, spacing: u8) -> Result<Aggregated> {
        self.shared.transmit_aggregate(frames, rate, spacing).await
    }

    fn add_rx_block_ack(&self, peer: [u8; 6], tid: u8, start: u16) -> Result<()> {
        self.shared.add_rx_block_ack(peer, tid, start)
    }

    fn remove_rx_block_ack(&self, peer: [u8; 6], tid: u8) {
        self.shared.remove_rx_block_ack(peer, tid)
    }

    fn add_key(&self, peer: [u8; 6], key_id: u8, group: bool, cipher: Cipher, key: &[u8]) -> Result<()> {
        self.shared.add_key(peer, key_id, group, cipher, key)
    }

    fn remove_key(&self, peer: [u8; 6], key_id: u8, group: bool) {
        self.shared.remove_key(peer, key_id, group)
    }

    fn set_he(&self, link: Option<HeLink>) {
        self.shared.set_he(link)
    }

    async fn receive(&self) -> Received {
        self.shared.receive().await
    }
}
