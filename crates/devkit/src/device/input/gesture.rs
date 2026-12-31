/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Action {
    Down,
    Up,
    Click,
    DoubleClick,
    LongPress,
}

impl Action {
    pub(super) const ALL: [Self; 5] = [Self::Down, Self::Up, Self::Click, Self::DoubleClick, Self::LongPress];

    pub(super) const fn bit(self) -> u8 {
        1 << self as u8
    }
}

/// A duration of `None` is the driver's.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Gesture {
    Down,
    Up,
    Click,
    DoubleClick(Option<Duration>),
    LongPress(Option<Duration>),
}

impl Gesture {
    const fn action(&self) -> Action {
        match self {
            Self::Down => Action::Down,
            Self::Up => Action::Up,
            Self::Click => Action::Click,
            Self::DoubleClick(_) => Action::DoubleClick,
            Self::LongPress(_) => Action::LongPress,
        }
    }
}

/// What a `Recognizer` wants of a key.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct Gestures {
    bits: u8,
    double_click: Option<Duration>,
    long_press: Option<Duration>,
}

impl Gestures {
    /// A gesture given twice panics, which in a `const` fails the build, as
    /// `gestures!` does.
    pub const fn of(list: &[Gesture]) -> Self {
        let mut this = Self { bits: 0, double_click: None, long_press: None };
        let mut i = 0;
        while i < list.len() {
            assert!(this.bits & list[i].action().bit() == 0, "a gesture given twice");
            this.add(list[i]);
            i += 1;
        }
        this
    }

    const fn add(&mut self, gesture: Gesture) {
        self.bits |= gesture.action().bit();
        match gesture {
            Gesture::DoubleClick(d) => self.double_click = d,
            Gesture::LongPress(d) => self.long_press = d,
            _ => {}
        }
    }

    /// Only the presses and releases.
    pub(super) fn levels(self) -> Self {
        Self { bits: self.bits & (Action::Down.bit() | Action::Up.bit()), double_click: None, long_press: None }
    }

    pub fn is_empty(&self) -> bool {
        self.bits == 0
    }

    pub fn contains(&self, action: Action) -> bool {
        self.bits & action.bit() != 0
    }

    /// `None` if not wanted, then the duration.
    pub fn double_click(&self) -> Option<Option<Duration>> {
        self.contains(Action::DoubleClick).then_some(self.double_click)
    }

    /// `None` if not wanted, then the duration.
    pub fn long_press(&self) -> Option<Option<Duration>> {
        self.contains(Action::LongPress).then_some(self.long_press)
    }
}

/// A later gesture replaces an earlier one of the same kind.
impl From<&[Gesture]> for Gestures {
    fn from(list: &[Gesture]) -> Self {
        let mut this = Self::default();
        for &gesture in list {
            this.add(gesture);
        }
        this
    }
}

impl<const N: usize> From<&[Gesture; N]> for Gestures {
    fn from(list: &[Gesture; N]) -> Self {
        Self::from(&list[..])
    }
}

/// `Some` of the `Gestures` of the given `Gesture`s, made at compile time:
/// `gestures![Click, LongPress(None)]`. A gesture given twice fails the build.
// Under another name at the root, where `macro_export` puts it, so that it is
// used from `device::input` only.
#[doc(hidden)]
#[macro_export]
macro_rules! __gestures {
    () => {
        compile_error!("no gestures: return `None` instead")
    };
    ($($gesture:ident $(($duration:expr))?),+ $(,)?) => {
        ::core::option::Option::Some(const {
            $crate::device::input::Gestures::of(&[$($crate::device::input::Gesture::$gesture $(($duration))?),+])
        })
    };
}
