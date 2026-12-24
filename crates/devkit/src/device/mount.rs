/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

/// Where something points on the body of the board, as seen by who looks at
/// its front while it is held the way that it normally is.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Direction {
    Right,
    Left,
    Up,
    Down,
    Front,
    Back,
}

impl Direction {
    /// Which of right, up and front it is along, and whether it is opposite
    /// to that.
    const fn axis(self) -> (usize, bool) {
        match self {
            Self::Right => (0, false),
            Self::Left => (0, true),
            Self::Up => (1, false),
            Self::Down => (1, true),
            Self::Front => (2, false),
            Self::Back => (2, true),
        }
    }
}

/// Where the axes of a device point on the body of the board.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Mount {
    axes: [Direction; 3],
}

impl Mount {
    /// Panics, which in a `const` fails the build, unless each is along
    /// another axis of the body. The axes may be left-handed, as those of some
    /// chips are.
    pub const fn new(x: Direction, y: Direction, z: Direction) -> Self {
        let (a, b, c) = (x.axis().0, y.axis().0, z.axis().0);
        assert!(a != b && b != c && c != a, "axes along the same axis of the body");
        Self { axes: [x, y, z] }
    }

    /// Of X, Y and Z.
    pub const fn axes(&self) -> [Direction; 3] {
        self.axes
    }

    /// What is `[x, y, z]` on the device, as `[right, up, front]` on the body.
    pub fn to_body(&self, device: [i32; 3]) -> [i32; 3] {
        let mut body = [0; 3];
        for (direction, value) in self.axes.iter().zip(device) {
            let (axis, opposite) = direction.axis();
            body[axis] = if opposite { value.saturating_neg() } else { value };
        }
        body
    }

    /// What is `[right, up, front]` on the body, as `[x, y, z]` on the device.
    pub fn to_device(&self, body: [i32; 3]) -> [i32; 3] {
        self.axes.map(|direction| {
            let (axis, opposite) = direction.axis();
            if opposite { body[axis].saturating_neg() } else { body[axis] }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::Direction::*;
    use super::*;

    #[test]
    fn vectors_go_to_the_body_and_back() {
        let mount = Mount::new(Up, Left, Front);
        assert_eq!(mount.to_body([1, 2, 3]), [-2, 1, 3]);
        assert_eq!(mount.to_device([-2, 1, 3]), [1, 2, 3]);
    }

    #[test]
    fn axes_may_be_left_handed() {
        assert_eq!(Mount::new(Right, Up, Back).to_body([1, 2, 3]), [1, 2, -3]);
    }

    #[test]
    #[should_panic(expected = "the same axis")]
    fn axes_are_along_different_ones() {
        Mount::new(Right, Up, Left);
    }
}
