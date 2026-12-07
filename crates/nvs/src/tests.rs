/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::boxed::Box;
use std::string::{String, ToString};
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::{Arc, Mutex as StdMutex};
use std::vec;
use std::vec::Vec;

use devkit_core::executor::block_on;
use devkit_core::hal::flash::{Flash, MappedFlash, SharedFlash};

use super::*;

const SECTOR: usize = 0x1000;
const PAGE: usize = 0x100;

/// A NOR flash whose power can be cut: the `budget`-th program or erase does
/// only half of its work, and nothing is done after it.
#[derive(Clone)]
struct Fake {
    data: Arc<StdMutex<Vec<u8>>>,
    budget: Arc<AtomicI64>,
    cut: Arc<AtomicBool>,
    erases: Arc<StdMutex<Vec<u32>>>,
}

impl Fake {
    fn new(size: usize) -> Self {
        Self {
            data: Arc::new(StdMutex::new(vec![0xff; size])),
            budget: Arc::new(AtomicI64::new(-1)),
            cut: Arc::new(AtomicBool::new(false)),
            erases: Arc::new(StdMutex::new(vec![0; size / SECTOR])),
        }
    }

    /// Whether this operation goes through, or is cut halfway.
    fn spend(&self) -> std::result::Result<bool, hal::Error> {
        if self.cut.load(Ordering::Relaxed) {
            return Err(hal::Error::Bus);
        }
        if self.budget.fetch_sub(1, Ordering::Relaxed) == 1 {
            self.cut.store(true, Ordering::Relaxed);
            return Ok(false);
        }
        Ok(true)
    }

    /// The same contents, with the power back.
    fn restart(&self) -> Self {
        let data = self.data.lock().unwrap().clone();
        Self {
            data: Arc::new(StdMutex::new(data)),
            budget: Arc::new(AtomicI64::new(-1)),
            cut: Arc::new(AtomicBool::new(false)),
            erases: Arc::new(StdMutex::new(self.erases.lock().unwrap().clone())),
        }
    }

    fn shared(&self) -> &'static SharedFlash {
        Box::leak(Box::new(SharedFlash::mapped(self.clone())))
    }
}

impl Flash for Fake {
    fn size(&self) -> usize {
        self.data.lock().unwrap().len()
    }

    fn erase_size(&self) -> usize {
        SECTOR
    }

    fn page_size(&self) -> usize {
        PAGE
    }

    async fn read(&self, offset: usize, buf: &mut [u8]) -> hal::Result<()> {
        buf.copy_from_slice(&self.data.lock().unwrap()[offset..offset + buf.len()]);
        Ok(())
    }

    async fn program(&self, offset: usize, data: &[u8]) -> hal::Result<()> {
        let whole = self.spend()?;
        let len = if whole { PAGE } else { PAGE / 2 };
        for (byte, new) in self.data.lock().unwrap()[offset..offset + len].iter_mut().zip(data) {
            *byte &= new;
        }
        if whole { Ok(()) } else { Err(hal::Error::Bus) }
    }

    async fn erase(&self, offset: usize) -> hal::Result<()> {
        let whole = self.spend()?;
        let len = if whole { SECTOR } else { SECTOR / 2 };
        self.data.lock().unwrap()[offset..offset + len].fill(0xff);
        self.erases.lock().unwrap()[offset / SECTOR] += 1;
        if whole { Ok(()) } else { Err(hal::Error::Bus) }
    }
}

impl MappedFlash for Fake {
    fn map(&self, offset: usize, _: usize) -> hal::Result<*const u8> {
        Ok(unsafe { self.data.lock().unwrap().as_ptr().add(offset) })
    }

    fn unmap(&self, _: usize, _: usize) {}
}

fn open(fake: &Fake) -> Result<Nvs> {
    let size = fake.size();
    block_on(Nvs::open_in(fake.shared(), 0, size))
}

const COUNT: Key<u32> = Key::new("count");
const NAME: Key<String> = Key::new("name");
const BLOB: Key<Vec<u8>> = Key::new("blob");
const FLAG: Key<bool> = Key::new("flag");
const A: Key<u32> = Key::new("a");
const B: Key<u32> = Key::new("b");

