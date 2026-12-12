/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The expected words of the assembler come from pioasm 2.3.1, for the same
 * programs in its syntax.
 */

use super::program::Shift;
use super::state::{BlockState, GroupNames};
use super::*;

/// The words as loaded at 0, with flags as `map` and the window at 0.
fn loaded<V>(program: &Program<V>, map: &[u8; FLAGS]) -> Vec<u16> {
    (0..program.len()).map(|i| relocate(&program.body, i, 0, map, 0)).collect()
}

const JUMPS_WAITS_SHIFTS: Program = pio! {
    .side_set opt;
    .side_set[..2]: low;
    .in[..3];
    .out[..2]: low;
    .wrap_target;
start:
    jmp start;
    jmp !x start side 1;
    jmp x-- start [3];
    jmp !y start side 2 [1];
    jmp y-- start;
    jmp x!=y start;
    jmp pin start;
    jmp !osre start;
    wait 1 gpio 5;
    wait 0 pin 1;
    wait 1 irq 3;
    wait 0 irq 2 rel;
    in pins, 3;
    in x, 32;
    in y, 1;
    in null, 8;
    in isr, 4;
    in osr, 5;
    out pins, 2;
    out x, 1;
    out y, 32;
    out null, 3;
    out pindirs, 1;
    out pc, 5;
    out isr, 6;
    out exec, 16;
    push;
    push iffull;
    push noblock;
    push iffull noblock;
    pull;
    pull ifempty;
    .wrap;
};

const MOVS_IRQS_SETS: Program = pio! {
    .side_set: low;
    .out: low;
    .in;
    .set[..2]: low;
    mov pins, x side 0;
    mov x, y side 1;
    mov y, null side 0;
    mov exec, isr side 0;
    mov pc, osr side 0;
    mov isr, !x side 0;
    mov osr, ::y side 0;
    mov x, status side 0;
    mov y, ~pins side 1 [3];
    irq 1 side 0;
    irq set 2 side 0;
    irq nowait 3 side 0;
    irq wait 4 side 0;
    irq clear 5 side 0;
    irq 2 rel side 0;
    irq wait 1 rel side 0;
    set pins, 3 side 0;
    set x, 31 side 0;
    set y, 0 side 1;
    set pindirs, 1 side 0;
    nop side 1 [7];
    pull noblock side 0;
    pull ifempty noblock side 1;
};

const VERSION_1: Program<V1> = pio! {
    .side_set opt;
    .side_set: low;
    .fifo putget;
    .out: low;
    .jmp[..4];
    mov rxfifo[y], isr;
    mov rxfifo[2], isr side 1;
    mov osr, rxfifo[y];
    mov osr, rxfifo[3] [2];
    mov pindirs, x;
    wait 1 jmppin;
    wait 0 jmppin + 3;
    wait 1 irq prev 2;
    wait 1 irq next 5;
    irq prev 1;
    irq next wait 6;
    irq prev clear 7;
    irq next set 0;
    mov x, status;
};

#[test]
fn encodes_as_pioasm() {
    let none = [0; FLAGS];
    assert_eq!(
        loaded(&JUMPS_WAITS_SHIFTS, &none),
        [
            0x0000, 0x1420, 0x0340, 0x1960, 0x0080, 0x00a0, 0x00c0, 0x00e0, 0x2085, 0x2021, 0x20c3, 0x2052, 0x4003,
            0x4020, 0x4041, 0x4068, 0x40c4, 0x40e5, 0x6002, 0x6021, 0x6040, 0x6063, 0x6081, 0x60a5, 0x60c6, 0x60f0,
            0x8020, 0x8060, 0x8000, 0x8040, 0x80a0, 0x80e0,
        ]
    );
    assert_eq!(
        loaded(&MOVS_IRQS_SETS, &none),
        [
            0xa001, 0xb022, 0xa043, 0xa086, 0xa0a7, 0xa0c9, 0xa0f2, 0xa025, 0xb348, 0xc001, 0xc002, 0xc003, 0xc024,
            0xc045, 0xc012, 0xc031, 0xe003, 0xe03f, 0xf040, 0xe081, 0xb742, 0x8080, 0x90c0,
        ]
    );
    assert_eq!(
        loaded(&VERSION_1, &none),
        [0x8010, 0x981a, 0x8090, 0x829b, 0xa061, 0x20e0, 0x2063, 0x20ca, 0x20dd, 0xc009, 0xc03e, 0xc04f, 0xc018, 0xa025]
    );
}

