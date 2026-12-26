//! What a station is made of, and what was left standing in one when the last train had gone.

use super::*;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

/// How far to each side of the middle a platform begins, and how high it is.
const TRACK: f32 = 17.0;
const PLATFORM: f32 = 8.0;

impl Dig<'_> {
    /// The end of a station: a wall with a way through in the middle, as wide and high as a gate's.
    pub fn end(&mut self) {
        const DOOR: (f32, f32) = (13.0, 25.0);
        let Size { half, high, .. } = self.size;
        let color = self.look.paint;
        let mut b = self.b();
        for side in [-1.0, 1.0] {
            b.block(vec3(-2.0, side * (half + DOOR.0 + 0.2) / 2.0, -4.0), vec3(5.0, half - DOOR.0 - 0.2, high + 6.0), paint::WHITE);
            b.block(vec3(-5.0, side * (DOOR.0 + 1.5), 0.0), vec3(3.0, 3.0, DOOR.1), color);
        }
        b.block(vec3(-2.0, 0.0, DOOR.1), vec3(5.0, DOOR.0 * 2.0, high - DOOR.1 + 2.0), paint::WHITE);
        b.block(vec3(-5.0, 0.0, DOOR.1), vec3(3.0, DOOR.0 * 2.0 + 6.0, 3.0), color);
    }

    /// Platforms to both sides of the track for so far ahead, and what stands on them.
    pub fn station(&mut self, long: f32) {
        // Its own boards are on the walls.
        self.bare = -long;
        let half = self.size.half;
        let color = self.look.paint;
        let mut b = self.b();
        for side in [-1.0, 1.0] {
            let wide = half - TRACK;
            let y = side * (TRACK + wide / 2.0);
            b.block(vec3(long / 2.0, y, 0.0), vec3(long, wide, PLATFORM), paint::PLASTER);
            b.seen(vec3(long / 2.0, side * (TRACK + 1.4), 8.0), vec3(long, 1.6, 0.25), color);
            for k in 0..(long / 58.0) as usize {
                let x = 29.0 + 58.0 * k as f32;
                b.block(vec3(x, side * (TRACK + 8.0), 8.0), vec3(4.0, 4.0, 46.0), color);
                b.block(vec3(x + 29.0, side * (half - 4.0), 8.0), vec3(18.0, 5.0, 5.8), paint::WOOD);
                b.seen(vec3(x + 29.0, side * (half - 0.2), 22.0), vec3(26.0, 0.6, 9.0), paint::WHITE);
                b.seen(vec3(x + 29.0, side * (half - 0.4), 25.0), vec3(26.0, 0.6, 3.0), color);
            }
        }
        self.left_behind(long);
    }

    /// What still stands and hangs in a station: a clock over the track that has stopped, a board
    /// of the trains there were, machines for tickets, a stall, bags no one came back for, and
    /// what has come in since from up in the day.
    fn left_behind(&mut self, long: f32) {
        let Size { half, high, .. } = self.size;
        let color = self.look.paint;
        let mut b = self.b();
        let wall = half - 0.4;
        b.clock(vec3(long * 0.55, 0.0, high - 15.0), 6.2, 11.0);
        b.trains(24.0, high, color);
        // Behind the pillars, by turns on the one side and on the other.
        for k in 0..(long / 58.0) as usize {
            let x = 29.0 + 58.0 * k as f32;
            let side = if k % 2 == 0 { 1.0 } else { -1.0 };
            for y in [x - 5.0, x + 5.0] {
                b.machine(vec3(y, side * (wall - 3.0), PLATFORM), side);
            }
            b.stall(vec3(x, -side * (wall - 5.0), PLATFORM), -side, color);
            b.bags(vec3(x + 43.0, side * (wall - 5.0), PLATFORM));
        }
        for k in 0..(long / 58.0) as usize {
            let x = 58.0 * k as f32;
            let side = if k % 2 == 0 { -1.0 } else { 1.0 };
            b.solid("ivy", vec3(x + 46.0, side * (half - 0.3), PLATFORM), -side * FRAC_PI_2, 1.1).hard = false;
            for side in [-1.0, 1.0] {
                b.solid("fern", vec3(x + 12.0 - side, side * (half - 3.4), PLATFORM), x + side, 0.7).hard = false;
            }
        }
    }
}

