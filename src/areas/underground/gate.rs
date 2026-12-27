//! A way between the city and what is under it: straight stairs through a hole in the ground, a
//! landing at their foot, and on from there to the right, as a runner on the way down sees it.

use super::*;
use std::f32::consts::{FRAC_PI_2, PI};

/// How wide the stairs are, how thick their walls are and how long the landing is.
const WIDE: f32 = 24.0;
const THICK: f32 = 4.0;
const LANDING: f32 = 27.0;
/// How long the hole over them is: past it there is room under the ground.
const OPEN: f32 = 84.0;
/// How thick the roof over them is, and how far out of a roof a lamp is: the eye behind a runner
/// goes up close under it.
const ROOF: f32 = 5.0;
const OUT: f32 = 0.15;
/// How high the way on from the landing is.
const HIGH: f32 = 25.0;
/// How far a step goes on and up, as `Build::stairs` has them.
const STEP: (f32, f32) = (4.6, 2.6);

/// A way down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gate {
    /// Where the first step is, in the middle of it.
    pub at: Vec2,
    /// The way down, in quarter turns from the way of x.
    pub turn: u8,
    pub deep: f32,
    /// How far on from the middle of the stairs the station begins.
    pub on: f32,
    pub color: Color,
}

impl Gate {
    /// How far the stairs go.
    pub fn long(&self) -> f32 {
        (self.deep / STEP.1).ceil() * STEP.0
    }

    /// From `from` to `to` along the way down and so far to each side of it, as it lies.
    const fn rect(&self, from: f32, to: f32, half: f32) -> Rect {
        let long = to - from;
        match self.turn {
            0 => Rect::new(self.at.x + from, self.at.y - half, long, half * 2.0),
            1 => Rect::new(self.at.x - half, self.at.y + from, half * 2.0, long),
            2 => Rect::new(self.at.x - to, self.at.y - half, long, half * 2.0),
            _ => Rect::new(self.at.x - half, self.at.y - to, half * 2.0, long),
        }
    }

    pub fn mouth(&self) -> Mouth {
        let half = WIDE / 2.0 + THICK;
        // One sees the sky from the stairs, and from behind who goes down them.
        Mouth { open: self.rect(0.0, OPEN, half), sees: self.rect(-60.0, self.long(), half), foot: -self.deep }
    }

    /// All that there is of it, down to where the station begins.
    pub fn reach(&self) -> Rect {
        let (from, long) = (self.rect(-8.0, self.long() + LANDING + THICK, WIDE / 2.0 + THICK), self.on.abs());
        Rect::new(from.x - long, from.y - long, from.w + long * 2.0, from.h + long * 2.0)
    }

    /// The middle of the way on from the landing, where the station begins.
    pub fn foot(&self) -> Vec3 {
        let way = Vec2::from_angle(f32::from(self.turn) * FRAC_PI_2);
        (self.at + way * (self.long() + LANDING / 2.0) + way.perpendicular() * self.on).at_height(-self.deep)
    }

