/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The device against a host that sends what it likes.
 */

use std::sync::atomic::Ordering::Relaxed;
use std::time::Duration;
use std::vec;
use std::vec::Vec;

use devkit::executor::{block_on, timeout};
use devkit::{IoBuffer, IoSliceMut};

use super::super::tests::{Plugged, RamDisk, plugged, wait_until};
use super::*;
use crate::host::{Endpoint as HostEndpoint, Error, Interface};
use crate::tests::cable::Cable;

struct Raw {
    plugged: Plugged<RamDisk>,
    interface: Interface,
    input: HostEndpoint,
    output: HostEndpoint,
}

/// The data, the residue and the result.
type Answer = (Vec<u8>, u32, u8);

fn wait<T>(future: impl Future<Output = T>) -> T {
    block_on(timeout(Duration::from_secs(10), future)).expect("it takes too long")
}

impl Raw {
    fn new<const HIGH: bool>(cable: &Cable<HIGH>, disk: RamDisk) -> Self {
        let plugged = plugged(cable, disk);
        let interface = plugged.device.claim(0).unwrap();
        let [input, output] = [0x81, 0x01].map(|address| interface.endpoint(address).unwrap());
        Self { plugged, interface, input, output }
    }

    fn send(&self, bytes: &[u8]) -> crate::host::Result<()> {
        let mut buffer = IoBuffer::new(bytes.len()).unwrap();
        buffer.copy_from_slice(bytes);
        wait(self.output.write(&buffer))
    }

    fn receive(&self, len: usize) -> crate::host::Result<Vec<u8>> {
        let mut buffer = IoBuffer::new(len).unwrap();
        let len = wait(self.input.read(&mut buffer))?;
        Ok(buffer[..len].to_vec())
    }

    fn command(&self, lun: u8, is_in: bool, length: u32, block: &[u8]) {
        let mut bytes = b"USBCtags".to_vec();
        bytes.extend(length.to_le_bytes());
        bytes.extend([u8::from(is_in) << 7, lun, block.len() as u8]);
        bytes.extend(block);
        bytes.resize(31, 0);
        self.send(&bytes).unwrap();
    }

    fn status(&self) -> (u32, u8) {
        let status = self.receive(512).unwrap();
        assert_eq!((&status[..8], status.len()), (&b"USBStags"[..], 13));
        (u32::from_le_bytes(status[8..12].try_into().unwrap()), status[12])
    }

    /// A command with data for the host, which takes a halt for the end of it.
    fn ask(&self, length: u32, block: &[u8]) -> Answer {
        self.command(0, true, length, block);
        let mut data = Vec::new();
        while data.len() < length as usize {
            match self.receive(512) {
                Ok(packet) => data.extend(packet),
                Err(error) => {
                    assert_eq!(error, Error::Stall);
                    wait(self.input.clear_halt()).unwrap();
                    break;
                }
            }
        }
        let (residue, result) = self.status();
        (data, residue, result)
    }

    fn tell(&self, block: &[u8]) -> u8 {
        self.command(0, false, 0, block);
        self.status().1
    }

    fn sense(&self) -> [u8; 3] {
        let (data, residue, result) = self.ask(18, &[0x03, 0, 0, 0, 18, 0]);
        assert_eq!((data.len(), data[0], residue, result), (18, 0x70, 0, 0));
        [data[2], data[12], data[13]]
    }

    /// Past the news of the medium.
    fn settle(&self) {
        assert_eq!((self.tell(&[0; 6]), self.sense()), (1, [6, 0x28, 0]));
        assert_eq!((self.tell(&[0; 6]), self.sense()), (0, [0; 3]));
    }

    fn reset(&self) {
        let setup =
            Setup { request_type: 0x21, request: 0xff, value: 0, index: self.interface.number().into(), length: 0 };
        wait(self.plugged.device.control_none(&setup)).unwrap();
        wait(self.input.clear_halt()).unwrap();
        wait(self.output.clear_halt()).unwrap();
    }
}

