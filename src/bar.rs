//! Bars, found from the shape of things as ledges are, and how a runner swings on
//! one.
//!
//! A bar is two ledges back to back, no more than [`WIDEST`] apart, where what is
//! between them is thin and a body has room to hang under it and to swing a little
//! each way. A rail on posts, a pipe between two roofs, a scaffold pole and a beam
//! over a lane are all that, and none is marked. A wall is not, since it goes on
//! down, and a rung is not, since the wall behind it is in the way.
//!
//! A swing is a weight on a string: it is caught with the speed the runner came
//! with, grows while the stick is held the way it goes, and dies down when nothing
//! is held. Let go of, it is a leap along the way it was going.

use engine::prelude::*;

use crate::geom::{Solids, lerp};
use crate::ledge::{Hanger, Ledge, Ledges};
use crate::runner::{Did, Mode, Moves, Place, RUNNER, Runner, Want, rise};

/// The widest a bar is, and the thickest: what a hand goes round.
pub const WIDEST: f32 = 3.2;
/// A bar shorter than this holds no two hands.
const SHORTEST: f32 = 4.0;
/// The steepest one runs, height for length.
const STEEPEST: f32 = 0.3;
/// How far apart a bar is looked at.
const APART: f32 = 1.5;
/// How far each way there has to be room, in radians.
const ROOM: f32 = 0.6;
/// How far from the end of a bar the middle of the hands stops.
const HAND: f32 = 1.4;
/// A swing that goes less far than this either way, in radians, is hanging still.
const STILL: f32 = 0.22;
/// The steepest one leaves it, in radians, however late the press. Any steeper is no
/// further, and comes so high at the next bar of a row that hands climb on to it.
const STEEP: f32 = 0.8;

/// One bar to swing on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bar {
    /// Its ends, in the middle of its top.
    pub a: Vec3,
    pub b: Vec3,
    /// A way over it, level and of length 1.
    pub across: Vec2,
    pub length: f32,
    pub wide: f32,
    /// How far under the reach of straight arms the body is, so its head is clear of a
    /// thick one.
    pub low: f32,
    /// The ledges it is: the one whose way out is `across`, and the other.
    pub sides: [u32; 2],
}

impl Bar {
    pub fn at(&self, along: f32) -> Vec3 {
        lerp(self.a, self.b, along / self.length)
    }

    /// Where the feet are of one with hands `along` it who has swung `angle` toward
    /// `ahead`.
    pub fn feet(&self, hanger: &Hanger, along: f32, ahead: Vec2, angle: f32) -> Vec3 {
        feet(hanger, self.at(along) - vec3(0.0, 0.0, self.low), ahead, angle)
    }

    /// How far along it the place nearest to `p` is, seen from above, where two
    /// hands have a hold.
    pub fn nearest(&self, p: Vec2) -> f32 {
        let way = (self.b - self.a).ground();
        let share = (p - self.a.ground()).dot(way) / way.dot(way);
        self.within(share * self.length)
    }

    fn within(&self, along: f32) -> f32 {
        along.clamp(HAND.min(self.length * 0.5), (self.length - HAND).max(self.length * 0.5))
    }
}

/// Where the feet of an upright body are whose hands are at `p` and who has swung
/// `angle` toward `ahead`: the middle of the body is where the middle of the one
/// that leans is.
fn feet(hanger: &Hanger, p: Vec3, ahead: Vec2, angle: f32) -> Vec3 {
    let half = (hanger.body.lift + hanger.body.height) * 0.5;
    let arm = hanger.reach - half;
    let (sin, cos) = trig::sin_cos(angle);
    p + (ahead * (arm * sin)).at_height(-arm * cos - half)
}

/// Every bar among `ledges`, in the order of their first sides.
pub(crate) fn find(solids: &Solids, hanger: &Hanger, ledges: &Ledges) -> Vec<Bar> {
    let mut bars = Vec::new();
    for (id, one) in ledges.iter() {
        for other in ledges.near(one.at(one.length * 0.5).ground(), one.length * 0.5 + WIDEST) {
            // Each pair once.
            if other <= id {
                continue;
            }
            let two = ledges.get(other).expect("near gives ledges");
            if let Some(bar) = pair(solids, hanger, [(id, one), (other, two)]) {
                bars.push(bar);
            }
        }
    }
    bars
}

