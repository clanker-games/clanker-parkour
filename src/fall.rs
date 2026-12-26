//! What a landing costs, by how far the fall was, and a body that is thrown down.
//!
//! Up to `fall_safe` nothing. From there to `fall_roll` a roll saves it: the drop
//! button, pressed in the last third of a second before the feet are down, and the
//! speed goes on. Harder than that, or with no press, the runner goes limp, tumbles on
//! as the fall threw them, and is up again in about a second. Water is soft from any
//! height. One who falls faster than a roll takes is seen to be `lost`.
//!
//! A fall is told by how hard it meets the ground and not by where it began, so a
//! catch, a wall or a bar on the way down makes it a new one, and a slope that goes
//! the way of the fall takes some of it. The limp body is thirteen points held apart
//! by its bones, moved by the runner's own step, so all players of a match see the
//! same tumble.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::geom::{Body, cross, lerp, unit};
use crate::runner::{Did, Mode, Moves, Place, RUNNER, Runner, WATER, Want};

/// The joints of a body, the left one of two first.
pub const JOINTS: usize = 13;
pub const HEAD: usize = 0;
pub const SHOULDERS: [usize; 2] = [1, 2];
pub const HIPS: [usize; 2] = [3, 4];
pub const ELBOWS: [usize; 2] = [5, 6];
pub const HANDS: [usize; 2] = [7, 8];
pub const KNEES: [usize; 2] = [9, 10];
pub const FEET: [usize; 2] = [11, 12];

/// Each joint of one who falls, by how far ahead, to the right and up it is, as far apart
/// as the bones of `pose.rs` are long.
const FALLING: [Vec3; JOINTS] = [
    vec3(1.200, 0.000, 14.200),
    vec3(0.600, -2.080, 11.157),
    vec3(0.600, 2.080, 11.157),
    vec3(0.000, -1.100, 7.000),
    vec3(0.000, 1.100, 7.000),
    vec3(1.111, -4.637, 12.308),
    vec3(2.060, 4.469, 11.688),
    vec3(2.274, -6.032, 14.168),
    vec3(3.795, 5.709, 13.175),
    vec3(2.085, -1.517, 4.220),
    vec3(1.278, 1.739, 3.805),
    vec3(0.542, -1.517, 1.134),
    vec3(-0.699, 1.880, 0.981),
];

/// What holds the points apart: always as they are, or never nearer than so.
const BONES: [(usize, usize); 18] = [
    (1, 2), (3, 4), (1, 3), (2, 4), (1, 4), (2, 3), (0, 1), (0, 2),
    (1, 5), (2, 6), (5, 7), (6, 8), (3, 9), (4, 10), (9, 11), (10, 12), (0, 3), (0, 4),
];
const APART: [(usize, usize, f32); 20] = [
    (11, 3, 3.0), (12, 4, 3.0), (7, 1, 2.2), (8, 2, 2.2), (9, 10, 1.6), (11, 12, 1.6),
    (9, 1, 3.4), (10, 2, 3.4), (7, 0, 2.2), (8, 0, 2.2),
    (11, 0, 6.0), (12, 0, 6.0), (11, 1, 5.0), (11, 2, 5.0), (12, 1, 5.0), (12, 2, 5.0),
    (9, 0, 4.6), (10, 0, 4.6), (11, 4, 2.4), (12, 3, 2.4),
];
/// How thick each point is.
const THICK: [f32; JOINTS] = [1.4, 1.2, 1.2, 1.3, 1.3, 0.7, 0.7, 0.6, 0.6, 0.8, 0.8, 0.7, 0.7];
/// How often the bones and the ground are gone over in a step.
const ROUNDS: usize = 4;
/// What is left of a point's speed each step, and of that along what it touches.
const AIR: f32 = 0.995;
const RUBS: f32 = 0.9;
/// How much of the fall is still in the head as the feet stop.
const FOLDS: f32 = 0.75;
/// How fast it goes over, in radians a second: always, and for each unit a second it ran.
const TUMBLE: (f32, f32) = (2.4, 0.15);
/// And round to a side, with nothing drawn from chance: which side, the place says.
const TWIST: f32 = 3.5;
/// The most a point goes in a step: no bone is pulled through a wall by a hard fall.
const FASTEST: f32 = 4.0;
/// Slower than this, in units a second, it lies still.
const STILL: f32 = 9.0;
/// How near the edge of a sill feet are that hit it.
const SILL: f32 = 4.0;
/// With no ground for it to stand up on after so many steps, it is put where it came down.
const LOST: u32 = 480;