#[test]
fn a_drive_tells_what_it_is() {
    let cable = Cable::<true>::new();
    let raw = Raw::new(&cable, RamDisk::new(100));
    let (data, residue, result) = raw.ask(255, &[0x12, 0, 0, 0, 255, 0]);
    assert_eq!((&data[..], residue, result), (&b"\0\x80\x04\x02\x1f\0\0\0        Disk            1.0 "[..], 219, 0));
    assert_eq!(raw.ask(5, &[0x12, 0, 0, 0, 5, 0]), (vec![0, 0x80, 4, 2, 0x1f], 0, 0));
    // The vital product data is not there.
    assert_eq!(raw.ask(255, &[0x12, 1, 0, 0, 255, 0]), (vec![], 255, 1));
    assert_eq!(raw.sense(), [5, 0x24, 0]);
    raw.settle();

    assert_eq!(raw.ask(8, &[0x25, 0, 0, 0, 0, 0, 0, 0, 0, 0]), (vec![0, 0, 0, 99, 0, 0, 2, 0], 0, 0));
    let (data, ..) = raw.ask(32, &[0x9e, 0x10, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 32, 0, 0]);
    assert_eq!(data[..12], [0, 0, 0, 0, 0, 0, 0, 99, 0, 0, 2, 0]);
    let (data, ..) = raw.ask(252, &[0x23, 0, 0, 0, 0, 0, 0, 0, 252, 0]);
    assert_eq!(data, [0, 0, 0, 8, 0, 0, 0, 100, 2, 0, 2, 0]);
    let (data, residue, result) = raw.ask(192, &[0x1a, 0, 0x3f, 0, 192, 0]);
    assert_eq!((&data[..7], data.len(), residue, result), (&[23, 0, 0, 0, 8, 18, 4][..], 24, 168, 0));
    let (data, residue, result) = raw.ask(192, &[0x5a, 0, 0x08, 0, 0, 0, 0, 0, 192, 0]);
    assert_eq!((&data[..11], data.len(), residue, result), (&[0, 26, 0, 0, 0, 0, 0, 0, 8, 18, 4][..], 28, 164, 0));
    assert_eq!((raw.tell(&[0xff]), raw.sense()), (1, [5, 0x20, 0]));

    let mut last = [9];
    let setup = Setup { request_type: 0xa1, request: 0xfe, value: 0, index: 0, length: 1 };
    let mut buffer = IoBuffer::new(1).unwrap();
    assert_eq!(wait(raw.plugged.device.control_in(&setup, IoSliceMut::from(&mut buffer))), Ok(1));
    last.copy_from_slice(&buffer);
    assert_eq!(last, [0]);
    raw.command(1, true, 36, &[0x12, 0, 0, 0, 36, 0]);
    assert_eq!((raw.receive(512).unwrap()[0], raw.status()), (0x7f, (0, 0)));
    raw.command(1, false, 0, &[0; 6]);
    assert_eq!(raw.status(), (0, 1));
}

fn data_of_another_length_is_told_of_at<const HIGH: bool>() {
    let cable = Cable::<HIGH>::new();
    let disk = RamDisk::new(100);
    let raw = Raw::new(&cable, disk.clone());
    raw.settle();
    let read = |count| [0x28, 0, 0, 0, 0, 1, 0, 0, count, 0];
    let write = |lba, count| [0x2a, 0, 0, 0, 0, lba, 0, 0, count, 0];
    // More than it has, and less.
    let (data, residue, result) = raw.ask(2048, &read(2));
    assert_eq!((data.len(), residue, result), (1024, 1024, 0));
    assert_eq!(raw.ask(512, &read(2)), (vec![], 512, 2));
    assert_eq!((raw.tell(&read(2)), raw.tell(&read(0))), (2, 0));
    // Past the end.
    assert_eq!((raw.ask(512, &[0x28, 0, 0, 0, 0, 100, 0, 0, 1, 0]), raw.sense()), ((vec![], 512, 1), [5, 0x21, 0]));

    // What the host sends is taken in any case.
    for (block, length, expected, sense) in [
        (write(1, 1), 512, (0, 0), [0; 3]),
        (write(2, 1), 1600, (1088, 0), [0; 3]),
        (write(3, 2), 512, (512, 2), [0; 3]),
        (read(1), 512, (512, 2), [0; 3]),
        (write(100, 9), 4608, (4608, 1), [5, 0x21, 0]),
        ([0xff, 0, 0, 0, 0, 0, 0, 0, 0, 0], 9999, (9999, 1), [5, 0x20, 0]),
    ] {
        raw.command(0, false, length, &block);
        raw.send(&vec![7; length as usize]).unwrap();
        assert_eq!((raw.status(), raw.sense()), (expected, sense), "{block:x?}");
    }
    let bytes = disk.0.bytes.lock().unwrap();
    assert!(bytes[512..1536].iter().all(|byte| *byte == 7) && bytes[1536..1540] == [3, 4, 5, 6]);
}