#[test]
fn stores_until_reopened() {
    let fake = Fake::new(6 * SECTOR);
    {
        let nvs = open(&fake).unwrap();
        let ns = nvs.namespace("app").unwrap();
        ns.set(COUNT, &7);
        ns.set(NAME, &"tab5".to_string());
        ns.set(BLOB, &vec![1, 2, 3]);
        ns.set(FLAG, &true);
        assert_eq!(block_on(ns.get(COUNT)), Ok(Some(7)));
        block_on(ns.commit()).unwrap();
    }
    let nvs = open(&fake.restart()).unwrap();
    let ns = nvs.namespace("app").unwrap();
    assert_eq!(block_on(ns.get(COUNT)), Ok(Some(7)));
    assert_eq!(block_on(ns.get(NAME)), Ok(Some("tab5".to_string())));
    assert_eq!(block_on(ns.get(BLOB)), Ok(Some(vec![1, 2, 3])));
    assert_eq!(block_on(ns.get(FLAG)), Ok(Some(true)));
    let mut keys = block_on(ns.keys()).unwrap();
    keys.sort();
    assert_eq!(keys, ["blob", "count", "flag", "name"]);
}

#[test]
fn keeps_changes_to_the_handle_until_committed() {
    let fake = Fake::new(6 * SECTOR);
    let nvs = open(&fake).unwrap();
    let one = nvs.namespace("app").unwrap();
    let other = nvs.namespace("app").unwrap();
    one.set(COUNT, &1);
    assert_eq!(block_on(other.get(COUNT)), Ok(None));
    block_on(one.commit()).unwrap();
    assert_eq!(block_on(other.get(COUNT)), Ok(Some(1)));
    one.set(COUNT, &2);
    one.revert();
    assert_eq!(block_on(one.get(COUNT)), Ok(Some(1)));
    one.remove(COUNT);
    assert_eq!(block_on(one.get(COUNT)), Ok(None));
    block_on(one.commit()).unwrap();
    assert_eq!(block_on(other.get(COUNT)), Ok(None));
}

#[test]
fn separates_namespaces_and_types() {
    let fake = Fake::new(6 * SECTOR);
    let nvs = open(&fake).unwrap();
    let a = nvs.namespace("a").unwrap();
    let b = nvs.namespace("b").unwrap();
    a.set(COUNT, &1);
    b.set(COUNT, &2);
    block_on(a.commit()).unwrap();
    block_on(b.commit()).unwrap();
    assert_eq!(block_on(a.get(COUNT)), Ok(Some(1)));
    assert_eq!(block_on(b.get(COUNT)), Ok(Some(2)));
    assert_eq!(block_on(a.get(Key::<u16>::new("count"))), Err(Error::TypeMismatch));
    assert!(nvs.namespace("").is_err());
    assert!(nvs.namespace(&"x".repeat(33)).is_err());
}

#[test]
fn writes_nothing_for_values_already_stored() {
    let fake = Fake::new(6 * SECTOR);
    let nvs = open(&fake).unwrap();
    let ns = nvs.namespace("app").unwrap();
    ns.set(COUNT, &5);
    block_on(ns.commit()).unwrap();
    let before = fake.data.lock().unwrap().clone();
    ns.set(COUNT, &5);
    block_on(ns.commit()).unwrap();
    assert!(*fake.data.lock().unwrap() == before);
}

#[test]
fn rejects_what_does_not_fit() {
    let fake = Fake::new(6 * SECTOR);
    let nvs = open(&fake).unwrap();
    let ns = nvs.namespace("app").unwrap();
    ns.set(BLOB, &vec![0; SECTOR]);
    assert_eq!(block_on(ns.commit()), Err(Error::TooLarge));
    assert!(ns.is_changed());
    ns.set(BLOB, &vec![7; 3000]);
    block_on(ns.commit()).unwrap();
    assert_eq!(block_on(ns.get(BLOB)).unwrap().unwrap().len(), 3000);
}