/// A body that has gone limp: where each joint is and was a step ago.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(into = "Vec<f32>", try_from = "Vec<f32>")]
pub struct Limp {
    pub at: [Vec3; JOINTS],
    was: [Vec3; JOINTS],
    /// Where feet stood as it went down.
    stood: Vec3,
}

/// As a list of numbers alone, so that one who joins a match is sent little.
impl From<Limp> for Vec<f32> {
    fn from(limp: Limp) -> Vec<f32> {
        limp.at.into_iter().chain(limp.was).chain([limp.stood]).flat_map(|v| [v.x, v.y, v.z]).collect()
    }
}

impl TryFrom<Vec<f32>> for Limp {
    type Error = &'static str;

    fn try_from(numbers: Vec<f32>) -> Result<Limp, &'static str> {
        const COUNT: usize = 3 * (2 * JOINTS + 1);
        let numbers: [f32; COUNT] = numbers.try_into().map_err(|_| "a limp body is 81 numbers")?;
        let at = |k: usize| vec3(numbers[3 * k], numbers[3 * k + 1], numbers[3 * k + 2]);
        Ok(Limp { at: std::array::from_fn(at), was: std::array::from_fn(|k| at(JOINTS + k)), stood: at(2 * JOINTS) })
    }
}

impl Limp {
    /// Goes limp at `feet`, facing `heading`, with `came` as the speed of the fall.
    /// Goes limp with its chest at `chest`, laid out head first the way `fore`, and hitting
    /// something at `came`. Nothing of it begins in a wall.
    fn flat(place: Place<'_>, chest: Vec3, fore: Vec2, came: Vec3, stood: Vec3) -> Limp {
        // Head up a little, and behind where the ball of the dive was, which it has come through.
        let at = FALLING.map(|joint| {
            let along = (joint.z - 12.6).min(1.6);
            let up = -(joint.x - 0.6) * 0.5 + (along * 0.12).max(-0.9);
            let to = chest + (fore * along + fore.perpendicular() * (joint.y * 0.8)).at_height(up);
            match place.solids.ray(chest, to) {
                Some(hit) => lerp(chest, to, (hit.share - 0.15).max(0.0)),
                None => to,
            }
        });
        // Over the head: hips and legs come up as the chest stops.
        let was = at.map(|p| {
            let behind = (chest - p).ground().dot(fore).max(0.0);
            p - (came + vec3(0.0, 0.0, behind * 3.4)) * DT
        });
        Limp { at, was, stood }
    }

    fn new(feet: Vec3, heading: f32, came: Vec3) -> Limp {
        let fore = Vec2::from_angle(heading);
        let at = FALLING.map(|joint| {
            feet + (fore * joint.x + fore.perpendicular() * joint.y).at_height(joint.z)
        });
        let level = came.ground();
        // Head first, the way it went, or the way it faced.
        let way = if level.length() > 6.0 { level.normalized() } else { fore };
        let (side, _) = trig::sin_cos(feet.x * 0.7 + feet.y * 1.1);
        let over = vec3(-way.y, way.x, 0.0) * (TUMBLE.0 + TUMBLE.1 * level.length()) + (way * side * 0.6).at_height(side) * TWIST;
        let middle = (at[HIPS[0]] + at[HIPS[1]]) * 0.5;
        let was = at.map(|p| {
            // The feet have stopped and all over them comes on down: it folds up.
            let down = came.z * FOLDS * ((p.z - feet.z) / RUNNER.body.height).min(1.0);
            p - (level.at_height(down) + cross(over, p - middle)) * DT
        });
        Limp { at, was, stood: feet }
    }

    /// One who is thrown down at `feet`, and a step of it, for a run that is shown again.
    pub(crate) fn thrown(feet: Vec3, heading: f32, came: Vec3) -> Limp {
        Limp::new(feet, heading, came)
    }

    pub(crate) fn goes_on(&mut self, place: Place<'_>, gravity: f32) {
        self.step(place, gravity);
    }