#[test]
fn data_of_another_length_is_told_of() {
    data_of_another_length_is_told_of_at::<true>();
    data_of_another_length_is_told_of_at::<false>();
}

#[test]
fn only_a_reset_helps_after_what_is_no_command() {
    let cable = Cable::<true>::new();
    let raw = Raw::new(&cable, RamDisk::new(100));
    raw.settle();
    for bytes in [&b"USBC"[..], &[0; 31], &[0; 40]] {
        raw.send(bytes).unwrap();
        for _ in 0..2 {
            wait_until("the endpoint is not halted", || raw.receive(512) == Err(Error::Stall));
            assert_eq!(raw.send(&[0; 31]), Err(Error::Stall));
            wait(raw.input.clear_halt()).unwrap();
            wait(raw.output.clear_halt()).unwrap();
        }
        raw.reset();
        assert_eq!(raw.tell(&[0; 6]), 0);
    }
}

#[test]
fn a_reset_ends_a_command_wherever_it_is() {
    let cable = Cable::<true>::new();
    let raw = Raw::new(&cable, RamDisk::new(100));
    raw.settle();
    // While it waits for data, for the host to take some, and for a halt.
    raw.command(0, false, 8192, &[0x2a, 0, 0, 0, 0, 0, 0, 0, 16, 0]);
    raw.send(&[1; 1024]).unwrap();
    raw.reset();
    assert_eq!(raw.tell(&[0; 6]), 0);
    raw.command(0, true, 8192, &[0x28, 0, 0, 0, 0, 0, 0, 0, 16, 0]);
    assert_eq!(raw.receive(512).unwrap().len(), 512);
    raw.reset();
    assert_eq!(raw.tell(&[0; 6]), 0);
    raw.command(0, true, 512, &[0xff]);
    raw.reset();
    assert_eq!(raw.tell(&[0; 6]), 0);
    let (data, residue, result) = raw.ask(8192, &[0x28, 0, 0, 0, 0, 0, 0, 0, 16, 0]);
    assert_eq!((data.len(), residue, result), (8192, 0, 0));
}

#[test]
fn the_host_ejects_the_medium() {
    let cable = Cable::<true>::new();
    let disk = RamDisk::new(100);
    let raw = Raw::new(&cable, disk.clone());
    raw.settle();
    assert!(raw.plugged.msc.is_in_use());
    // It says that it may be taken out, and flushes.
    assert_eq!((raw.tell(&[0x1e, 0, 0, 0, 0, 0]), raw.tell(&[0x35, 0, 0, 0, 0, 0, 0, 0, 0, 0])), (0, 0));
    assert_eq!((disk.0.flushes.load(Relaxed), disk.0.releases.load(Relaxed)), (1, 0));
    assert_eq!(raw.tell(&[0x1b, 0, 0, 0, 2, 0]), 0);
    assert_eq!((disk.0.releases.load(Relaxed), raw.plugged.msc.is_in_use()), (1, false));
    assert_eq!((raw.tell(&[0; 6]), raw.sense()), (1, [2, 0x3a, 0]));
    assert_eq!((raw.ask(8, &[0x25, 0, 0, 0, 0, 0, 0, 0, 0, 0]), raw.sense()), ((vec![], 8, 1), [2, 0x3a, 0]));
    raw.plugged.msc.insert();
    raw.settle();
}