impl Build<'_> {
    /// A clock with two faces, so far from its middle to its rim, that hangs `down` from the
    /// vault. The last train went at ten past ten.
    pub(super) fn clock(&mut self, at: Vec3, rim: f32, down: f32) {
        self.seen(at + vec3(0.0, 0.0, rim * 0.8), vec3(1.0, 1.0, down), paint::SLATE);
        for (paint, thick, far) in [(paint::SLATE, 0.5, 1.0), (paint::WHITE, 0.6, 0.84)] {
            // Eight sides, by four boards across its middle, none quite as thick as another.
            let (half, thick) = (rim * far * 0.924, rim * thick);
            for k in [-1.0, 0.0, 1.0] {
                let (up, aside) = trig::sin_cos(FRAC_PI_4 * k);
                let (way, over) = (vec3(0.0, aside, up) * half, vec3(0.0, -up, aside) * (half * 0.414));
                self.plank(at + over - way, at + over + way, thick - 0.06 * (k + 1.0), half * 0.828, paint).hard = false;
            }
            self.seen(at - vec3(0.0, 0.0, half), vec3(thick - 0.18, half * 0.828, half * 2.0), paint);
        }
        for face in [-1.0, 1.0] {
            let from = at + vec3(face * (rim * 0.3 + 0.1), 0.0, 0.0);
            // The right of one who looks at it.
            let right = -face * rim;
            self.plank(from, from + vec3(0.0, -right * 0.36, rim * 0.28), 0.3, rim * 0.18, paint::SLATE).hard = false;
            self.plank(from, from + vec3(0.0, right * 0.56, rim * 0.38), 0.3, rim * 0.13, paint::SLATE).hard = false;
        }
    }

    /// The board of the trains, of which none is left but the lines they were on.
    fn trains(&mut self, x: f32, high: f32, color: Color) {
        let z = high - 22.0;
        for y in [-11.0, 11.0] {
            self.seen(vec3(x, y, z + 10.0), vec3(0.8, 0.8, 12.0), paint::SLATE);
        }
        self.seen(vec3(x, 0.0, z), vec3(2.4, 30.0, 11.0), paint::GLASS);
        for face in [-1.3, 1.3] {
            for row in 0..3 {
                let up = z + 1.6 + 3.1 * row as f32;
                self.seen(vec3(x + face, -12.0, up), vec3(0.3, 2.4, 2.0), if row == 1 { color } else { paint::SLATE });
                for (at, long) in [(-5.6, 6.0 - row as f32), (3.4, 7.0), (11.4, 3.4)] {
                    self.seen(vec3(x + face, at, up + 0.4), vec3(0.3, long, 1.2), if row == 2 { paint::SLATE } else { paint::GOLD });
                }
            }
        }
    }

    /// A machine for tickets, its back to the wall on that side.
    fn machine(&mut self, foot: Vec3, side: f32) {
        self.block(foot, vec3(7.0, 5.0, 17.0), paint::TEAL);
        let front = foot - vec3(0.0, side * 2.6, 0.0);
        self.seen(front + vec3(0.0, 0.0, 10.0), vec3(4.6, 0.4, 4.4), paint::GLASS);
        self.seen(front + vec3(1.6, 0.0, 6.6), vec3(1.6, 0.4, 2.0), paint::WHITE);
        self.seen(front + vec3(-1.0, 0.0, 3.0), vec3(3.4, 0.5, 1.8), paint::SLATE);
        self.seen(front + vec3(0.0, 0.0, 15.2), vec3(7.0, 0.5, 1.8), paint::WHITE);
    }

    /// A stall with its shutter down.
    fn stall(&mut self, foot: Vec3, side: f32, color: Color) {
        self.block(foot, vec3(24.0, 9.0, 19.0), paint::WOOD);
        let front = foot - vec3(0.0, side * 4.6, 0.0);
        self.seen(front + vec3(0.0, 0.0, 7.0), vec3(20.0, 0.5, 9.6), paint::STONE);
        for k in 0..3 {
            self.seen(front + vec3(0.0, 0.0, 8.8 + 2.8 * k as f32), vec3(20.0, 0.7, 0.8), paint::SLATE);
        }
        // Its awning, in stripes.
        for k in 0..6 {
            let x = -10.4 + 4.16 * k as f32;
            let from = foot + vec3(x, -side * 4.0, 20.0);
            self.plank(from, from + vec3(0.0, -side * 6.0, -2.6), 4.16, 0.7, if k % 2 == 0 { color } else { paint::WHITE }).hard = false;
        }
    }

    /// Bags that no one came back for.
    fn bags(&mut self, foot: Vec3) {
        for (x, y, size, paint) in [(0.0, 0.0, vec3(6.4, 2.6, 4.6), paint::BRICK), (5.4, 1.0, vec3(3.4, 2.4, 6.4), paint::BLUE), (0.4, 0.2, vec3(4.6, 2.2, 2.6), paint::BAMBOO)] {
            let up = if paint == paint::BAMBOO { 4.6 } else { 0.0 };
            self.seen(foot + vec3(x, y, up), size, paint);
            self.seen(foot + vec3(x, y, up + size.z), vec3(1.8, 0.6, 0.7), paint::SLATE);
        }
    }
}
