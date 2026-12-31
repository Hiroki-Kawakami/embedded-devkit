/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * What an input device is, and what its reports have.
 */

use core::fmt;

use super::{Action, Surface};
use crate::device::{Error, Grid, Position, Result};

/// The usage pages of HID that keys and axes are named by.
pub mod page {
    pub const GENERIC_DESKTOP: u16 = 0x01;
    pub const KEYBOARD: u16 = 0x07;
    pub const BUTTON: u16 = 0x09;
    pub const CONSUMER: u16 = 0x0c;
}

/// A usage of HID: its page and its ID in the page.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Usage {
    pub page: u16,
    pub id: u16,
}

impl Usage {
    pub const X: Self = Self::new(page::GENERIC_DESKTOP, 0x30);
    pub const Y: Self = Self::new(page::GENERIC_DESKTOP, 0x31);
    /// Away from the user is positive.
    pub const WHEEL: Self = Self::new(page::GENERIC_DESKTOP, 0x38);
    /// A wheel that goes sideways; to the right is positive.
    pub const PAN: Self = Self::new(page::CONSUMER, 0x238);

    pub const fn new(page: u16, id: u16) -> Self {
        Self { page, id }
    }

    /// Button `n` of the button page, from 1.
    pub const fn button(n: u16) -> Self {
        Self::new(page::BUTTON, n)
    }
}

/// At least one of the two is there.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Key {
    pub usage: Option<Usage>,
    pub position: Option<Position>,
}

impl Key {
    /// Its number on the button page, if it has one.
    pub fn button(&self) -> Option<u16> {
        self.usage.filter(|u| u.page == page::BUTTON).map(|u| u.id)
    }
}

impl From<Usage> for Key {
    fn from(usage: Usage) -> Self {
        Self { usage: Some(usage), position: None }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Kind {
    Buttons,
    Keyboard,
    Mouse,
    Touch,
    Gamepad,
    Other,
}

/// How a key is told of.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Source {
    /// Presses and releases are reported, and any gesture is told apart.
    Raw,
    /// The device only tells these gestures, to a `Recognizer`.
    Gestures(Actions),
}

/// A set of `Action`s.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct Actions(u8);

impl Actions {
    pub const fn of(list: &[Action]) -> Self {
        let mut bits = 0;
        let mut i = 0;
        while i < list.len() {
            bits |= list[i].bit();
            i += 1;
        }
        Self(bits)
    }

    pub const fn contains(self, action: Action) -> bool {
        self.0 & action.bit() != 0
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Range {
    /// How far it went since the last report.
    Relative,
    /// Where it is, both ends included.
    Absolute { min: i32, max: i32 },
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Axis {
    pub usage: Usage,
    pub range: Range,
}

/// Something that reports have.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Element {
    Key { key: Key, source: Source },
    /// Keys of a page from `first` to `last`, all `Source::Raw`. The device may
    /// not have each of them.
    Keys { page: u16, first: u16, last: u16 },
    Axis(Axis),
}

/// Tells the elements when asked, from whatever the driver keeps. Must not
/// wait for the hardware.
pub trait Elements {
    fn each(&self, visit: &mut dyn FnMut(Element));
}

/// Of a device without keys and axes.
impl Elements for () {
    fn each(&self, _visit: &mut dyn FnMut(Element)) {}
}

impl<const N: usize> Elements for [Element; N] {
    fn each(&self, visit: &mut dyn FnMut(Element)) {
        self.iter().copied().for_each(visit);
    }
}

#[derive(Clone, Copy)]
pub struct Info<'a> {
    pub kind: Kind,
    /// Of a device that reports contacts.
    pub surface: Option<Surface>,
    /// Of the positions of the keys, if they have them.
    pub grid: Option<Grid>,
    pub elements: &'a dyn Elements,
}

impl Info<'_> {
    pub fn elements(&self, mut visit: impl FnMut(Element)) {
        self.elements.each(&mut visit);
    }

    /// `None` if there is no such key.
    pub fn source(&self, usage: Usage) -> Option<Source> {
        self.find(|element| match element {
            Element::Key { key, source } if key.usage == Some(usage) => Some(source),
            Element::Keys { page, first, last } if page == usage.page && (first..=last).contains(&usage.id) => {
                Some(Source::Raw)
            }
            _ => None,
        })
    }

    /// As `source`, for the key at `position`.
    pub fn source_at(&self, position: Position) -> Option<Source> {
        self.find(|element| match element {
            Element::Key { key, source } if key.position == Some(position) => Some(source),
            _ => None,
        })
    }

    pub fn has_key(&self, usage: Usage) -> bool {
        self.source(usage).is_some()
    }

    pub(super) fn has_keys(&self) -> bool {
        self.find(|element| (!matches!(element, Element::Axis(_))).then_some(())).is_some()
    }

    pub(super) fn check(&self) -> Result<()> {
        if let Some(surface) = &self.surface {
            surface.check()?;
        }
        let nameless = |element| matches!(element, Element::Key { key: Key { usage: None, position: None }, .. });
        self.find(|element| nameless(element).then_some(())).map_or(Ok(()), |()| Err(Error::InvalidArgument))
    }

    fn find<T>(&self, mut matches: impl FnMut(Element) -> Option<T>) -> Option<T> {
        let mut found = None;
        self.elements(|element| {
            if found.is_none() {
                found = matches(element);
            }
        });
        found
    }
}

impl fmt::Debug for Info<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        struct List<'a>(&'a dyn Elements);

        impl fmt::Debug for List<'_> {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                let mut list = f.debug_list();
                self.0.each(&mut |element| {
                    list.entry(&element);
                });
                list.finish()
            }
        }

        f.debug_struct("Info")
            .field("kind", &self.kind)
            .field("surface", &self.surface)
            .field("grid", &self.grid)
            .field("elements", &List(self.elements))
            .finish()
    }
}