#[test]
fn fills_up_and_reports_it() {
    let fake = Fake::new(4 * SECTOR);
    let nvs = open(&fake).unwrap();
    let ns = nvs.namespace("app").unwrap();
    let mut stored = 0;
    for i in 0..100 {
        let key = Key::<Vec<u8>>::new(Box::leak(format!("k{i}").into_boxed_str()));
        ns.set(key, &vec![i as u8; 1000]);
        match block_on(ns.commit()) {
            Ok(()) => stored += 1,
            Err(Error::NoSpace) => {
                ns.revert();
                break;
            }
            Err(e) => panic!("{e:?}"),
        }
    }
    assert!(stored >= 3, "{stored}");
    drop(nvs);
    let nvs = open(&fake.restart()).unwrap();
    let ns = nvs.namespace("app").unwrap();
    for i in 0..stored {
        let key = Key::<Vec<u8>>::new(Box::leak(format!("k{i}").into_boxed_str()));
        assert_eq!(block_on(ns.get(key)).unwrap(), Some(vec![i as u8; 1000]));
    }
}

#[test]
fn compacts_splits_and_wears_evenly() {
    let fake = Fake::new(16 * SECTOR);
    let nvs = open(&fake).unwrap();
    let ns = nvs.namespace("app").unwrap();
    let keys: Vec<Key<u32>> =
        (0..200).map(|i| Key::new(Box::leak(format!("key{i}").into_boxed_str()))).collect();
    for (i, key) in keys.iter().enumerate() {
        ns.set(*key, &(i as u32));
    }
    block_on(ns.commit()).unwrap();
    for round in 0..3000u32 {
        ns.set(keys[(round % 3) as usize], &round);
        block_on(ns.commit()).unwrap();
    }
    drop((ns, nvs));
    let nvs = open(&fake.restart()).unwrap();
    let ns = nvs.namespace("app").unwrap();
    for (i, key) in keys.iter().enumerate().skip(3) {
        assert_eq!(block_on(ns.get(*key)), Ok(Some(i as u32)));
    }
    for i in 0..3u32 {
        assert_eq!(block_on(ns.get(keys[i as usize])), Ok(Some(2997 + i)));
    }
    let erases = fake.erases.lock().unwrap().clone();
    let (min, max) = (*erases.iter().min().unwrap(), *erases.iter().max().unwrap());
    assert!(max - min <= 64 + 8, "{erases:?}");
    assert!(min > 0, "{erases:?}");
}

/// How the power-cut runs write: each commit sets `a` and `b` to its number,
/// and one of `pads` keys to `value_len` bytes of it.
#[derive(Clone, Copy)]
struct Run {
    blocks: usize,
    value_len: usize,
    pads: u32,
}

impl Run {
    fn pad(&self, i: u32) -> Key<Vec<u8>> {
        Key::new(Box::leak(format!("pad{}", i % self.pads).into_boxed_str()))
    }

    fn commit(&self, ns: &Namespace, i: u32) -> Result<()> {
        ns.set(A, &i);
        ns.set(B, &i);
        ns.set(self.pad(i), &vec![i as u8; self.value_len]);
        block_on(ns.commit())
    }

    /// A flash after commits 0 to `last`.
    fn warm(&self, last: u32) -> Fake {
        let fake = Fake::new(self.blocks * SECTOR);
        let nvs = open(&fake).unwrap();
        let ns = nvs.namespace("app").unwrap();
        for i in 0..=last {
            self.commit(&ns, i).unwrap();
        }
        fake
    }
}

/// Goes on from `warm`, after commit `from`, until the power is cut at
/// `budget`, then checks that `a` and `b` are from the same commit, and that it
/// can go on.
fn survive_cut(run: Run, warm: &Fake, from: u32, commits: u32, budget: i64) -> bool {
    let fake = warm.restart();
    {
        let nvs = open(&fake).unwrap();
        let ns = nvs.namespace("app").unwrap();
        fake.budget.store(budget, Ordering::Relaxed);
        let mut i = from;
        while !fake.cut.load(Ordering::Relaxed) && i < from + commits {
            i += 1;
            let _ = run.commit(&ns, i);
        }
        if !fake.cut.load(Ordering::Relaxed) {
            return false;
        }
    }
    let pad = |i| run.pad(i);
    let value_len = run.value_len;
    let fake = fake.restart();
    let nvs = open(&fake).unwrap_or_else(|e| panic!("open after cut at {budget}: {e:?}"));
    let ns = nvs.namespace("app").unwrap();
    let a = block_on(ns.get(A)).unwrap().unwrap();
    let b = block_on(ns.get(B)).unwrap().unwrap();
    assert_eq!(a, b, "cut at {budget}");
    if a > 0 {
        assert_eq!(block_on(ns.get(pad(a))).unwrap().unwrap(), vec![a as u8; value_len], "cut at {budget}");
    }
    ns.set(A, &1000);
    ns.set(B, &1000);
    block_on(ns.commit()).unwrap_or_else(|e| panic!("commit after cut at {budget}: {e:?}"));
    drop((ns, nvs));
    let nvs = open(&fake.restart()).unwrap();
    let ns = nvs.namespace("app").unwrap();
    assert_eq!(block_on(ns.get(A)), Ok(Some(1000)), "cut at {budget}");
    true
}