    /// Between the hips.
    fn middle(&self) -> Vec3 {
        (self.at[HIPS[0]] + self.at[HIPS[1]]) * 0.5
    }

    fn fastest(&self) -> f32 {
        self.at.iter().zip(&self.was).map(|(at, was)| (*at - *was).length() / DT).fold(0.0, f32::max)
    }

    /// The way its chest faces.
    pub fn fore(&self) -> Vec3 {
        let across = self.at[SHOULDERS[1]] - self.at[SHOULDERS[0]] + self.at[HIPS[1]] - self.at[HIPS[0]];
        let up = self.at[SHOULDERS[0]] + self.at[SHOULDERS[1]] - self.at[HIPS[0]] - self.at[HIPS[1]];
        unit(cross(across, up))
    }

    fn step(&mut self, place: Place<'_>, gravity: f32) {
        let from = self.at;
        for (at, was) in self.at.iter_mut().zip(&mut self.was) {
            let mut by = (*at - *was) * AIR - vec3(0.0, 0.0, gravity * DT * DT);
            let far = by.length();
            if far > FASTEST {
                by = by * (FASTEST / far);
            }
            (*was, *at) = (*at, *at + by);
        }
        for round in 0..ROUNDS {
            for (a, b) in BONES {
                self.hold(a, b, (FALLING[a] - FALLING[b]).length(), true);
            }
            for (a, b, least) in APART {
                self.hold(a, b, least, false);
            }
            self.knees_ahead();
            for (k, from) in from.into_iter().enumerate() {
                self.meet(place, k, from, round + 1 == ROUNDS);
            }
        }
    }

    /// Brings two points to `length` of each other, or no nearer than it.
    fn hold(&mut self, a: usize, b: usize, length: f32, always: bool) {
        let way = self.at[b] - self.at[a];
        let far = way.length();
        if far < 1e-3 || !always && far >= length {
            return;
        }
        let by = way * ((far - length) / far * 0.5);
        self.at[a] = self.at[a] + by;
        self.at[b] = self.at[b] - by;
    }

    /// Knees bend one way.
    fn knees_ahead(&mut self) {
        let fore = self.fore();
        for side in 0..2 {
            let (hip, knee, foot) = (HIPS[side], KNEES[side], FEET[side]);
            let bent = (self.at[knee] - (self.at[hip] + self.at[foot]) * 0.5).dot(fore);
            if bent < 0.2 {
                let by = fore * ((0.2 - bent) * 0.3);
                self.at[knee] = self.at[knee] + by;
                self.at[foot] = self.at[foot] - by;
            }
        }
    }

    /// Keeps a point that was at `from` out of everything, and rubs it along what it touches.
    fn meet(&mut self, place: Place<'_>, k: usize, from: Vec3, rubs: bool) {
        let thick = THICK[k];
        let mut touched = None;
        // Through nothing, however fast.
        if let Some(hit) = place.solids.ray(from, self.at[k]) {
            let out = if hit.normal.dot(self.at[k] - from) > 0.0 { hit.normal * -1.0 } else { hit.normal };
            // Short of it by its own thickness, and never further back than it was.
            let back = (thick * 0.5).min((from - hit.at).dot(out).max(0.02));
            self.at[k] = hit.at + out * back;
            touched = Some(out);
        }
        let round = Body { radius: thick, height: thick * 2.0, lift: 0.0 };
        if let Some(push) = place.solids.push(&round, self.at[k] - vec3(0.0, 0.0, thick)) {
            let to = self.at[k] + push.way * push.depth;
            if place.solids.ray(self.at[k], to).is_none() {
                self.at[k] = to;
            }
            touched = Some(push.way);
        }
        if let Some(out) = touched {
            let by = self.at[k] - self.was[k];
            let into = by.dot(out);
            let along = by - out * into;
            self.was[k] = self.at[k] - along * if rubs { RUBS } else { 1.0 } - out * into.max(0.0);
        }
    }
}

/// What a landing is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Lands {
    Fine,
    Rolls,
    Falls,
}