#[test]
fn takes_what_it_declares() {
    let body = &JUMPS_WAITS_SHIFTS.body;
    assert_eq!((body.wrap_target, body.wrap), (0, 31));
    assert_eq!((body.side_bits, body.side_opt), (2, true));
    assert_eq!(body.group(GroupId::In).count, 3);
    assert_eq!(body.group(GroupId::Out).managed, 0b11);
    assert_eq!(body.group(GroupId::Jmp).count, 1);
    assert_eq!(body.gpios[8], 5);
    assert_eq!(body.fixed_irqs, 0b1000 | 0b1111);
    assert_eq!(VERSION_1.body.fifo, Fifo::PutGet);
}

const fn unrolled<const BITS: u32, const INVERT: bool>() -> Program {
    pio! {
        .side_set: low;
        .out: low;
        for i in 0..BITS {
        bit[i]:
            out pins, 1                     side 0;
            jmp x-- bit[i]                  side 1;
            jmp bit[{(i + 1) % BITS}]       side 0;
        }
        for _ in 0..2 {
        again:
            jmp again                       side 0;
        }
        if INVERT {
            mov x, !x                       side 0;
        } else if BITS == 2 {
            nop                             side 1;
        } else {
            mov x, x                        side 0;
        }
    }
}

#[test]
fn unrolls_loops_and_keeps_their_labels_apart() {
    assert_eq!(
        unrolled::<3, true>().words(),
        [0x6001, 0x1040, 0x0003, 0x6001, 0x1043, 0x0006, 0x6001, 0x1046, 0x0000, 0x0009, 0x000a, 0xa029]
    );
    assert_eq!(unrolled::<2, false>().words()[6..], [0x0006, 0x0007, 0xb042]);
    assert_eq!(unrolled::<1, false>().words()[3..], [0x0003, 0x0004, 0xa021]);
}

const NAMED: Program = pio! {
    .irq ack;
    .irq public done;
    irq wait ack rel;
    irq done;
    wait 1 irq ack rel;
public entry:
    irq clear done;
    irq 7;
};

const DONE: Irq = NAMED.irq("done");
const ENTRY: Label = NAMED.label("entry");

const NAMED_FREE: Program = pio! {
    .irq ack;
    .irq public done;
    irq wait ack rel;
    irq done;
};

fn map_of(body: &program::Body, public_flags: u8) -> Option<[u8; FLAGS]> {
    let mut state = BlockState::NEW;
    let entry = state.load(body, &mut GroupNames::new(), public_flags)?;
    Some(state.loaded[entry].map)
}

#[test]
fn names_flags_and_labels() {
    assert_eq!(DONE.index, 1);
    assert_eq!(ENTRY.offset, 3);
    let map = map_of(&NAMED_FREE.body, 0x0f).unwrap();
    assert_eq!(map[..2], [4, 0]);
    assert_eq!(loaded(&NAMED_FREE, &map), [0xc034, 0xc000]);
    // `irq 7` keeps `ack` out of the upper half, so `done` has no flag that
    // interrupts with four of them.
    assert_eq!(map_of(&NAMED.body, 0x0f), None);
    let map = map_of(&NAMED.body, 0xff).unwrap();
    assert_eq!(map[..2], [0, 4]);
    assert_eq!(loaded(&NAMED, &map), [0xc030, 0xc004, 0x20d0, 0xc044, 0xc007]);
}

const SYNC_A: Program = pio! {
    .irq sync;
    irq wait sync;
};

const SYNC_B: Program = pio! {
    .irq other;
    .irq sync;
    wait 1 irq sync;
    irq other;
};

const SEVEN: Program = pio! {
    irq 7;
};

#[test]
fn shares_names_in_a_group_and_avoids_numbers() {
    let mut state = BlockState::NEW;
    let mut group = GroupNames::new();
    let a = state.load(&SYNC_A.body, &mut group, 0xff).unwrap();
    let b = state.load(&SYNC_B.body, &mut group, 0xff).unwrap();
    assert_eq!(state.loaded[a].map[0], 7);
    assert_eq!(state.loaded[b].map[..2], [6, 7]);
    let mut state = BlockState::NEW;
    let seven = state.load(&SEVEN.body, &mut GroupNames::new(), 0xff).unwrap();
    let a = state.load(&SYNC_A.body, &mut GroupNames::new(), 0xff).unwrap();
    assert_eq!(state.loaded[a].map[0], 6);
    state.unload(seven);
    state.unload(a);
    let a = state.load(&SYNC_A.body, &mut GroupNames::new(), 0xff).unwrap();
    assert_eq!(state.loaded[a].map[0], 7);
}

const TWO: Program = pio! {
    nop;
    nop;
};

const OTHER_TWO: Program = pio! {
    nop;
    mov x, y;
};

