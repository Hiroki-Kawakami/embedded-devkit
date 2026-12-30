/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The DWC2 as a host, by its buffer DMA. The one with descriptors cannot do split
 * transactions.
 */

use core::sync::atomic::{Ordering, fence};

use devkit::hal::usb::{ControlData, EndpointType, HostEvent, Pipe, PipeConfig, Setup, Speed};
use devkit::hal::{Error, Result};
use devkit::heap::Caps;
use devkit::sync::{Semaphore, Signal, Spinlock};
use devkit::time::{Duration, Instant};
use devkit::{IoBuffer, IoSlice, IoSliceMut, cache, executor};

use super::regs::*;
use super::{ALL_TX_FIFOS, FORCE_MODE_DELAY, Phy, flush_rx, flush_tx, reset_core, select_phy};

mod schedule;
mod segment;

use schedule::Step;
use segment::{Pid, Segment};

const PIPES: usize = 32;
const MAX_CHANNELS: usize = 16;
/// Channels that bulk transfers leave to the others: one that waits for the
/// device keeps its channel.
const RESERVED_CHANNELS: usize = 4;
/// The bits of a channel's counters are these and what the core says.
const MIN_BYTE_COUNTER: u32 = 11;
const MIN_PACKET_COUNTER: u32 = 4;
const SETUP_BYTES: usize = 8;

const BURST_INCR4: u32 = 3;
const OTG_MODE_HNP: u32 = 0;
const SPLIT_POSITION_ALL: u32 = 3;
const PORT_SPEED_HIGH: u32 = 0;
const PORT_SPEED_FULL: u32 = 1;

/// Of the PHY for full and low speed, the clock and what it counts in a frame:
/// at low speed, the clock is an eighth.
const CLOCK_48MHZ: u32 = 1;
const CLOCK_6MHZ: u32 = 2;
const FRAME_48MHZ: u32 = 48_000;
const FRAME_6MHZ: u32 = 6_000;

const RESET_HOLD: Duration = Duration::from_millis(50);
const RESET_RECOVERY: Duration = Duration::from_millis(20);
const RECOVERY_RETRY: Duration = Duration::from_secs(1);
const CANCEL_TIMEOUT: Duration = Duration::from_millis(20);
/// Two microframes, or two frames.
const HIGH_SPEED_HALT_TIMEOUT: Duration = Duration::from_micros(250);
const FULL_SPEED_HALT_TIMEOUT: Duration = Duration::from_millis(2);

struct PipeState {
    config: PipeConfig,
    max_packet: usize,
    /// Packets in a (micro)frame.
    multi: usize,
    /// In (micro)frames of the bus of the port.
    interval: u16,
    /// Since the last reset.
    is_usable: bool,
    is_data1: bool,
    pings: bool,
    /// When an interrupt endpoint is due.
    next_frame: u16,
    segment: Option<Segment>,
}

impl PipeState {
    fn is_periodic(&self) -> bool {
        self.config.kind == EndpointType::Interrupt
    }
}

struct State {
    channels: usize,
    /// What a channel can be given at once.
    max_bytes: usize,
    max_packets: usize,
    /// The pipe that has the channel, until it halts.
    owners: [Option<usize>; MAX_CHANNELS],
    pipes: [Option<PipeState>; PIPES],
    /// Where to look first for a pipe that waits for a channel.
    first_pipe: usize,
    is_started: bool,
    is_enabled: bool,
    is_resetting: bool,
    speed: Speed,
    has_connected: bool,
    has_disconnected: bool,
    /// `HostEvent::Connected` was the last event.
    is_reported: bool,
    /// The core is reset after a device is gone, as channels may hang.
    needs_recovery: bool,
}

/// The controller, and what its interrupt wakes. The SoC gives its interrupt
/// to `handler` with a pointer to it.
pub struct Controller {
    regs: Dwc2,
    phy: Phy,
    state: Spinlock<State>,
    port_changed: Signal<()>,
    enabled: Signal<()>,
    /// Lets one transfer after the other on each pipe.
    turns: [Semaphore; PIPES],
    wakes: [Signal<()>; PIPES],
}