impl Runner {
    /// How a landing at `into` units a second, straight into what is there, goes.
    pub(crate) fn lands(&self, moves: &Moves, into: f32, soft: bool) -> Lands {
        let fell = into * into / (2.0 * moves.gravity);
        let rolls = self.roll_kept > 0;
        match fell {
            _ if rolls && fell > moves.roll_from && (fell <= moves.fall_roll || soft) => Lands::Rolls,
            _ if soft || fell <= moves.fall_safe || moves.fall_safe <= 0.0 => Lands::Fine,
            _ => Lands::Falls,
        }
    }

    /// Whether the fall it is in is harder than feet take by themselves.
    pub fn falls_hard(&self, moves: &Moves) -> bool {
        let down = -self.vel.z;
        self.mode == Mode::Air && down > 0.0 && moves.fall_safe > 0.0 && down * down / (2.0 * moves.gravity) > moves.fall_safe
    }

    /// Whether it falls faster than a roll takes, over ground: from here on only a hold saves it.
    /// It is so once it has come that far and never before, since one who will fall that far
    /// may yet catch something.
    pub(crate) fn is_lost(&self, place: Place<'_>, moves: &Moves) -> bool {
        let down = -self.vel.z;
        if !matches!(self.mode, Mode::Air | Mode::Dive { .. }) || down <= 0.0 || moves.fall_safe <= 0.0 || down * down / (2.0 * moves.gravity) <= moves.fall_roll {
            return false;
        }
        // Water is soft from any height, and a raft on it is not.
        !(place.wet)(self.pos.ground()) || place.solids.floor(self.pos, 400.0).is_some_and(|hit| hit.at.z >= WATER)
    }

    /// Over the shoulder and on, the way it went, for one who has just come down.
    pub(crate) fn roll(&mut self, moves: &Moves, did: &mut Vec<Did>) {
        let now = self.vel.ground();
        let way = if now.length() > 4.0 { now.normalized() } else { Vec2::from_angle(self.heading) };
        let speed = now.length().max(moves.roll_speed);
        self.vel = (way * speed).at_height(0.0);
        self.heading = way.angle();
        self.mode = Mode::Roll { step: 0, steps: moves.roll_steps };
        self.roll_kept = 0;
        did.push(Did::Rolled);
    }

    pub(crate) fn on_roll(&mut self, place: Place<'_>, want: Want) {
        let Mode::Roll { step, steps } = self.mode else {
            return;
        };
        let step = step + 1;
        if step > steps {
            // Feet are under it, or there is no room for them yet.
            self.mode = if self.has_room(place) { Mode::Ground } else { Mode::Slide { step: 0, tilt: 0.0 } };
            return;
        }
        self.mode = Mode::Roll { step, steps };
        let now = self.vel.ground();
        let (mut way, speed) = (Vec2::from_angle(self.heading), now.length());
        if want.go != Vec2::ZERO && want.go.dot(way) > -0.5 {
            let turn = crate::runner::wrapped(want.go.angle() - way.angle());
            way = Vec2::from_angle(way.angle() + turn.clamp(-0.05, 0.05));
        }
        let room = self.has_room(place);
        if want.go == Vec2::ZERO {
            // No one who holds nothing is rolled off a roof.
            let ahead = (self.pos.ground() + way * 3.5).at_height(self.pos.z + 1.0);
            if place.solids.floor(ahead, 1.0 + RUNNER.body.lift * 2.0).is_none() {
                self.vel = Vec3::ZERO;
                return;
            }
        }
        self.vel = (way * speed).at_height(0.0);
        self.go_low(place, vec3(0.0, 0.0, 1.0), room);
    }

    /// Hands on the sill that feet just hit too hard, for one who faces its wall: there is
    /// no room to fall on.
    pub(crate) fn save_on_sill(&mut self, place: Place<'_>, moves: &Moves, want: Want, did: &mut Vec<Did>) -> bool {
        let way = if want.go == Vec2::ZERO { Vec2::from_angle(self.heading) } else { want.go.normalized() };
        for id in place.ledges.near(self.pos.ground(), SILL) {
            let ledge = place.ledges.get(id).expect("near gives ledges");
            if ledge.stand || !ledge.hang || -way.dot(ledge.out) < moves.catch_facing {
                continue;
            }
            let along = ledge.nearest(self.pos.ground());
            let p = ledge.at(along);
            if (p.z - self.pos.z).abs() < 1.0 && (p.ground() - self.pos.ground()).length() < SILL && self.hang_from(place, moves, id, along) {
                did.push(Did::Caught { ledge: id });
                return true;
            }
        }
        false
    }