const COMPACTING: Run = Run { blocks: 4, value_len: 300, pads: 1 };
const FEW_BLOCKS: Run = Run { blocks: 3, value_len: 900, pads: 1 };
const SPLITTING: Run = Run { blocks: 8, value_len: 200, pads: 16 };
/// The directory is replaced between its 80th and 140th commits.
const DIRECTORY: Run = Run { blocks: 6, value_len: 8, pads: 1 };

/// With compactions, splits, and replaced directories among what is cut.
#[test]
fn survives_power_cuts_anywhere() {
    for (run, from, commits) in [(COMPACTING, 0, 60), (FEW_BLOCKS, 0, 60), (SPLITTING, 0, 120), (DIRECTORY, 80, 60)] {
        let warm = run.warm(from);
        let mut budget = 1;
        while survive_cut(run, &warm, from, commits, budget) {
            budget += 1;
        }
        assert!(budget > 100, "{} blocks, {} bytes: cut only {budget} times", run.blocks, run.value_len);
    }
}

/// The same runs without cuts, to show that they split and replace the
/// directory.
#[test]
fn power_cut_runs_reach_every_operation() {
    let nvs = open(&SPLITTING.warm(120)).unwrap();
    assert!(nvs.store.layout().0 > 1);
    for (last, replaced) in [(80, false), (140, true)] {
        let nvs = open(&DIRECTORY.warm(last)).unwrap();
        assert_eq!(nvs.store.layout().1 != 0, replaced, "after {last}");
    }
}

#[test]
fn survives_power_cuts_while_formatting() {
    for budget in 1..40 {
        let fake = Fake::new(6 * SECTOR);
        fake.budget.store(budget, Ordering::Relaxed);
        let _ = open(&fake);
        let fake = fake.restart();
        let nvs = open(&fake).unwrap_or_else(|e| panic!("cut at {budget}: {e:?}"));
        let ns = nvs.namespace("app").unwrap();
        ns.set(COUNT, &1);
        block_on(ns.commit()).unwrap();
    }
}

#[test]
fn opens_only_its_own_format() {
    let fake = Fake::new(6 * SECTOR);
    fake.data.lock().unwrap()[100] = 0;
    assert_eq!(open(&fake).err(), Some(Error::Unformatted));
    let flash = fake.shared();
    block_on(Nvs::format_in(flash, 0, 6 * SECTOR, 2 * SECTOR)).unwrap();
    let nvs = block_on(Nvs::open_in(flash, 0, 6 * SECTOR)).unwrap();
    let ns = nvs.namespace("app").unwrap();
    ns.set(BLOB, &vec![1; 6000]);
    block_on(ns.commit()).unwrap();
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mode {
    Normal,
    Limited,
}

impl Value for Mode {
    type Raw = u8;

    fn from_raw(raw: u8) -> Option<Self> {
        match raw {
            0 => Some(Self::Normal),
            1 => Some(Self::Limited),
            _ => None,
        }
    }

    fn to_raw(&self) -> u8 {
        *self as u8
    }
}

#[test]
fn stores_types_of_the_application() {
    let fake = Fake::new(6 * SECTOR);
    let nvs = open(&fake).unwrap();
    let ns = nvs.namespace("app").unwrap();
    let mode = Key::<Mode>::new("mode");
    ns.set(mode, &Mode::Limited);
    block_on(ns.commit()).unwrap();
    assert_eq!(block_on(ns.get(mode)), Ok(Some(Mode::Limited)));
    ns.set(Key::<u8>::new("mode"), &9);
    assert_eq!(block_on(ns.get(mode)), Err(Error::TypeMismatch));
}