impl Controller {
    /// # Safety
    /// `address` must be that of a DWC2 with `phy`.
    pub const unsafe fn new(address: usize, phy: Phy) -> Self {
        Self {
            regs: unsafe { Dwc2::new(address) },
            phy,
            state: Spinlock::new(State {
                channels: 0,
                max_bytes: 0,
                max_packets: 0,
                owners: [None; MAX_CHANNELS],
                pipes: [const { None }; PIPES],
                first_pipe: 0,
                is_started: false,
                is_enabled: false,
                is_resetting: false,
                speed: Speed::High,
                has_connected: false,
                has_disconnected: false,
                is_reported: false,
                needs_recovery: false,
            }),
            port_changed: Signal::new(),
            enabled: Signal::new(),
            turns: [const { Semaphore::new(1, 1) }; PIPES],
            wakes: [const { Signal::new() }; PIPES],
        }
    }

    /// Sets up the controller, which the SoC has reset and clocked.
    pub async fn start(&self) -> Result<()> {
        self.state.with(|state| {
            state.has_disconnected = false;
            state.is_reported = false;
        });
        self.bring_up().await?;
        self.state.with(|state| state.is_started = true);
        Ok(())
    }

    pub fn stop(&self) {
        let regs = self.regs;
        regs.gahbcfg().modify(|w| w.set_global_int_en(false));
        self.change_port(|w| w.set_power(false));
        let _ = reset_core(regs);
        self.state.with(|state| {
            state.is_started = false;
            state.has_connected = false;
            self.lose_device(state);
            state.needs_recovery = false;
        });
        self.wake_all();
    }

    async fn bring_up(&self) -> Result<()> {
        let regs = self.regs;
        let set_phy = || {
            select_phy(regs, self.phy);
            regs.gusbcfg().modify(|w| {
                w.set_srp_capable(false);
                // The core has the pull-downs of the data lines only with this.
                w.set_hnp_capable(regs.ghwcfg2().read().otg_mode() == OTG_MODE_HNP);
            });
        };
        regs.gahbcfg().modify(|w| w.set_global_int_en(false));
        regs.pcgcctl().write(|w| w.0 = 0);
        set_phy();
        reset_core(regs)?;
        set_phy();
        // Without session sensing, the core is told that VBUS is there.
        regs.gotgctl().modify(|w| {
            w.set_bvalid_override_en(false);
            w.set_vbus_valid_override_en(true);
            w.set_vbus_valid_override(true);
            w.set_avalid_override_en(true);
            w.set_avalid_override(true);
        });
        regs.gusbcfg().modify(|w| {
            w.set_force_host(true);
            w.set_force_device(false);
        });
        executor::sleep(FORCE_MODE_DELAY).await;

        regs.hcfg().write(|w| {
            if self.phy == Phy::FullSpeed {
                w.set_phy_clock(CLOCK_48MHZ);
                w.set_full_speed_only(true);
            }
        });
        // At least two bulk packets, and the largest one of an interrupt endpoint.
        let (non_periodic_words, periodic_words) = match self.phy {
            Phy::Utmi16 => (256, 256),
            Phy::FullSpeed => (48, 32),
        };
        let config = regs.ghwcfg3().read();
        let rx_words = config.fifo_words() - non_periodic_words - periodic_words;
        regs.grxfsiz().write(|w| w.0 = rx_words);
        regs.gnptxfsiz().write(|w| {
            w.set_start(rx_words);
            w.set_words(non_periodic_words);
        });
        regs.hptxfsiz().write(|w| {
            w.set_start(rx_words + non_periodic_words);
            w.set_words(periodic_words);
        });
        flush_tx(regs, ALL_TX_FIFOS);
        flush_rx(regs);
        self.state.with(|state| {
            state.channels = regs.ghwcfg2().read().last_channel() as usize + 1;
            state.max_bytes = (1 << (MIN_BYTE_COUNTER + config.byte_counter())) - 1;
            state.max_packets = (1 << (MIN_PACKET_COUNTER + config.packet_counter())) - 1;
            state.owners = [None; MAX_CHANNELS];
            state.is_resetting = false;
            state.has_connected = false;
            state.needs_recovery = false;
            for channel in 0..state.channels {
                regs.hcint(channel).write(|w| w.0 = u32::MAX);
                regs.hcintmsk(channel).write(|w| w.set_halted(true));
            }
        });
        regs.haintmsk().write(|w| w.0 = u32::MAX);
        regs.gintsts().write(|w| w.0 = u32::MAX);
        regs.gintmsk().write(|w| {
            w.set_port(true);
            w.set_channels(true);
            w.set_disconnected(true);
        });
        regs.gahbcfg().write(|w| {
            w.set_burst(BURST_INCR4);
            w.set_dma_en(true);
            w.set_global_int_en(true);
        });
        self.change_port(|w| w.set_power(true));
        Ok(())
    }

