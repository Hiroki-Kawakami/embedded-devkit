/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::vec::Vec;
use core::future::Future;

use super::Result;
use crate::time::Instant;

/// The legacy rates of 2.4 GHz: DSSS/CCK, then OFDM.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Rate {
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

impl Rate {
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
    NotAcked,
}

/// A soft MAC: it sends and receives whole frames on a channel, and leaves
/// the rest of IEEE 802.11 to its user. One task at a time may receive, and
/// one may transmit.
pub trait Mac: Send + Sync + 'static {
    /// Of the station.
    fn address(&self) -> [u8; 6];

    /// Powers the radio on, on channel 1, with the filter `Off`.
    fn start(&self) -> impl Future<Output = Result<()>> + Send;

    fn stop(&self) -> impl Future<Output = ()> + Send;

    /// 1 to 14, with 20 MHz.
    fn set_channel(&self, channel: u8) -> impl Future<Output = Result<()>> + Send;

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
    /// is the hardware's. A frame to a unicast address is sent again, with
    /// the Retry bit, up to `retries` times until it is acknowledged.
    fn transmit(&self, frame: &[u8], rate: Rate, retries: u8) -> impl Future<Output = Result<Delivery>> + Send;

    /// The next frame. Those that came while none was awaited are kept, up to
    /// a few.
    fn receive(&self) -> impl Future<Output = Received> + Send;
}
