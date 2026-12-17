/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::vec::Vec;
use core::future::Future;

use super::{Error, Result};
use crate::time::Instant;

/// The non-HT rates of 2.4 GHz: DSSS/CCK, then OFDM.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LegacyRate {
    Mbps1,
    Mbps2,
    Mbps5_5,
    Mbps11,
    Mbps6,
    Mbps9,
    Mbps12,
    Mbps18,
    Mbps24,
    Mbps36,
    Mbps48,
    Mbps54,
}

impl LegacyRate {
    /// In units of 500 kb/s, as in the Supported Rates element.
    pub const fn units(self) -> u8 {
        match self {
            Self::Mbps1 => 2,
            Self::Mbps2 => 4,
            Self::Mbps5_5 => 11,
            Self::Mbps11 => 22,
            Self::Mbps6 => 12,
            Self::Mbps9 => 18,
            Self::Mbps12 => 24,
            Self::Mbps18 => 36,
            Self::Mbps24 => 48,
            Self::Mbps36 => 72,
            Self::Mbps48 => 96,
            Self::Mbps54 => 108,
        }
    }

    pub const fn from_units(units: u8) -> Option<Self> {
        Some(match units {
            2 => Self::Mbps1,
            4 => Self::Mbps2,
            11 => Self::Mbps5_5,
            22 => Self::Mbps11,
            12 => Self::Mbps6,
            18 => Self::Mbps9,
            24 => Self::Mbps12,
            36 => Self::Mbps18,
            48 => Self::Mbps24,
            72 => Self::Mbps36,
            96 => Self::Mbps48,
            108 => Self::Mbps54,
            _ => return None,
        })
    }

    pub const fn is_ofdm(self) -> bool {
        !matches!(self, Self::Mbps1 | Self::Mbps2 | Self::Mbps5_5 | Self::Mbps11)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Width {
    Mhz20,
    Mhz40,
}

/// The guard interval and HE-LTF size of an HE PPDU.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HeGi {
    Gi08Ltf2x,
    Gi16Ltf2x,
    Gi32Ltf4x,
}

/// How a PPDU is modulated.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Rate {
    Legacy(LegacyRate),
    /// One spatial stream: MCS 0 to 7.
    Ht { mcs: u8, width: Width, short_gi: bool },
    /// HE SU, or HE ER SU with `er_su`, of one spatial stream at 20 MHz.
    He { mcs: u8, gi: HeGi, dcm: bool, er_su: bool },
}

impl From<LegacyRate> for Rate {
    fn from(rate: LegacyRate) -> Self {
        Self::Legacy(rate)
    }
}

/// Where the secondary 20 MHz channel of a 40 MHz one is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Secondary {
    None,
    Above,
    Below,
}

/// What the MAC can do of IEEE 802.11n.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct HtCapabilities {
    pub width_40: bool,
    pub short_gi_20: bool,
    pub short_gi_40: bool,
    pub rx_stbc: bool,
    /// The Maximum A-MPDU Length Exponent that it receives.
    pub max_ampdu_exponent: u8,
    /// The Minimum MPDU Start Spacing code that it needs.
    pub min_mpdu_spacing: u8,
    /// Block Ack agreements as recipient, at most.
    pub rx_block_acks: u8,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cipher {
    Wep40,
    Wep104,
    Tkip,
    Ccmp128,
    Gcmp128,
    Gcmp256,
}

impl Cipher {
    /// What follows the MAC header in a protected frame, and what follows its
    /// body, in bytes.
    pub const fn overhead(self) -> (usize, usize) {
        match self {
            Self::Wep40 | Self::Wep104 => (4, 4),
            Self::Tkip => (8, 12),
            Self::Ccmp128 => (8, 8),
            Self::Gcmp128 | Self::Gcmp256 => (8, 16),
        }
    }
}

/// What the MAC can do of IEEE 802.11ax.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct HeCapabilities {
    /// The HE MAC and HE PHY Capabilities Information of the HE
    /// Capabilities element.
    pub mac: [u8; 6],
    pub phy: [u8; 11],
    /// The highest HE-MCS of one spatial stream.
    pub max_mcs: u8,
}

/// The MAC's part in an HE BSS that the station joined.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct HeLink {
    pub aid: u16,
    /// `None` while the BSS Color is disabled.
    pub color: Option<u8>,
    pub partial_color: bool,
    /// The Default PE Duration of the AP's HE Operation, in units of 4 µs.
    pub default_pe: u8,
    /// The packet extension that the AP needs, in µs.
    pub padding_us: u8,
    /// The AP takes HE ER SU PPDUs.
    pub er_su: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Capabilities {
    pub ht: Option<HtCapabilities>,
    pub he: Option<HeCapabilities>,
    /// Those that the hardware protects frames with, given a key.
    pub ciphers: &'static [Cipher],
}

/// The answer to an A-MPDU.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BlockAck {
    /// Of the first sequence number in the bitmap.
    pub start: u16,
    /// Bit n acknowledges sequence number `start + n`.
    pub bitmap: u64,
    pub rssi: i8,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Aggregated {
    /// The first this many frames were sent; the rest are left out.
    pub sent: usize,
    /// `None` if no Block Ack came.
    pub block_ack: Option<BlockAck>,
}