    fn change_port(&self, change: impl FnOnce(&mut Hprt)) {
        self.state.with(|_| self.write_port(change));
    }

    /// Without what writing ones would clear, or disable. Under the lock.
    fn write_port(&self, change: impl FnOnce(&mut Hprt)) {
        self.regs.hprt().modify(|w| {
            w.set_connect_detected(false);
            w.set_enabled(false);
            w.set_enable_changed(false);
            w.set_over_current_changed(false);
            change(w);
        });
    }

    pub async fn event(&self) -> HostEvent {
        loop {
            let (event, recovers) = self.state.with(|state| {
                if state.needs_recovery {
                    (None, true)
                } else if core::mem::take(&mut state.has_disconnected) {
                    state.is_reported = false;
                    (Some(HostEvent::Disconnected), false)
                } else if core::mem::take(&mut state.has_connected) {
                    state.is_reported = true;
                    (Some(HostEvent::Connected), false)
                } else {
                    (None, false)
                }
            });
            if let Some(event) = event {
                return event;
            }
            if !recovers {
                self.port_changed.wait_async().await;
            } else if let Err(error) = self.bring_up().await {
                devkit::error!("USB: the host does not recover: {error:?}");
                executor::sleep(RECOVERY_RETRY).await;
            }
        }
    }

    pub fn is_connected(&self) -> bool {
        self.state.with(|state| state.is_started && !state.needs_recovery && self.regs.hprt().read().connected())
    }

