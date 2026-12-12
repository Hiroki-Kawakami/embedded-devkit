/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Who uses a pin besides its owner: readers, and the pull that they share.
 */

use devkit::claim::InUse;

use super::Pull;

#[derive(Clone, Copy)]
struct Share {
    readers: u8,
    pull: Pull,
    /// Readers that set `pull`, and the owner if `owner_pull`.
    pull_holders: u8,
    owner_pull: bool,
    input_off: bool,
}

/// The readers and pulls of `N` pins. Readers only keep a pin's input on, so
/// any number of them, and its owner, can have it. Those that set a pull share
/// it if they set the same one.
pub struct Shares<const N: usize>([Share; N]);

impl<const N: usize> Shares<N> {
    #[allow(clippy::new_without_default)]
    pub const fn new() -> Self {
        Self([Share { readers: 0, pull: Pull::None, pull_holders: 0, owner_pull: false, input_off: false }; N])
    }

    /// `InUse` if the owner turned the input off, or others hold another pull.
    pub fn add_reader(&mut self, pin: usize, pull: Option<Pull>) -> Result<(), InUse> {
        let share = &mut self.0[pin];
        if share.input_off {
            return Err(InUse);
        }
        if let Some(pull) = pull {
            if share.pull_holders > 0 && share.pull != pull {
                return Err(InUse);
            }
            share.pull = pull;
            share.pull_holders += 1;
        }
        share.readers += 1;
        Ok(())
    }

    /// With the pull that `add_reader` was given.
    pub fn remove_reader(&mut self, pin: usize, pull: Option<Pull>) {
        let share = &mut self.0[pin];
        share.readers -= 1;
        if pull.is_some() {
            share.pull_holders -= 1;
        }
    }

    /// `InUse` if readers hold another pull.
    pub fn set_owner_pull(&mut self, pin: usize, pull: Pull) -> Result<(), InUse> {
        let share = &mut self.0[pin];
        let others = share.pull_holders - share.owner_pull as u8;
        if others > 0 && share.pull != pull {
            return Err(InUse);
        }
        share.pull = pull;
        if !share.owner_pull {
            share.owner_pull = true;
            share.pull_holders += 1;
        }
        Ok(())
    }

    /// `InUse` while readers have the pin.
    pub fn turn_input_off(&mut self, pin: usize) -> Result<(), InUse> {
        let share = &mut self.0[pin];
        if share.readers > 0 {
            return Err(InUse);
        }
        share.input_off = true;
        Ok(())
    }

    /// When the owner lets the pin go.
    pub fn release_owner(&mut self, pin: usize) {
        let share = &mut self.0[pin];
        if share.owner_pull {
            share.owner_pull = false;
            share.pull_holders -= 1;
        }
        share.input_off = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn readers_share_a_pull() {
        let mut shares = Shares::<2>::new();
        shares.add_reader(0, Some(Pull::Up)).unwrap();
        shares.add_reader(0, None).unwrap();
        shares.add_reader(0, Some(Pull::Up)).unwrap();
        assert_eq!(shares.add_reader(0, Some(Pull::Down)), Err(InUse));
        assert_eq!(shares.set_owner_pull(0, Pull::None), Err(InUse));
        shares.set_owner_pull(0, Pull::Up).unwrap();
        shares.remove_reader(0, Some(Pull::Up));
        shares.remove_reader(0, Some(Pull::Up));
        shares.release_owner(0);
        shares.add_reader(0, Some(Pull::Down)).unwrap();
        shares.add_reader(1, Some(Pull::Up)).unwrap();
    }

    #[test]
    fn the_owner_changes_its_own_pull() {
        let mut shares = Shares::<1>::new();
        shares.set_owner_pull(0, Pull::Up).unwrap();
        shares.set_owner_pull(0, Pull::Down).unwrap();
        assert_eq!(shares.add_reader(0, Some(Pull::Up)), Err(InUse));
        shares.add_reader(0, Some(Pull::Down)).unwrap();
        assert_eq!(shares.set_owner_pull(0, Pull::Up), Err(InUse));
    }

    #[test]
    fn input_off_excludes_readers() {
        let mut shares = Shares::<1>::new();
        shares.add_reader(0, None).unwrap();
        assert_eq!(shares.turn_input_off(0), Err(InUse));
        shares.remove_reader(0, None);
        shares.turn_input_off(0).unwrap();
        assert_eq!(shares.add_reader(0, None), Err(InUse));
        shares.release_owner(0);
        shares.add_reader(0, None).unwrap();
    }
}
