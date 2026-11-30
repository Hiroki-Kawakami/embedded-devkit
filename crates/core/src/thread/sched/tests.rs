/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::alloc::{alloc, dealloc};

use super::*;
use crate::heap::tests::Random;

/// Cores that do what is requested of them only when told to.
struct Sim<const CORES: usize, const GROUPS: usize> {
    sched: Sched<CORES, GROUPS>,
    now: u64,
    /// The requests each core has not yet followed.
    switch: u32,
    alarm: u32,
    alarms: [u64; CORES],
    live: Vec<ThreadId>,
}

impl<const CORES: usize, const GROUPS: usize> Sim<CORES, GROUPS> {
    fn new() -> Self {
        let mut sim = Self {
            sched: Sched::new(),
            now: 1000,
            switch: 0,
            alarm: 0,
            alarms: [NEVER; CORES],
            live: Vec::new(),
        };
        for core in 0..CORES {
            sim.sched.start(core, None, sim.now);
        }
        sim
    }

    fn spawn(&mut self, priority: u8, affinity: u8, here: usize) -> ThreadId {
        while self.sched.is_full() {
            let capacity = Sched::<CORES, GROUPS>::larger(self.sched.capacity()).unwrap();
            unsafe {
                let block = alloc(Sched::<CORES, GROUPS>::tables_layout(capacity));
                let (old, capacity) = self.sched.grow(block, capacity);
                if !old.is_null() {
                    dealloc(old, Sched::<CORES, GROUPS>::tables_layout(capacity));
                }
            }
        }
        let node = Box::into_raw(Box::new(Node::new(priority, affinity)));
        let id = unsafe { self.sched.register(node) }.unwrap();
        self.live.push(id);
        self.sched.add(id, here, self.now);
        self.collect();
        id
    }

    fn collect(&mut self) {
        let requests = core::mem::take(&mut self.sched.requests);
        self.switch |= requests.switch;
        self.alarm |= requests.alarm;
    }

    fn switch(&mut self, core: usize) {
        self.switch &= !(1 << core);
        self.alarm &= !(1 << core);
        let Switch { ended, .. } = self.sched.switch(core, self.now);
        if !ended.is_null() {
            self.live.retain(|id| id.slot() != unsafe { (*ended).slot });
            drop(unsafe { Box::from_raw(ended) });
        }
        self.alarms[core] = self.sched.next_event(core);
        self.collect();
    }

    /// What the interrupt that another core sent does, or the alarm's.
    fn interrupt(&mut self, core: usize) {
        if self.alarm & 1 << core != 0 {
            self.alarm &= !(1 << core);
            self.alarms[core] = self.sched.next_event(core);
        }
        if self.alarms[core] <= self.now {
            while self.sched.expire(core, self.now) {
                self.collect();
            }
            self.collect();
            self.alarms[core] = self.sched.next_event(core);
        }
    }

    /// Until every core has followed all requests.
    fn settle(&mut self) {
        loop {
            for core in 0..CORES {
                self.interrupt(core);
                if self.switch & 1 << core != 0 {
                    self.switch(core);
                }
            }
            if self.switch == 0 && self.alarm == 0 && self.alarms.iter().all(|&alarm| alarm > self.now) {
                return;
            }
        }
    }

    fn running(&self, core: usize) -> Option<ThreadId> {
        let slot = self.sched.cores[core].running;
        self.live.iter().copied().find(|id| id.slot() == slot)
    }

    /// Lets the running thread of `core` go on until it waits.
    fn wait(&mut self, core: usize, wanted: u8, deadline: u64) {
        while self.sched.wait(core, wanted, deadline, self.now).is_none() {
            self.collect();
            self.switch(core);
            if self.sched.running(core).is_none_or(|node| node.wish == Wish::None) {
                return;
            }
        }
    }

    fn check_structure(&self) {
        let sched = &self.sched;
        let mut seen = std::collections::HashSet::new();
        for group in 0..GROUPS {
            for priority in 0..PRIORITIES as usize {
                let tail = sched.tails[group][priority];
                assert_eq!(tail != NO_SLOT, sched.ready[group] >> priority & 1 != 0);
                if tail == NO_SLOT {
                    continue;
                }
                let mut slot = tail;
                loop {
                    let next = sched.node(slot).next;
                    let node = sched.node(next);
                    assert_eq!(node.prev, slot);
                    assert_eq!((node.state, node.priority as usize), (State::Ready, priority));
                    assert_eq!(Sched::<CORES, GROUPS>::group(node), group);
                    assert!(seen.insert(next));
                    slot = next;
                    if slot == tail {
                        break;
                    }
                }
            }
        }
        for core in 0..CORES {
            if let Some(node) = sched.running(core) {
                assert!(node.state == State::Running && node.core as usize == core && node.may_run_on(core));
                assert!(seen.insert(node.slot), "runs twice, or is queued");
            }
            for index in 0..sched.cores[core].deadlines as usize {
                let (slot, deadline) = sched.deadline_at(core, index);
                let node = sched.node(slot);
                assert_eq!(node.state, State::Waiting);
                assert_eq!((node.deadline_core as usize, node.deadline_index as usize), (core, index));
                assert!(index == 0 || sched.deadline_at(core, (index - 1) / 2).1 <= deadline);
            }
        }
        for &id in &self.live {
            let node = sched.find(id).unwrap();
            assert_eq!(node.state != State::Waiting, seen.contains(&id.slot()));
            let has_deadline = node.state == State::Waiting && node.deadline != NEVER;
            assert_eq!(node.deadline_index != NO_SLOT, has_deadline);
        }
    }