    pub async fn reset(&self) -> Result<Speed> {
        struct EndReset<'a>(&'a Controller);
        impl Drop for EndReset<'_> {
            fn drop(&mut self) {
                self.0.change_port(|w| w.set_reset(false));
                self.0.state.with(|state| state.is_resetting = false);
            }
        }

        if !self.is_connected() {
            return Err(Error::Closed);
        }
        self.state.with(|state| {
            state.is_resetting = true;
            state.is_enabled = false;
            self.end_all(state);
        });
        self.wake_all();
        self.enabled.try_take();
        let resetting = EndReset(self);
        self.change_port(|w| w.set_reset(true));
        executor::sleep(RESET_HOLD).await;
        self.change_port(|w| w.set_reset(false));
        let _ = executor::timeout(RESET_RECOVERY, self.enabled.wait_async()).await;
        executor::sleep(RESET_RECOVERY).await;
        drop(resetting);
        self.state.with(|state| if state.is_enabled { Ok(state.speed) } else { Err(Error::Closed) })
    }

    pub fn open(&self, config: &PipeConfig) -> Result<Pipe> {
        let is_periodic = config.kind == EndpointType::Interrupt;
        let is_high = config.speed == Speed::High;
        let max_packet = usize::from(config.max_packet & 0x7ff);
        let multi = if is_periodic && is_high { usize::from(config.max_packet >> 11 & 3) + 1 } else { 1 };
        if max_packet == 0 {
            return Err(Error::InvalidArgument);
        }
        if config.kind == EndpointType::Isochronous {
            return Err(Error::Unsupported);
        }
        self.state.with(|state| {
            if !state.is_enabled {
                return Err(Error::Closed);
            }
            if config.split.is_some() != (state.speed == Speed::High && !is_high) {
                return Err(Error::InvalidArgument);
            }
            let free = state.pipes.iter().position(Option::is_none).ok_or(Error::InUse)?;
            state.pipes[free] = Some(PipeState {
                config: *config,
                max_packet,
                multi,
                interval: schedule::interval(config),
                is_usable: true,
                is_data1: false,
                pings: false,
                next_frame: self.frame(),
                segment: None,
            });
            Ok(Pipe(free as u8))
        })
    }

    pub fn close(&self, pipe: Pipe) {
        self.state.with(|state| state.pipes[usize::from(pipe.0)] = None);
    }

    pub fn clear(&self, pipe: Pipe) {
        self.state.with(|state| {
            if let Some(pipe) = &mut state.pipes[usize::from(pipe.0)] {
                pipe.is_data1 = false;
            }
        });
    }

    pub async fn control(&self, pipe: Pipe, setup: &Setup, data: ControlData<'_>) -> Result<usize> {
        let length = match &data {
            ControlData::None => 0,
            ControlData::In(buffer) => buffer.len(),
            ControlData::Out(data) => data.len(),
        };
        if length != usize::from(setup.length) || length != 0 && setup.is_in() != matches!(data, ControlData::In(_)) {
            return Err(Error::InvalidArgument);
        }
        let _turn = self.turn(pipe).await;
        let max_packet = self.max_packet(pipe, EndpointType::Control, None)?;
        let mut bounce = bounce_buffer(max_packet.max(SETUP_BYTES))?;
        bounce[..SETUP_BYTES].copy_from_slice(&setup.to_bytes());
        self.send(pipe, Pid::Setup, &bounce.slice(..SETUP_BYTES)).await?;
        let moved = match data {
            ControlData::In(mut buffer) if length != 0 => {
                self.receive_all(pipe, Pid::Data1, max_packet, &mut buffer, Some(bounce)).await?
            }
            ControlData::Out(data) if length != 0 => {
                self.send_all(pipe, Pid::Data1, max_packet, &data).await?;
                length
            }
            _ => 0,
        };
        let status_is_in = length == 0 || !setup.is_in();
        self.run(pipe, Segment::new(Pid::Data1, status_is_in, 0, 0)).await?;
        Ok(moved)
    }

    pub async fn write(&self, pipe: Pipe, data: IoSlice<'_>, zlp: bool) -> Result<()> {
        let _turn = self.turn(pipe).await;
        let max_packet = self.max_packet(pipe, EndpointType::Bulk, Some(false))?;
        if !data.is_empty() {
            self.send_all(pipe, Pid::Next, max_packet, &data).await?;
        }
        if data.is_empty() || zlp && data.len().is_multiple_of(max_packet) {
            self.run(pipe, Segment::new(Pid::Next, false, 0, 0)).await?;
        }
        Ok(())
    }

    pub async fn read(&self, pipe: Pipe, mut buffer: IoSliceMut<'_>) -> Result<usize> {
        let _turn = self.turn(pipe).await;
        let max_packet = self.max_packet(pipe, EndpointType::Bulk, Some(true))?;
        self.receive_all(pipe, Pid::Next, max_packet, &mut buffer, None).await
    }

    async fn turn(&self, pipe: Pipe) -> Turn<'_> {
        let turn = &self.turns[usize::from(pipe.0)];
        turn.take_async().await;
        Turn(turn)
    }

    /// `kind` is `Control`, or anything else for the other ones.
    fn max_packet(&self, pipe: Pipe, kind: EndpointType, is_in: Option<bool>) -> Result<usize> {
        self.state.with(|state| {
            let pipe = state.pipes[usize::from(pipe.0)].as_ref().filter(|pipe| pipe.is_usable).ok_or(Error::Closed)?;
            let is_control = pipe.config.kind == EndpointType::Control;
            if is_control != (kind == EndpointType::Control)
                || is_in.is_some_and(|is_in| is_in != (pipe.config.endpoint & 0x80 != 0))
            {
                return Err(Error::InvalidArgument);
            }
            Ok(pipe.max_packet)
        })
    }

    async fn send_all(&self, pipe: Pipe, first: Pid, max_packet: usize, data: &IoSlice<'_>) -> Result<()> {
        check_aligned(data.as_ptr())?;
        // The DMA takes only addresses that are multiples of 4.
        if max_packet % 4 == 0 || data.len() <= max_packet {
            return self.send(pipe, first, data).await;
        }
        let mut pid = first;
        let mut bounce = bounce_buffer(max_packet)?;
        for packet in data.chunks(max_packet) {
            bounce[..packet.len()].copy_from_slice(packet);
            self.send(pipe, pid, &bounce.slice(..packet.len())).await?;
            pid = pid.after(1);
        }
        Ok(())
    }

    async fn send(&self, pipe: Pipe, pid: Pid, data: &IoSlice<'_>) -> Result<()> {
        cache::writeback(data.as_ptr(), data.len());
        self.run(pipe, Segment::new(pid, false, data.as_ptr().addr() as u32, data.len())).await.map(|_| ())
    }

    /// Whole packets go into `buffer`, and what does not fit as one through
    /// `bounce`, since the device may send more than there is room for.
    async fn receive_all(
        &self,
        pipe: Pipe,
        first: Pid,
        max_packet: usize,
        buffer: &mut IoSliceMut<'_>,
        mut bounce: Option<IoBuffer>,
    ) -> Result<usize> {
        check_aligned(buffer.as_ptr())?;
        let mut pid = first;
        let mut offset = 0;
        while offset < buffer.len() {
            let left = buffer.len() - offset;
            let packets = if max_packet % 4 == 0 { left / max_packet } else { 0 };
            if packets != 0 {
                let len = packets * max_packet;
                let received = self.receive(pipe, pid, &mut buffer.slice_mut(offset..offset + len)).await?;
                offset += received;
                if received < len {
                    break;
                }
                pid = pid.after(packets);
            } else {
                if bounce.is_none() {
                    bounce = Some(bounce_buffer(max_packet)?);
                }
                let packet = bounce.as_mut().unwrap();
                let received = self.receive(pipe, pid, &mut packet.slice_mut(..max_packet)).await?;
                if received > left {
                    return Err(Error::Overflow);
                }
                buffer[offset..offset + received].copy_from_slice(&packet[..received]);
                offset += received;
                if received < max_packet {
                    break;
                }
                pid = pid.after(1);
            }
        }
        Ok(offset)
    }

    async fn receive(&self, pipe: Pipe, pid: Pid, buffer: &mut IoSliceMut<'_>) -> Result<usize> {
        // A line that the CPU wrote to could be evicted over what the DMA writes.
        cache::writeback(buffer.as_ptr(), buffer.len());
        let segment = Segment::new(pid, true, buffer.as_ptr().addr() as u32, buffer.len());
        let result = self.run(pipe, segment).await;
        unsafe { cache::invalidate(buffer.as_ptr(), buffer.len()) };
        result
    }

    /// Returns how much was moved. If this is dropped, the memory of the segment
    /// is no longer used.
    async fn run(&self, pipe: Pipe, segment: Segment) -> Result<usize> {
        let index = usize::from(pipe.0);
        fence(Ordering::SeqCst);
        self.state.with(|state| {
            let is_enabled = state.is_enabled;
            let pipe = state.pipes[index].as_mut().filter(|pipe| is_enabled && pipe.is_usable).ok_or(Error::Closed)?;
            pipe.segment = Some(segment);
            if pipe.is_periodic() {
                schedule::set_due(pipe, self.frame());
            }
            self.schedule(state);
            Ok::<_, Error>(())
        })?;
        let running = Running { controller: self, pipe: index };
        loop {
            let result = self.state.with(|state| {
                let segment = &mut state.pipes[index].as_mut()?.segment;
                let result = segment.as_ref()?.result?;
                *segment = None;
                Some(result)
            });
            if let Some(result) = result {
                core::mem::forget(running);
                fence(Ordering::SeqCst);
                return result;
            }
            self.wakes[index].wait_async().await;
        }
    }

    /// In frames, or microframes at high speed.
    fn frame(&self) -> u16 {
        self.regs.hfnum().read().number() as u16
    }

    /// Starts what is due, as far as there are channels.
    fn schedule(&self, state: &mut State) {
        if !state.is_enabled {
            return;
        }
        let now = self.frame();
        let mut waits_for_frame = false;
        let first = state.first_pipe;
        for bulk in [false, true] {
            for index in (first..PIPES).chain(0..first) {
                let Some(pipe) = &mut state.pipes[index] else { continue };
                if (pipe.config.kind == EndpointType::Bulk) != bulk || !pipe.is_waiting() {
                    continue;
                }
                let frame = match schedule::when(pipe, now) {
                    Step::Now(frame) => frame,
                    Step::Later => {
                        waits_for_frame = true;
                        continue;
                    }
                };
                let usable = if bulk { state.channels.saturating_sub(RESERVED_CHANNELS) } else { state.channels };
                let mut free = (0..state.channels).filter(|&channel| state.owners[channel].is_none());
                let used = state.owners.iter().flatten().count();
                let Some(channel) = free.next().filter(|_| used < usable) else {
                    waits_for_frame |= pipe.is_periodic();
                    continue;
                };
                state.owners[channel] = Some(index);
                state.first_pipe = (index + 1) % PIPES;
                let max_packets = state.max_packets.min(state.max_bytes / pipe.max_packet);
                self.start_channel(pipe, channel, frame, max_packets);
            }
        }
        self.regs.gintmsk().modify(|w| {
            if waits_for_frame && !w.start_of_frame() {
                self.regs.gintsts().write(|w| w.set_start_of_frame(true));
            }
            w.set_start_of_frame(waits_for_frame);
        });
    }

    fn start_channel(&self, pipe: &mut PipeState, channel: usize, frame: u16, max_packets: usize) {
        let is_periodic = pipe.is_periodic();
        let config = pipe.config;
        let segment = pipe.segment.as_mut().unwrap();
        let limit = match (config.split.is_some(), is_periodic) {
            (true, _) => 1,
            (_, true) => pipe.multi,
            _ => max_packets,
        };
        segment.program(pipe.max_packet, limit);
        segment.channel = Some(channel);
        if !segment.is_complete_split {
            segment.split_frame = frame;
            pipe.next_frame = schedule::add(frame, pipe.interval);
        }
        // A device takes no PING instead of a SETUP.
        let pings = core::mem::take(&mut pipe.pings) && !segment.is_in && segment.pid != Pid::Setup;
        let regs = self.regs;
        regs.hcint(channel).write(|w| w.0 = u32::MAX);
        regs.hcsplt(channel).write(|w| {
            if let Some(split) = config.split {
                w.set_enable(true);
                w.set_hub(split.hub.into());
                w.set_port(split.port.into());
                w.set_position(SPLIT_POSITION_ALL);
                w.set_complete(segment.is_complete_split);
            }
        });
        regs.hctsiz(channel).write(|w| {
            w.set_bytes(segment.programmed as u32);
            w.set_packets(segment.packets as u32);
            w.set_pid(segment.pid.bits(segment.packets_done, pipe.is_data1));
            w.set_ping(pings);
        });
        regs.hcdma(channel).write(|w| w.0 = segment.address + segment.moved as u32);
        regs.hcchar(channel).write(|w| {
            w.set_max_packet(pipe.max_packet as u32);
            w.set_endpoint(u32::from(config.endpoint & 0xf));
            w.set_is_in(segment.is_in);
            w.set_low_speed(config.speed == Speed::Low);
            w.set_kind(config.kind as u32);
            w.set_multi(pipe.multi as u32);
            w.set_address(config.address.into());
            w.set_odd_frame(is_periodic && frame & 1 != 0);
            w.set_enable(true);
        });
    }

    /// Returns the pipe whose segment is over.
    fn channel_halted(&self, state: &mut State, channel: usize) -> Option<usize> {
        let regs = self.regs;
        let status = regs.hcint(channel).read();
        regs.hcint(channel).write(|w| *w = status);
        if !status.halted() {
            return None;
        }
        let index = state.owners[channel].take()?;
        let pipe = state.pipes[index].as_mut()?;
        let is_high_out = state.speed == Speed::High && pipe.config.split.is_none() && !pipe.is_periodic();
        let segment = pipe.segment.as_mut().filter(|segment| segment.channel == Some(channel))?;
        segment.channel = None;
        let left = regs.hctsiz(channel).read();
        if pipe.config.split.is_none() && segment.pid == Pid::Next {
            pipe.is_data1 = left.pid() == segment::DATA1;
        }
        if is_high_out && !segment.is_in {
            pipe.pings = status.nyet() || status.transaction_error();
        }
        let now = self.frame();
        if pipe.config.split.is_some() {
            segment::split_halted(pipe, status, left, now);
        } else {
            segment::halted(pipe, status, left, now);
        }
        pipe.segment.as_ref()?.result.map(|_| index)
    }

    /// All transfers end with `Closed`, and the pipes stay so.
    fn end_all(&self, state: &mut State) {
        let mut active = 0u32;
        for channel in 0..state.channels {
            if state.owners[channel].take().is_some() {
                self.disable_channel(channel);
                active |= 1 << channel;
            }
        }
        // The DMA may still write. Without a device, channels may never halt.
        let timeout = if state.speed == Speed::High { HIGH_SPEED_HALT_TIMEOUT } else { FULL_SPEED_HALT_TIMEOUT };
        let start = Instant::now();
        while active != 0 && start.elapsed() < timeout {
            let channel = active.trailing_zeros() as usize;
            if !self.regs.hcchar(channel).read().enable() {
                active &= active - 1;
            }
        }
        for pipe in state.pipes.iter_mut().flatten() {
            pipe.is_usable = false;
            if let Some(segment) = &mut pipe.segment {
                segment.result.get_or_insert(Err(Error::Closed));
                segment.channel = None;
            }
        }
    }

    fn lose_device(&self, state: &mut State) {
        state.is_enabled = false;
        state.is_resetting = false;
        state.needs_recovery = true;
        state.has_disconnected |= state.is_reported;
        state.has_connected = false;
        self.end_all(state);
    }

    fn disable_channel(&self, channel: usize) {
        self.regs.hcchar(channel).modify(|w| {
            if w.enable() {
                w.set_disable(true);
            }
        });
    }

    fn port_interrupt(&self, state: &mut State) {
        let port = self.regs.hprt().read();
        self.write_port(|w| {
            w.set_connect_detected(port.connect_detected());
            w.set_enable_changed(port.enable_changed());
            w.set_over_current_changed(port.over_current_changed());
        });
        if state.needs_recovery {
            return;
        }
        if port.connect_detected() && port.connected() {
            state.has_connected = true;
        }
        if port.enable_changed() {
            if port.enabled() {
                state.speed = match port.speed() {
                    PORT_SPEED_HIGH => Speed::High,
                    PORT_SPEED_FULL => Speed::Full,
                    _ => Speed::Low,
                };
                if self.phy == Phy::FullSpeed {
                    let is_low = state.speed == Speed::Low;
                    let (clock, frame) = if is_low { (CLOCK_6MHZ, FRAME_6MHZ) } else { (CLOCK_48MHZ, FRAME_48MHZ) };
                    self.regs.hcfg().modify(|w| w.set_phy_clock(clock));
                    self.regs.hfir().modify(|w| w.set_interval(frame));
                }
                state.is_enabled = true;
            } else if state.is_enabled && !state.is_resetting {
                devkit::warn!("USB: the port was disabled");
                self.lose_device(state);
            }
        }
    }

    fn wake_all(&self) {
        self.port_changed.signal(());
        self.wakes.iter().for_each(|wake| wake.signal(()));
    }
}