/// The bar two ledges are, if they are one.
fn pair(solids: &Solids, hanger: &Hanger, [(id, one), (other, two)]: [(u32, &Ledge); 2]) -> Option<Bar> {
    if one.out.dot(two.out) > -0.99 {
        return None;
    }
    let wide = (one.a - two.b).ground().dot(one.out);
    if !(0.2..=WIDEST).contains(&wide) {
        return None;
    }
    let way = (one.b - one.a) * (1.0 / one.length);
    if way.z.abs() > STEEPEST {
        return None;
    }
    // The part of the one the other is beside, and at one height.
    let along = |p: Vec3| (p.ground() - one.a.ground()).dot(one.along()) * one.length / (one.b - one.a).ground().length();
    // A hair in from the ends, where a ray may go either side.
    let (from, to) = (along(two.b).max(0.0) + 0.1, along(two.a).min(one.length) - 0.1);
    if to - from < SHORTEST || (one.at(from).z - two.at(two.nearest(one.at(from).ground())).z).abs() > 0.4 {
        return None;
    }
    let middle = |s: f32| one.at(s) - (one.out * (wide * 0.5)).at_height(0.0);
    // Thin: from under it something is met just under its top.
    let thick = |s: f32| {
        let p = middle(s);
        let hit = solids.ray(p - vec3(0.0, 0.0, WIDEST + 1.5), p)?;
        Some(p.z - hit.at.z).filter(|thick| *thick < WIDEST)
    };
    let head = hanger.reach - hanger.body.height;
    let swings = |s: f32, low: f32| {
        let p = middle(s) - vec3(0.0, 0.0, low);
        (-3..=3).all(|k| solids.fits(&hanger.body, feet(hanger, p, one.out, ROOM * k as f32 / 3.0)))
    };
    // As low as clears a head that swings by it, looked for where it is freest.
    let least = (thick((from + to) * 0.5).unwrap_or(0.0) + 0.1 - head).max(0.0);
    let low = (0..4).map(|k| least + 0.3 * k as f32)
        .find(|low| [0.5, 0.3, 0.7].into_iter().any(|share| swings(from + (to - from) * share, *low)))?;
    let hangs = |s: f32| thick(s).is_some_and(|thick| thick <= head + low) && swings(s, low);
    // The longest stretch of it with room.
    let count = ((to - from) / APART).ceil().max(1.0) as usize;
    let place = |k: usize| from + (to - from) * k as f32 / count as f32;
    let (mut best, mut began): (Option<(usize, usize)>, Option<usize>) = (None, None);
    for k in 0..=count {
        if !hangs(place(k)) {
            began = None;
            continue;
        }
        let first = *began.get_or_insert(k);
        if best.is_none_or(|(a, b)| k - first > b - a) {
            best = Some((first, k));
        }
    }
    let (first, last) = best?;
    let (a, b) = (middle(place(first)), middle(place(last)));
    let length = (b - a).length();
    (length >= SHORTEST).then_some(Bar { a, b, across: one.out, length, wide, low, sides: [id, other] })
}

impl Runner {
    /// Takes hold of the bar that ledge `id` is a side of, with the speed it comes
    /// with. Not where the hands would be past its end, or the body in something.
    pub(crate) fn take_bar(&mut self, place: Place<'_>, moves: &Moves, id: u32, going: Vec2) -> bool {
        let Some(ledge) = place.ledges.get(id) else {
            return false;
        };
        let Some((number, bar)) = ledge.bar.and_then(|number| Some((number, place.ledges.bar(number)?))) else {
            return false;
        };
        let along = bar.nearest(self.pos.ground());
        let p = bar.at(along);
        let aside = (self.pos - p).ground().dot(bar.across.perpendicular()).abs();
        if aside > moves.catch_side {
            return false;
        }
        // Over the side they come from, to the other.
        let ahead = -ledge.out;
        let side = if ahead.dot(bar.across) > 0.0 { 1.0 } else { -1.0 };
        let half = (RUNNER.body.lift + RUNNER.body.height) * 0.5;
        let from = trig::atan2((self.pos - p).ground().dot(ahead), (p.z - self.pos.z - half).max(1.0));
        let from = from.clamp(-1.0, 1.0);
        for angle in [from, from * 0.5, 0.0] {
            let at = bar.feet(&RUNNER, along, ahead, angle);
            if !place.solids.fits(&RUNNER.body, at) {
                continue;
            }
            let speed = going.dot(ahead);
            let speed = speed.clamp(-most(moves, angle), most(moves, angle));
            self.moved_at_once(at);
            self.hold_on();
            self.heading = ahead.angle();
            self.footing = p.z - RUNNER.reach - bar.low;
            self.mode = Mode::Swing { bar: number, along, side, angle, speed };
            return true;
        }
        false
    }