    fn check_settled(&self) {
        let sched = &self.sched;
        for core in 0..CORES {
            let level = sched.running(core).map_or(0, |node| node.level());
            assert_eq!((sched.cores[core].level, sched.cores[core].pending), (level, false));
            let ready = sched.ready_level(core);
            assert!(ready <= level, "a ready thread outranks what core {core} runs");
            assert!(level == 0 || ready < level || sched.cores[core].slice_end != NEVER, "no slice");
            assert_eq!(self.alarms[core].min(sched.next_event(core)), self.alarms[core]);
        }
        for &id in &self.live {
            let node = sched.find(id).unwrap();
            if node.state == State::Waiting {
                assert!(node.notified & node.wanted == 0 && node.deadline > self.now);
            }
        }
    }
}

fn random_operations<const CORES: usize, const GROUPS: usize>(seed: u64, threads: usize, steps: usize) {
    let mut random = Random(seed);
    let mut sim = Sim::<CORES, GROUPS>::new();
    let mut ended = Vec::new();
    for step in 0..steps {
        let here = random.below(CORES);
        let now = sim.now;
        match random.below(20) {
            0..=2 if sim.live.len() < threads => {
                let affinity = if random.below(2) == 0 { ANY_CORE } else { random.below(CORES) as u8 };
                // Few priorities, so that many are equal.
                sim.spawn(random.below(5) as u8 * 7, affinity, here);
            }
            3..=7 if !sim.live.is_empty() => {
                let id = sim.live[random.below(sim.live.len())];
                sim.sched.notify(id, 1 << random.below(3), here, now);
            }
            8 | 9 if !sim.live.is_empty() => {
                let id = sim.live[random.below(sim.live.len())];
                sim.sched.set_priority(id, random.below(5) as u8 * 7, here, now);
            }
            10 if !ended.is_empty() => {
                let id = ended[random.below(ended.len())];
                assert!(sim.sched.find(id).is_none());
                sim.sched.notify(id, 7, here, now);
                sim.sched.set_priority(id, 3, here, now);
            }
            11..=13 if sim.running(here).is_some() => {
                let deadline = [NEVER, now, now + random.below(30_000) as u64][random.below(3)];
                sim.sched.wait(here, random.below(8) as u8, deadline, now);
            }
            14 if sim.running(here).is_some() => sim.sched.yield_now(here),
            15 if random.below(3) == 0 => {
                if let Some(id) = sim.running(here) {
                    sim.sched.exit(here);
                    sim.collect();
                    sim.switch(here);
                    ended.push(id);
                }
            }
            16 => sim.now += random.below(12_000) as u64,
            17 => sim.interrupt(here),
            18 if sim.switch & 1 << here != 0 => sim.switch(here),
            // A switch may take place without a request, too.
            19 if random.below(4) == 0 => sim.switch(here),
            _ => {}
        }
        sim.collect();
        sim.check_structure();
        if random.below(8) == 0 || step == steps - 1 {
            sim.settle();
            sim.check_structure();
            sim.check_settled();
        }
    }
    assert!(!ended.is_empty());
}

#[test]
fn random_operations_on_one_core() {
    (1..6).for_each(|seed| random_operations::<1, 1>(seed, 12, 20_000));
}

#[test]
fn random_operations_on_two_cores() {
    (1..10).for_each(|seed| random_operations::<2, 3>(seed, 12, 20_000));
    random_operations::<2, 3>(11, 4, 20_000);
}

#[test]
fn random_operations_on_three_cores() {
    (1..4).for_each(|seed| random_operations::<3, 4>(seed, 20, 20_000));
}