fn bounce_buffer(len: usize) -> Result<IoBuffer> {
    IoBuffer::new_in(len, Caps::INTERNAL).map_err(|_| {
        devkit::error!("USB: no memory for a packet");
        Error::Unsupported
    })
}

fn check_aligned(start: *const u8) -> Result<()> {
    if start.addr().is_multiple_of(IoBuffer::ALIGN) { Ok(()) } else { Err(Error::InvalidArgument) }
}

struct Turn<'a>(&'a Semaphore);

impl Drop for Turn<'_> {
    fn drop(&mut self) {
        self.0.give();
    }
}

struct Running<'a> {
    controller: &'a Controller,
    pipe: usize,
}

impl Running<'_> {
    /// Whether the segment is over, which takes it from the pipe.
    fn is_over(&self, cancel: bool) -> bool {
        let controller = self.controller;
        controller.state.with(|state| {
            let Some(pipe) = &mut state.pipes[self.pipe] else { return true };
            let is_periodic = pipe.is_periodic();
            let is_split = pipe.config.split.is_some();
            let Some(segment) = &mut pipe.segment else { return true };
            if segment.result.is_some() || segment.channel.is_none() && !segment.is_complete_split {
                pipe.segment = None;
                return true;
            }
            if cancel {
                segment.is_cancelled = true;
                // Periodic channels halt by themselves within a frame, and a hub
                // stays busy with a split transaction that is not completed.
                if let Some(channel) = segment.channel.filter(|_| !is_periodic && !is_split) {
                    controller.disable_channel(channel);
                }
            }
            false
        })
    }
}