    pub(crate) fn swing(&mut self, place: Place<'_>, moves: &Moves, want: Want, pressed_drop: bool, did: &mut Vec<Did>) {
        let Mode::Swing { bar: number, along, side, angle, speed } = self.mode else {
            return;
        };
        let Some(bar) = place.ledges.bar(number) else {
            // A bar of another city, from an old save say.
            self.mode = Mode::Air;
            return;
        };
        let ahead = bar.across * side;
        let p = bar.at(along);
        if pressed_drop {
            self.let_go(moves);
            self.vel = tangent(ahead, angle) * speed;
            self.below = Some(p.z - 1.0);
            did.push(Did::Dropped);
            return;
        }
        let push = want.go.dot(ahead);
        let leans = if push.abs() > 0.5 { push.signum() } else { 0.0 };
        // The fastest this swing gets, at its lowest.
        let (_, cos) = trig::sin_cos(angle);
        let lowest = (speed * speed + 2.0 * moves.swing_gravity * moves.swing_length * (1.0 - cos)).sqrt();
        let (_, still) = trig::sin_cos(STILL);
        let swings = lowest > (2.0 * moves.swing_gravity * moves.swing_length * (1.0 - still)).sqrt();
        if self.jump_kept > 0 {
            if !swings {
                self.jump_kept = 0;
                // Hanging still it is a ledge: up on it, or a hop.
                let id = bar.sides[usize::from(side > 0.0)];
                let over = place.ledges.get(id).map(|ledge| ledge.nearest(p.ground()));
                if over.is_some_and(|over| self.climb(place, moves, id, over)) {
                    did.push(Did::Climbed { ledge: id });
                } else {
                    self.let_go(moves);
                    self.vel = vec3(0.0, 0.0, rise(moves.hop_height, moves.gravity));
                    did.push(Did::Hopped);
                }
                return;
            }
            // With the stick, or the way it swings. Against the stick the press
            // waits for the swing to come round: it never throws them back.
            let way = if leans == 0.0 { if speed < 0.0 { -1.0 } else { 1.0 } } else { leans };
            if speed * way > -0.35 * lowest {
                self.jump_kept = 0;
                self.let_go(moves);
                // Never down, and at the end of a swing as good as half way to it.
                let up = (angle * way).clamp(0.1, STEEP);
                let fast = (speed * way).max(lowest * 0.6) + moves.swing_kick;
                self.vel = tangent(ahead * way, up) * fast;
                self.heading = (ahead * way).angle();
                did.push(Did::Flew);
                return;
            }
        }
        let (sin, _) = trig::sin_cos(angle);
        let mut next = speed - moves.swing_gravity * sin * DT;
        if leans == 0.0 {
            next *= moves.swing_rest;
        } else if next * leans > -2.0 {
            next += moves.swing_pump * leans * DT;
        }
        // Out, never past the furthest. Back in, gravity alone says.
        if next * angle > 0.0 {
            let limit = most(moves, angle);
            next = next.clamp(-limit, limit);
        }
        let turned = angle + next / moves.swing_length * DT;
        let at = bar.feet(&RUNNER, along, ahead, turned);
        let (mut angle, mut speed) = (angle, -next * 0.3);
        if place.solids.fits(&RUNNER.body, at) {
            (angle, speed) = (turned, next);
            self.pos = at;
        }
        if leans == 0.0 && speed.abs() < 0.2 && angle.abs() < 0.01 {
            (angle, speed) = (0.0, 0.0);
            self.pos = bar.feet(&RUNNER, along, ahead, 0.0);
        }
        // Hand over hand to a side.
        let mut along = along;
        let aside = want.go.dot((bar.b - bar.a).ground().normalized());
        if aside.abs() > 0.7 {
            let next = bar.within(along + moves.along_speed * DT * aside.signum());
            let at = bar.feet(&RUNNER, next, ahead, angle);
            if place.solids.fits(&RUNNER.body, at) {
                self.stride = crate::runner::wrapped(self.stride + (next - along).abs() * 0.8);
                (along, self.pos) = (next, at);
            }
        }
        self.vel = Vec3::ZERO;
        self.mode = Mode::Swing { bar: number, along, side, angle, speed };
    }
}

/// The way one who swings toward `ahead` goes at `angle`.
fn tangent(ahead: Vec2, angle: f32) -> Vec3 {
    let (sin, cos) = trig::sin_cos(angle);
    (ahead * cos).at_height(sin)
}

/// The most speed a swing has at `angle`, so that it never goes over the bar.
fn most(moves: &Moves, angle: f32) -> f32 {
    let ((_, now), (_, end)) = (trig::sin_cos(angle), trig::sin_cos(moves.swing_most));
    (2.0 * moves.swing_gravity * moves.swing_length * (now - end)).max(0.0).sqrt()
}