#[test]
fn the_tables_grow_to_255_threads() {
    let mut sim = Sim::<2, 3>::new();
    for n in 0..255usize {
        assert_eq!(sim.spawn(5, ANY_CORE, 0).slot() as usize, n);
        sim.settle();
        // Keeps many deadlines while the tables move.
        let deadline = sim.now + 1 + (n as u64 * 7919) % 1000;
        if let Some(core) = (0..2).find(|&core| sim.running(core).is_some()) {
            sim.wait(core, 0, deadline);
        }
        sim.check_structure();
    }
    assert!(sim.sched.is_full());
    assert_eq!(Sched::<2, 3>::larger(sim.sched.capacity()), None);
    assert_eq!(unsafe { sim.sched.register(Box::into_raw(Box::new(Node::new(0, ANY_CORE)))) }, None);
    sim.now += 2000;
    sim.settle();
    sim.check_structure();
    sim.check_settled();
    assert_eq!(sim.sched.cores.iter().map(|core| core.deadlines).sum::<u8>(), 0);
}

#[test]
fn equal_priorities_take_turns() {
    let mut sim = Sim::<1, 1>::new();
    let ids = [0; 3].map(|_| sim.spawn(5, ANY_CORE, 0));
    sim.settle();
    let start = sim.now;
    for turn in 0..7 {
        assert_eq!(sim.running(0), Some(ids[turn % 3]));
        assert_eq!(sim.alarms[0], start + (turn as u64 + 1) * SLICE as u64);
        sim.now = sim.alarms[0] - 1;
        sim.settle();
        assert_eq!(sim.running(0), Some(ids[turn % 3]));
        sim.now += 1;
        sim.settle();
    }
}

#[test]
fn the_slice_runs_only_with_another_of_the_priority() {
    let mut sim = Sim::<1, 1>::new();
    let a = sim.spawn(5, ANY_CORE, 0);
    sim.settle();
    sim.now += 100_000;
    let b = sim.spawn(4, ANY_CORE, 0);
    sim.settle();
    assert_eq!((sim.running(0), sim.alarms[0]), (Some(a), NEVER));
    sim.sched.set_priority(b, 5, 0, sim.now);
    sim.collect();
    sim.settle();
    assert_eq!((sim.running(0), sim.alarms[0]), (Some(a), sim.now + SLICE as u64));
    sim.now += 4000;
    sim.sched.set_priority(b, 4, 0, sim.now);
    sim.collect();
    sim.switch(0);
    assert_eq!((sim.running(0), sim.alarms[0]), (Some(a), NEVER));
    sim.sched.set_priority(b, 5, 0, sim.now);
    sim.collect();
    sim.settle();
    assert_eq!(sim.alarms[0], sim.now + SLICE as u64 - 4000);
}

#[test]
fn a_preempted_thread_keeps_its_turn_and_slice() {
    let mut sim = Sim::<1, 1>::new();
    let a = sim.spawn(5, ANY_CORE, 0);
    let b = sim.spawn(5, ANY_CORE, 0);
    sim.settle();
    let end = sim.alarms[0];
    sim.now += 3000;
    let high = sim.spawn(6, ANY_CORE, 0);
    sim.settle();
    assert_eq!((sim.running(0), sim.alarms[0]), (Some(high), NEVER));
    sim.now += 50_000;
    sim.wait(0, 1, NEVER);
    assert_eq!((sim.running(0), sim.alarms[0]), (Some(a), end + 50_000));
    sim.sched.yield_now(0);
    sim.collect();
    sim.settle();
    assert_eq!((sim.running(0), sim.alarms[0]), (Some(b), sim.now + SLICE as u64));
}

#[test]
fn pinned_and_free_threads_take_turns_in_order() {
    let mut sim = Sim::<2, 3>::new();
    let busy = sim.spawn(9, 1, 0);
    let ids = [0, ANY_CORE, 0, ANY_CORE].map(|affinity| sim.spawn(5, affinity, 0));
    sim.settle();
    assert_eq!(sim.running(1), Some(busy));
    for turn in 0..9 {
        assert_eq!(sim.running(0), Some(ids[turn % 4]));
        sim.now = sim.alarms[0];
        sim.settle();
    }
}

#[test]
fn a_notification_before_the_switch_keeps_the_thread_running() {
    let mut sim = Sim::<1, 1>::new();
    let id = sim.spawn(5, ANY_CORE, 0);
    sim.settle();
    assert_eq!(sim.sched.wait(0, 2, NEVER, sim.now), None);
    sim.collect();
    sim.sched.notify(id, 1, 0, sim.now);
    sim.sched.notify(id, 2, 0, sim.now);
    sim.collect();
    sim.switch(0);
    assert_eq!(sim.running(0), Some(id));
    assert_eq!(sim.sched.wait(0, 2, NEVER, sim.now), Some(2));
    assert_eq!(sim.sched.wait(0, 1, NEVER, sim.now), Some(1));
    assert_eq!(sim.sched.wait(0, 3, sim.now, sim.now), Some(0));
    sim.settle();
    assert_eq!(sim.running(0), Some(id));
}

