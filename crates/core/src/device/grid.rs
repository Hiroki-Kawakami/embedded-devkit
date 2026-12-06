/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use super::{Error, Result};

/// Parts laid out in rows and columns, numbered row by row from 0.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Grid {
    pub rows: u16,
    pub cols: u16,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Position {
    pub row: u16,
    pub col: u16,
}

impl Grid {
    pub fn len(&self) -> usize {
        usize::from(self.rows) * usize::from(self.cols)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// `InvalidArgument` outside the grid.
    pub fn index(&self, row: u16, col: u16) -> Result<u16> {
        if row >= self.rows || col >= self.cols {
            return Err(Error::InvalidArgument);
        }
        u16::try_from(u32::from(row) * u32::from(self.cols) + u32::from(col)).map_err(|_| Error::InvalidArgument)
    }

    pub fn contains(&self, position: Position) -> bool {
        position.row < self.rows && position.col < self.cols
    }
}