impl Drop for Running<'_> {
    /// Blocks until the DMA no longer uses the memory.
    fn drop(&mut self) {
        let start = Instant::now();
        let mut is_over = self.is_over(true);
        while !is_over && start.elapsed() < CANCEL_TIMEOUT {
            core::hint::spin_loop();
            is_over = self.is_over(false);
        }
        if !is_over {
            devkit::error!("USB: a transfer is not cancelled");
            self.controller.state.with(|state| {
                if let Some(pipe) = &mut state.pipes[self.pipe] {
                    pipe.segment = None;
                }
            });
        }
    }
}

/// # Safety
/// `controller` must point to the `Controller` of the interrupt.
pub unsafe fn handler(controller: *mut ()) {
    let this = unsafe { &*controller.cast::<Controller>() };
    let regs = this.regs;
    let mut over = 0u32;
    let mut port_changed = false;
    let mut enabled = false;
    this.state.with(|state| {
        let ints = Gint(regs.gintsts().read().0 & regs.gintmsk().read().0);
        if ints.start_of_frame() {
            regs.gintsts().write(|w| w.set_start_of_frame(true));
        }
        if ints.channels() {
            let mut halted = regs.haint().read().0;
            while halted != 0 {
                let channel = halted.trailing_zeros() as usize;
                halted &= halted - 1;
                if let Some(pipe) = this.channel_halted(state, channel) {
                    over |= 1 << pipe;
                }
            }
        }
        if ints.port() {
            this.port_interrupt(state);
            port_changed = true;
            enabled = state.is_enabled;
        }
        if ints.disconnected() {
            regs.gintsts().write(|w| w.set_disconnected(true));
            if !state.needs_recovery {
                this.lose_device(state);
            }
            port_changed = true;
        }
        if state.needs_recovery {
            over = u32::MAX;
        }
        this.schedule(state);
    });
    for (pipe, wake) in this.wakes.iter().enumerate() {
        if over & 1 << pipe != 0 {
            wake.signal(());
        }
    }
    if port_changed {
        this.port_changed.signal(());
    }
    if enabled {
        this.enabled.signal(());
    }
}