const AT_ZERO: Program = pio! {
    .origin 0;
    nop;
};

const ALSO_AT_ZERO: Program = pio! {
    .origin 0;
    mov x, y;
};

fn load(state: &mut BlockState, body: &program::Body) -> Option<usize> {
    state.load(body, &mut GroupNames::new(), 0xff)
}

#[test]
fn places_programs() {
    let mut state = BlockState::NEW;
    let a = load(&mut state, &TWO.body).unwrap();
    assert_eq!(state.loaded[a].offset, 30);
    let shared = load(&mut state, &TWO.body).unwrap();
    assert_eq!((shared, state.loaded[a].users), (a, 2));
    let z = load(&mut state, &AT_ZERO.body).unwrap();
    assert_eq!(state.loaded[z].offset, 0);
    assert_eq!(load(&mut state, &ALSO_AT_ZERO.body), None);
    // Gaps of 7 and 14: the smaller one, at its end.
    state.memory |= 0x0000_ff00;
    let b = load(&mut state, &OTHER_TWO.body).unwrap();
    assert_eq!(state.loaded[b].offset, 6);
    state.unload(a);
    assert_eq!(state.memory & 0xc000_0000, 0xc000_0000);
    state.unload(a);
    assert_eq!(state.memory & 0xc000_0000, 0);
}

#[test]
fn shares_lines_of_the_same_settings() {
    let mut state = BlockState::NEW;
    assert_eq!(state.take_line(0, 1), Some(0));
    assert_eq!(state.take_line(0, 1), Some(0));
    assert_eq!(state.take_line(1, 1), Some(1));
    assert_eq!(state.take_line(0, 2), None);
    assert!(!state.free_line(0));
    assert!(state.free_line(0));
    assert_eq!(state.take_line(0, 2), Some(0));
}

#[test]
fn divides_the_clock() {
    assert_eq!(divider(Clock::Hz(1_000_000), 125_000_000), Ok((125, 0)));
    assert_eq!(divider(Clock::Hz(48_000_000), 125_000_000), Ok((2, 155)));
    assert_eq!(divider(Clock::Divider(65536, 0), 125_000_000), Ok((65536, 0)));
    assert_eq!(divider(Clock::Divider(65536, 1), 125_000_000), Err(Error::InvalidArgument));
    assert_eq!(divider(Clock::Divider(0, 0), 125_000_000), Err(Error::InvalidArgument));
    assert_eq!(divider(Clock::Hz(0), 125_000_000), Err(Error::InvalidArgument));
    assert_eq!(divider(Clock::Hz(1), 125_000_000), Err(Error::InvalidArgument));
}

#[test]
fn assembles_single_instructions() {
    const SET: Instr = pio_instr!(set pindirs, 1);
    const JUMP: Instr = pio_instr!(jmp !x 5 side 1 [2]);
    const WAIT: Instr = pio_instr!(wait 1 gpio 20);
    assert_eq!(SET.word(), 0xe081);
    assert_eq!((JUMP.word(), JUMP.side, JUMP.delay), (0x0025, 1, 2));
    assert_eq!((WAIT.word(), WAIT.gpio), (0x2080, 20));
}

const fn spi<const CPHA: bool>() -> Program {
    pio! {
        .side_set: low;
        .out: low;
        .in;
        .osr left auto 8;
        .isr left auto 8;
        .wrap_target;
        if CPHA {
            out x, 1            side 0;
            mov pins, x         side 1 [1];
            in pins, 1          side 0;
        } else {
            out pins, 1         side 0 [1];
            in pins, 1          side 1;
        }
        .wrap;
    }
}

#[test]
fn assembles_the_example_of_the_readme() {
    assert_eq!(spi::<false>().words(), [0x6101, 0x5001]);
    assert_eq!(spi::<true>().words(), [0x6021, 0xb101, 0x4001]);
    let body = &spi::<true>().body;
    assert_eq!((body.osr, body.wrap), (Shift { right: false, auto: true, threshold: 8 }, 2));
}

#[test]
fn relocates_jumps_and_gpios() {
    let body = &unrolled::<3, true>().body;
    assert_eq!(relocate(body, 1, 20, &[0; FLAGS], 0), 0x1054);
    assert_eq!(relocate(body, 8, 20, &[0; FLAGS], 0), 0x0014);
    assert_eq!(relocate(&JUMPS_WAITS_SHIFTS.body, 8, 0, &[0; FLAGS], 0), 0x2085);
    let far: Program = pio! { wait 1 gpio 40; };
    assert_eq!(relocate(&far.body, 0, 0, &[0; FLAGS], 16), 0x2098);
}