#[test]
fn a_deadline_wakes_the_thread() {
    let mut sim = Sim::<2, 3>::new();
    let id = sim.spawn(5, 1, 0);
    sim.settle();
    sim.wait(1, 1, sim.now + 500);
    assert_eq!((sim.running(1), sim.alarms), (None, [NEVER, sim.now + 500]));
    sim.now += 499;
    sim.settle();
    assert_eq!(sim.running(1), None);
    sim.now += 1;
    sim.settle();
    assert_eq!(sim.running(1), Some(id));

    // Woken by the other core, which leaves the alarm to itself.
    sim.wait(1, 1, sim.now + 500);
    sim.sched.notify(id, 1, 0, sim.now);
    sim.collect();
    sim.settle();
    assert_eq!((sim.running(1), sim.sched.cores[1].deadlines), (Some(id), 0));
}

#[cfg(feature = "sched-stats")]
#[test]
fn counts_what_happens() {
    let mut sim = Sim::<2, 3>::new();
    let counters = |sim: &mut Sim<2, 3>, id: ThreadId| {
        let c = sim.sched.thread_counters(id.slot(), sim.now).unwrap().1;
        ((c.starts, c.preemptions, c.slices, c.migrations), c.run_time)
    };
    let a = sim.spawn(5, 0, 0);
    let b = sim.spawn(5, 0, 0);
    sim.settle();
    sim.now += SLICE as u64;
    sim.settle();
    assert_eq!(counters(&mut sim, a), ((1, 0, 1, 0), SLICE as u64));
    sim.now += 300;
    let high = sim.spawn(6, 0, 0);
    sim.settle();
    sim.now += 50;
    sim.wait(0, 1, NEVER);
    assert_eq!(counters(&mut sim, b), ((2, 1, 0, 0), 300));
    assert_eq!(counters(&mut sim, high), ((1, 0, 0, 0), 50));
    sim.sched.yield_now(0);
    sim.collect();
    sim.settle();
    sim.now += 7;
    assert_eq!(counters(&mut sim, b), ((2, 1, 0, 0), 300));
    assert_eq!(counters(&mut sim, a), ((2, 0, 1, 0), SLICE as u64 + 7));

    // Displaced to the other core, which was idle until now.
    let free = sim.spawn(4, ANY_CORE, 1);
    sim.settle();
    sim.now += 10;
    sim.spawn(9, 1, 1);
    sim.settle();
    for id in [a, b] {
        sim.sched.set_priority(id, 1, 0, sim.now);
    }
    sim.collect();
    sim.settle();
    assert_eq!(sim.running(0), Some(free));
    assert_eq!(counters(&mut sim, free), ((2, 1, 0, 1), 10));
    let now = sim.now;
    assert_eq!(sim.sched.core_counters(0, now), CoreCounters { switches: 6, since: now, ..CoreCounters::new() });
    let idle_time = SLICE as u64 + 357;
    assert_eq!(sim.sched.core_counters(1, now), CoreCounters { switches: 2, idle_time, since: now, ..CoreCounters::new() });
    assert_eq!(sim.sched.thread_counters(7, now), None);
}

#[test]
fn threads_go_to_idle_cores_then_to_the_lowest_priority() {
    let mut sim = Sim::<2, 3>::new();
    let a = sim.spawn(5, ANY_CORE, 1);
    assert_eq!(sim.switch, 2, "the calling core, as it ran nowhere yet");
    // The first core is spoken for, though it has not switched.
    let b = sim.spawn(3, ANY_CORE, 1);
    assert_eq!(sim.switch, 3);
    // Whichever switches first takes the higher priority.
    sim.switch(1);
    sim.settle();
    assert_eq!((sim.running(0), sim.running(1)), (Some(b), Some(a)));

    let c = sim.spawn(4, ANY_CORE, 1);
    assert_eq!(sim.switch, 1);
    sim.settle();
    assert_eq!((sim.running(0), sim.running(1)), (Some(c), Some(a)));

    // Where it last ran, over the calling core.
    sim.wait(0, 1, NEVER);
    assert_eq!(sim.running(0), Some(b));
    sim.wait(0, 1, NEVER);
    sim.wait(1, 1, NEVER);
    assert_eq!((sim.running(0), sim.running(1)), (None, None));
    sim.sched.notify(a, 1, 0, sim.now);
    sim.collect();
    assert_eq!(sim.switch, 2);
    sim.settle();

    // Displaced by a thread that can only run there, it moves on.
    let pinned = sim.spawn(6, 1, 1);
    sim.settle();
    assert_eq!((sim.running(0), sim.running(1)), (Some(a), Some(pinned)));
}