    /// Goes limp where it came down with `came`.
    pub(crate) fn go_limp(&mut self, came: Vec3, did: &mut Vec<Did>) {
        self.limp = Some(Box::new(Limp::new(self.pos, self.heading, came)));
        self.mode = Mode::Down { step: 0 };
        self.vel = Vec3::ZERO;
        (self.roll_kept, self.drop_kept, self.jump_kept) = (0, 0, 0);
        did.push(Did::Fell);
    }

    /// Goes limp out of a dive that went `way`, down on its face. `stood` is where there is
    /// room to stand, if it comes to that.
    pub(crate) fn go_limp_flat(&mut self, place: Place<'_>, stood: Vec3, way: Vec2, did: &mut Vec<Did>) {
        let fore = if way.length() > 1.0 { way.normalized() } else { Vec2::from_angle(self.heading) };
        self.heading = fore.angle();
        let chest = self.pos + vec3(0.0, 0.0, (crate::dive::DIVE.lift + crate::dive::DIVE.height) * 0.5);
        let limp = Limp::flat(place, chest, fore, self.vel, stood);
        // Drawn on from where it was.
        self.moved_at_once(limp.middle() - vec3(0.0, 0.0, 7.0 - 5.5 * self.low));
        self.limp = Some(Box::new(limp));
        self.mode = Mode::Down { step: 0 };
        self.vel = Vec3::ZERO;
        (self.roll_kept, self.drop_kept, self.jump_kept) = (0, 0, 0);
        did.push(Did::Fell);
    }

    pub(crate) fn on_down(&mut self, place: Place<'_>, moves: &Moves, want: Want, did: &mut Vec<Did>) {
        let (Mode::Down { step }, Some(mut limp)) = (self.mode, self.limp.take()) else {
            self.mode = Mode::Air;
            return;
        };
        let step = step + 1;
        limp.step(place, moves.gravity);
        let middle = limp.middle();
        // Between the hips and the feet at first, and with the hips once it is down.
        let at = middle - vec3(0.0, 0.0, 7.0 - 5.5 * self.low);
        self.vel = (at - self.pos) * (1.0 / DT);
        self.pos = at;
        self.mode = Mode::Down { step };
        let asks = want.jump || want.go != Vec2::ZERO;
        let done = step >= moves.down_least && (asks || limp.fastest() < STILL) || step >= moves.down_most;
        let stands = if done { self.stand_by(place, &limp) } else { None };
        // In a slot with no room to stand: back to where feet were last.
        let lost = done && step >= moves.down_least + 24 && limp.fastest() < STILL || step >= LOST;
        if let Some(at) = stands.or_else(|| lost.then_some(limp.stood)) {
            self.moved_at_once(at);
            self.hold_on();
            self.footing = at.z;
            self.mode = Mode::Rise { step: 0, steps: moves.rise_steps };
            did.push(Did::GotUp);
        }
        self.limp = Some(limp);
    }

    /// Where one who lies there stands up: the nearest place with room and nothing between.
    fn stand_by(&self, place: Place<'_>, limp: &Limp) -> Option<Vec3> {
        const FAR: [f32; 6] = [0.0, 2.0, 4.0, 6.0, 9.0, 12.0];
        let middle = limp.middle();
        for far in FAR {
            for k in 0..if far == 0.0 { 1 } else { 12 } {
                let aside = Vec2::from_angle(std::f32::consts::TAU * k as f32 / 12.0) * far;
                let over = middle + aside.at_height(2.0);
                if far > 0.0 && place.solids.ray(middle, over).is_some() {
                    continue;
                }
                if let Some(floor) = place.solids.floor(over, 7.0)
                    && place.solids.fits(&RUNNER.body, floor.at)
                {
                    return Some(floor.at);
                }
            }
        }
        None
    }

    pub(crate) fn on_rise(&mut self) {
        let Mode::Rise { step, steps } = self.mode else {
            return;
        };
        let step = step + 1;
        self.mode = Mode::Rise { step, steps };
        if step >= steps {
            self.mode = Mode::Ground;
            self.off_ground = 0;
            self.limp = None;
        }
    }
}