/// Which frames are received.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Filter {
    Off,
    /// Frames to our address, group frames, and the beacons and probe
    /// responses of any BSS.
    Scan,
    /// Frames to our address and group frames, of the BSS with this BSSID.
    Bss([u8; 6]),
    /// Every frame, of any address, acknowledging none.
    Monitor,
}

/// A frame as received: the MPDU from its header, without the FCS.
pub struct Received {
    pub frame: Vec<u8>,
    pub rssi: i8,
    pub channel: u8,
    /// When its first bit came in.
    pub at: Instant,
    /// `None` for a modulation that `Rate` does not have.
    pub rate: Option<Rate>,
    /// It came in an A-MPDU.
    pub aggregated: bool,
    /// The hardware decrypted it with a key of `add_key` and checked its MIC:
    /// the Protected bit and the cipher's header stay, the MIC does not.
    pub decrypted: bool,
}

/// How a transmission contends for the medium.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Contention {
    /// Slots after SIFS before the backoff.
    pub aifsn: u8,
    /// Contention windows, in slots: `2^n - 1`.
    pub cw_min: u16,
    pub cw_max: u16,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Delivery {
    /// To a group address, which nothing acknowledges.
    Sent,
    /// With the signal strength of the acknowledgement.
    Acked { rssi: i8 },
    /// What answered a Block Ack Request.
    BlockAcked(BlockAck),
    NotAcked,
}

/// A soft MAC: it sends and receives whole frames on a channel, and leaves
/// the rest of IEEE 802.11 to its user. One task at a time may receive, and
/// one may transmit.
pub trait Mac: Send + Sync + 'static {
    /// Of the station.
    fn address(&self) -> [u8; 6];

    fn capabilities(&self) -> Capabilities;

    /// Powers the radio on, on channel 1, with the filter `Off`.
    fn start(&self) -> impl Future<Output = Result<()>> + Send;

    fn stop(&self) -> impl Future<Output = ()> + Send;

    /// The primary channel, 1 to 14. `InvalidArgument` for a secondary one
    /// outside the band, or without 40 MHz.
    fn set_channel(&self, channel: u8, secondary: Secondary) -> impl Future<Output = Result<()>> + Send;

    fn set_filter(&self, filter: Filter);

    /// The most it transmits at, in dBm, at any rate and for responses too.
    /// Below that, each rate has the power of the hardware's own tables.
    fn set_max_power(&self, dbm: i8);

    /// For the frames transmitted after it; `None` is the MAC's own.
    fn set_contention(&self, contention: Option<Contention>);

    /// Asleep, the radio neither receives nor transmits, and draws little; it
    /// keeps its channel, filter and keys. `transmit` fails with `Unsupported`
    /// then. It starts awake.
    fn set_awake(&self, awake: bool) -> impl Future<Output = Result<()>> + Send;

    /// Sends the MPDU, from its header, without the FCS. The duration field
    /// is the hardware's. A frame to a unicast address goes at each rate of
    /// `attempts` that many times, with the Retry bit after the first, until
    /// it is acknowledged, or for a Block Ack Request, answered with a Block
    /// Ack; a group frame goes once, at the first. An HE rate takes only QoS
    /// Data and QoS Null frames to a unicast address.
    fn transmit(&self, frame: &[u8], attempts: &[(Rate, u8)]) -> impl Future<Output = Result<Delivery>> + Send;

    /// Sends QoS Data MPDUs of one TID to one receiver as an A-MPDU, once, at
    /// an HT or HE `rate`, with `spacing` as the receiver's Minimum MPDU Start
    /// Spacing code. Sends as many from the first as the hardware takes in
    /// one PPDU.
    fn transmit_aggregate(&self, frames: &[&[u8]], rate: Rate, spacing: u8) -> impl Future<Output = Result<Aggregated>> + Send;

    /// Answers A-MPDUs and Block Ack Requests of `tid` from `peer` with a
    /// Block Ack, from `start`. `InUse` when there are as many as
    /// `rx_block_acks`.
    fn add_rx_block_ack(&self, peer: [u8; 6], tid: u8, start: u16) -> Result<()>;

    fn remove_rx_block_ack(&self, peer: [u8; 6], tid: u8);

    /// A pairwise key of `peer`, or with `group` a group key of the BSS
    /// `peer`, of a cipher of `capabilities`. From then on, frames from `peer`
    /// that it protects come decrypted, and frames to `peer` with the
    /// Protected bit go protected with the pairwise key: they carry the
    /// cipher's header, with its PN, and space for its MIC, which the
    /// hardware fills. `InUse` when there is no room.
    fn add_key(&self, _peer: [u8; 6], _key_id: u8, _group: bool, _cipher: Cipher, _key: &[u8]) -> Result<()> {
        Err(Error::Unsupported)
    }

    fn remove_key(&self, _peer: [u8; 6], _key_id: u8, _group: bool) {}

    /// For the HE BSS joined, or `None` after it. HE PPDUs carry its BSS
    /// Color and padding.
    fn set_he(&self, _link: Option<HeLink>) {}

    /// The next frame. Those that came while none was awaited are kept, up to
    /// a few.
    fn receive(&self) -> impl Future<Output = Received> + Send;
}