    pub(super) fn build(&self, works: &mut Works) {
        let (top, long, on, color) = (-self.deep, self.long(), self.on, self.color);
        let turn = f32::from(self.turn) * FRAC_PI_2;
        let mut b = works.b(self.at.at_height(0.0), turn);
        // From here x is the way down, and y to the right of one who goes it.
        let half = WIDE / 2.0;
        b.stairs(vec3(long, 0.0, top), PI, WIDE, -top, paint::STONE);
        let end = long + LANDING;
        for side in [-1.0, 1.0] {
            // To the right of its foot is the way on.
            let to = if side > 0.0 { long } else { end };
            b.block(vec3(to / 2.0, side * (half + THICK / 2.0), top - 4.0), vec3(to, THICK, -top + 3.9), paint::WHITE);
            b.seen(vec3(to / 2.0, side * (half - 0.1), top - 4.0), vec3(to, 0.4, 5.6), color);
            // What is over the ground of it: a low wall with its color along it.
            b.block(vec3(OPEN / 2.0 + 1.0, side * (half + 1.4), -0.1), vec3(OPEN + 2.0, 2.8, 8.0), paint::WHITE);
            b.block(vec3(OPEN / 2.0 + 1.0, side * (half + 1.4), 7.9), vec3(OPEN + 3.0, 3.6, 1.2), color);
        }
        b.block(vec3(OPEN, 0.0, -24.0), vec3(4.0, WIDE + 5.6, 31.9), paint::WHITE);
        b.block(vec3(OPEN, 0.0, 7.9), vec3(4.8, WIDE + 6.4, 1.2), color);
        // The roof of it past the hole, which goes down with the steps.
        let roof = [vec3(OPEN - 2.0, 0.0, -20.0), vec3(long, 0.0, top + 46.0)];
        b.plank(roof[0], roof[1], WIDE + 8.0, ROOF, paint::PLASTER);
        b.block(vec3((long + end) / 2.0, 0.0, top + 41.0), vec3(end - long + 6.0, WIDE + 8.0, 5.0), paint::PLASTER);
        b.block(vec3(end + 2.0, 0.0, top - 4.0), vec3(4.0, WIDE + 8.0, 52.0), paint::WHITE);
        // The landing, and on from it.
        b.block(vec3((long + end) / 2.0, 0.0, top - 4.0), vec3(LANDING + 2.0, WIDE + 4.0, 4.0), paint::PLASTER);
        let (far, beside) = (on - half, (on + half) / 2.0);
        b.block(vec3((long + end) / 2.0, beside, top - 4.0), vec3(LANDING + 2.0, far + 6.0, 3.95), paint::PLASTER);
        for x in [long - 2.0, end + 2.0] {
            b.block(vec3(x, beside + 1.0, top - 4.0), vec3(4.0, far + 4.0, 34.0), paint::WHITE);
        }
        b.block(vec3((long + end) / 2.0, beside + 1.0, top + HIGH), vec3(LANDING + 8.0, far + 4.0, 5.0), paint::PLASTER);
        b.block(vec3((long + end) / 2.0, half + 2.0, top + HIGH), vec3(LANDING + 6.0, 4.0, 20.0), paint::WHITE);
        self.sign(&mut b);
        let warm = Color::hex(0xff_dc_a0);
        let way = Vec2::from_angle(turn);
        let lamp = |along: f32, z: f32| (self.at + way * along).at_height(z);
        works.lamp(lamp(end - LANDING / 2.0, top + 41.0 - OUT), turn, 90.0, warm);
        // In the roof, and down with it.
        let along = OPEN + 24.0;
        let down = (roof[0].z - roof[1].z) / (roof[1].x - roof[0].x);
        let tilt = trig::atan2(down, 1.0);
        let under = roof[0].z - down * (along - roof[0].x) - (ROOF + OUT) / trig::cos(tilt);
        works.lamp(lamp(along, under), turn, 80.0, warm);
        works.lamps.last_mut().expect("just made").tilt = tilt;
    }

    /// What says from afar what it is: a post with an arrow down, the same at each of them.
    fn sign(&self, b: &mut Build) {
        let half = WIDE / 2.0 + 1.4;
        b.block(vec3(2.0, half, 9.0), vec3(2.0, 2.0, 24.0), paint::SLATE);
        b.block(vec3(2.0, half, 33.0), vec3(3.0, 15.0, 15.0), paint::BLUE);
        for face in [-1.7, 1.7] {
            b.seen(vec3(2.0 + face, half, 40.0), vec3(0.4, 2.4, 6.0), paint::WHITE);
            for side in [-1.0, 1.0] {
                let tip = vec3(2.0 + face, half, 35.4);
                b.plank(tip, tip + vec3(0.0, side * 4.4, 4.8), 0.4, 2.6, paint::WHITE).hard = false;
            }
        }
    }
}
