//! Head first through what a jump does not fit through: a window, a slot, the gap
//! between two rails.
//!
//! A fresh press of sprint in the air lays the body out flat along the way it goes, and
//! what it has to fit through is then a ball [`DIVE`] and not a body that stands. It is
//! meant: hands hold nothing and feet find no wall until it is over, it hardly turns, and
//! it wants a roll to come out of, the same press of drop as after a far fall. With none
//! the runner lands on their face. It gets no one further than the jump it is made from,
//! since what lies flat has further to go down and is sent down for it.
//!
//! What it meets a little off the middle of a gap it is led round. What it meets square on
//! throws it down. One who comes down where there is no room to roll lies on their front
//! and goes on out of there on their elbows, `Mode::Crawl`, so no gap holds anyone.

use engine::prelude::*;

use crate::geom::Body;
use crate::runner::{Did, Mode, Moves, Place, RUNNER, Runner, Want, wrapped};
use crate::slide::LOW;

/// The body of one who dives: as wide as any, and no higher. `pos` is under its belly.
pub const DIVE: Body = Body { radius: 2.4, height: 5.2, lift: 0.4 };
/// And of one on their front on the ground, who gets on through whatever a dive went into.
pub const FLAT: Body = Body { radius: 2.0, height: 4.8, lift: 0.8 };

/// How far up `pos` goes as feet come up behind: the middle of the body stays where it is.
pub const LIFTS: f32 = 5.2;
/// With the ground nearer than this many steps, a press is one for the sprint that comes.
const SOON: f32 = 12.0;
/// The furthest it goes between two looks at what is there.
const LOOKS: f32 = 1.2;
/// How far past an edge ahead it is looked at whether the way round it is free.
const PAST: f32 = 4.0;
/// How far on one who goes out of a hole in a wall is put to have room for all of them.
const OUT: f32 = 6.0;
/// How much of its speed square into something is a crash.
const CRASH: f32 = 0.55;
/// Steps within how far of one place before it is no dive any more.
const HELD: u32 = 16;
const SHAKES: f32 = 3.0;
/// How far on the floor has to go for one to come down on it: less is a sill.
const SILL: f32 = 6.0;
/// How far one who holds nothing turns where it is stopped, in radians.
const TURNS: f32 = 2.4;
/// How fast one goes on who was stopped where there is no room to go limp.
const STILL_ON: f32 = 8.0;

impl Runner {
    /// Starts a dive, for one in the air who just pressed for it.
    pub(crate) fn dive(&mut self, place: Place<'_>, moves: &Moves, want: Want, did: &mut Vec<Did>) -> bool {
        // Up along a wall hands are at it, and right off the ground both buttons were meant
        // for the ground.
        if self.wall.is_some() || self.off_ground <= moves.jump_late + 1 + moves.dive_after {
            return false;
        }
        let down = -self.vel.z;
        let falls = (down + 0.5 * moves.gravity * SOON * DT) * SOON * DT;
        if down > 0.0 && place.solids.floor(self.pos + vec3(0.0, 0.0, 1.0), 1.0 + falls).is_some() {
            return false;
        }
        let now = self.vel.ground();
        let way = if now.length() > 4.0 {
            now.normalized()
        } else if want.go == Vec2::ZERO {
            Vec2::from_angle(self.heading)
        } else {
            want.go.normalized()
        };
        let from = self.pos;
        self.vel = (way * now.length().max(moves.dive_speed)).at_height(self.vel.z - moves.dive_down);
        self.heading = way.angle();
        self.moved_at_once(from + vec3(0.0, 0.0, LIFTS));
        self.mode = Mode::Dive { step: 0, from, near: self.pos, held: 0 };
        (self.jump_kept, self.drop_kept, self.roll_kept, self.roll_wait) = (0, 0, 0, 0);
        (self.wall_late, self.kicked, self.under_kept) = (0, 0, 0);
        did.push(Did::Dived);
        true
    }

    pub(crate) fn on_dive(&mut self, place: Place<'_>, moves: &Moves, want: Want, did: &mut Vec<Did>) {
        let Mode::Dive { step, from, near, held } = self.mode else {
            return;
        };
        let now = self.vel.ground();
        let fast = now.length();
        if want.go != Vec2::ZERO && fast > 1.0 && want.go.dot(now) > -0.5 * fast {
            let most = moves.dive_turn * DT;
            let way = Vec2::from_angle(now.angle() + wrapped(want.go.angle() - now.angle()).clamp(-most, most));
            self.vel = (way * fast).at_height(self.vel.z);
        }
        self.vel.z = (self.vel.z - moves.gravity * DT).max(-moves.fall_most);
        self.face(self.vel.ground(), 0.3);
        self.mode = Mode::Dive { step: step + 1, from, near, held };
        let looks = (self.vel.length() * DT / LOOKS).ceil().max(1.0);
        for _ in 0..looks as u32 {
            let came = self.vel;
            let was = self.pos;
            self.pos = self.pos + self.vel * (DT / looks);
            if came.z <= 0.0
                && let Some(z) = self.ground(place, self.pos, (was.z - self.pos.z).max(0.0) + 0.9, 0.0)
            {
                if self.skims(place, moves, z, came) {
                    continue;
                }
                self.end_dive(place, moves, z, came, did);
                return;
            }
            self.clear(place, false);
            let (before, left) = (came.ground().length(), self.vel.ground().length());
            if left >= before - 0.01 {
                continue;
            }
            // It met something. A little off the middle of a gap it is led in, with all
            // its speed.
            self.vel = came;
            if self.led_round(place, moves, was) {
                continue;
            }
            if left > before * CRASH {
                // Askew along it.
                let along = (self.pos - was).ground();
                let way = if along.length() > 0.05 { along.normalized() } else { came.ground().normalized() };
                self.vel = (way * left).at_height(came.z);
                continue;
            }
            self.vel = (came.ground() * -0.18).at_height(came.z.min(0.0));
            self.throw_down(place, came.ground(), did);
            return;
        }
        // In a crack that holds it and has no floor.
        let (near, held) = if (self.pos - near).length() < SHAKES { (near, held + 1) } else { (self.pos, 0) };
        self.mode = Mode::Dive { step: step + 1, from, near, held };
        if held >= HELD {
            if self.has_room(place) {
                self.mode = Mode::Air;
                self.off_ground = moves.jump_late + 1;
            } else {
                let way = self.vel.ground();
                self.throw_down(place, way, did);
            }
        }
    }

    /// On over what is at `z` under the belly with next to nothing lost, and still in the
    /// dive: a sill that ends just ahead, or the floor of what is too low to roll in.
    fn skims(&mut self, place: Place<'_>, moves: &Moves, z: f32, came: Vec3) -> bool {
        let fast = came.ground().length() - moves.slide_ease * LOOKS / came.length().max(LOOKS / DT);
        let hard = moves.fall_safe > 0.0 && came.z * came.z > 2.0 * moves.gravity * moves.fall_safe;
        if hard || fast < moves.dive_speed * 0.7 {
            return false;
        }
        let way = came.ground().normalized();
        let there = self.pos.ground().at_height(z);
        let ends = place.solids.floor(there + (way * SILL).at_height(1.0), 2.5).is_none();
        if !ends && place.solids.fits(&LOW, there) {
            return false;
        }
        self.pos.z = z;
        self.footing = z;
        self.vel = (way * fast).at_height(0.0);
        self.clear(place, true);
        true
    }

    /// Goes from `was`, a little up, down or aside, past the edge in the way, if there is a
    /// gap that near.
    fn led_round(&mut self, place: Place<'_>, moves: &Moves, was: Vec3) -> bool {
        let way = self.vel.ground().normalized();
        let side = way.perpendicular().at_height(0.0);
        let up = vec3(0.0, 0.0, 1.0);
        const PARTS: u32 = 5;
        for part in 1..=PARTS {
            let by = moves.dive_nudge * part as f32 / PARTS as f32;
            for toward in [up, up * -1.0, side, side * -1.0] {
                let at = was + toward * by;
                let free = (0..=4).all(|k| place.solids.fits(&DIVE, at + (way * (PAST * k as f32 / 4.0)).at_height(0.0)));
                if free {
                    self.moved_at_once(at);
                    if toward.z > 0.0 {
                        self.vel.z = self.vel.z.max(-20.0);
                    }
                    return true;
                }
            }
        }
        false
    }

    /// On what is at `z` under it, with `came` as its speed: a roll, or not.
    fn end_dive(&mut self, place: Place<'_>, moves: &Moves, z: f32, came: Vec3, did: &mut Vec<Did>) {
        let rolls = self.roll_kept > 0;
        self.pos.z = z;
        self.vel = came.ground().at_height(0.0);
        (self.off_ground, self.footing) = (0, z);
        self.mode = Mode::Crawl { step: 0 };
        self.clear(place, true);
        did.push(Did::Landed { speed: -came.z });
        let fell = came.z * came.z / (2.0 * moves.gravity);
        let soft = z < crate::runner::WATER && (place.wet)(self.pos.ground());
        let Some(at) = self.near_by(place) else {
            // No room but to lie there, and on.
            return;
        };
        self.moved_at_once(at);
        if soft && self.has_room(place) {
            self.mode = Mode::Ground;
        } else if rolls && (soft || fell <= moves.fall_roll || moves.fall_safe <= 0.0) {
            self.roll(moves, did);
        } else if !self.has_room(place) {
            self.mode = Mode::Slide { step: 0, tilt: 0.0 };
        } else {
            self.throw_down(place, came.ground(), did);
        }
    }

    /// Goes limp out of a dive that went `way`.
    fn throw_down(&mut self, place: Place<'_>, way: Vec2, did: &mut Vec<Did>) {
        let from = match self.mode {
            Mode::Dive { from, .. } if !self.has_room(place) => from,
            _ => self.pos,
        };
        if !place.solids.fits(&RUNNER.body, from) {
            // Nowhere to get up: it falls on, another way.
            self.heading = wrapped(self.heading + TURNS);
            self.vel = (Vec2::from_angle(self.heading) * STILL_ON).at_height(self.vel.z);
            self.mode = Mode::Dive { step: 0, from, near: self.pos, held: 0 };
            return;
        }
        self.go_limp_flat(place, from, way, did);
    }

    /// On one's front, in what is too low for anything else, and out of it.
    pub(crate) fn on_crawl(&mut self, place: Place<'_>, moves: &Moves, want: Want) {
        let Mode::Crawl { step } = self.mode else {
            return;
        };
        if let Some(at) = self.near_by(place) {
            // Up as far as there is room for.
            self.moved_at_once(at);
            self.mode = if self.has_room(place) { Mode::Ground } else { Mode::Slide { step: 0, tilt: 0.0 } };
            return;
        }
        self.mode = Mode::Crawl { step: step.saturating_add(1) };
        let now = self.vel.ground();
        let fast = now.length() - moves.slide_ease * DT;
        let slow = moves.slide_crawl * 0.8;
        self.vel = if fast > slow {
            now.normalized() * fast
        } else if want.go == Vec2::ZERO {
            Vec2::from_angle(self.heading) * slow
        } else {
            want.go * slow
        }
        .at_height(0.0);
        let from = self.pos.ground();
        self.go_low(place, vec3(0.0, 0.0, 1.0), false);
        let stopped = matches!(self.mode, Mode::Crawl { .. }) && (self.pos.ground() - from).length() < slow * DT * 0.4;
        if stopped && (want.go == Vec2::ZERO || fast > slow) {
            self.vel = Vec3::ZERO;
            self.heading = wrapped(self.heading + TURNS);
        }
    }

    /// Where there is room to be up on one's knees: here, or a little off the wall one lies
    /// along.
    fn near_by(&self, place: Place<'_>) -> Option<Vec3> {
        if place.solids.fits(&LOW, self.pos) {
            return Some(self.pos);
        }
        (0..8).map(|k| self.pos + (Vec2::from_angle(std::f32::consts::FRAC_PI_4 * k as f32) * 0.9).at_height(0.0))
            .find(|at| place.solids.fits(&LOW, *at) && place.solids.floor(*at + vec3(0.0, 0.0, 0.5), 1.0).is_some())
    }

    /// Out of a hole in a wall whose floor ends here, to where there is room for a whole body
    /// beside it, `way` on from it.
    pub(crate) fn out_of_hole(&mut self, place: Place<'_>, way: Vec2) -> bool {
        let body = *self.body();
        let mut far = 0.0;
        while far < OUT {
            far += 0.5;
            let at = self.pos + (way * far).at_height(0.0);
            if !place.solids.fits(&body, at) {
                break;
            }
            if place.solids.fits(&RUNNER.body, at) {
                self.moved_at_once(at);
                self.mode = Mode::Air;
                self.off_ground = 1;
                return true;
            }
        }
        // Or none for that anywhere near: down head first, as far as there is room to fall.
        let free = [0.0, 1.0, 2.0].into_iter().all(|far| place.solids.fits(&DIVE, self.pos + (way * far).at_height(0.0)));
        if free {
            self.mode = Mode::Dive { step: 0, from: self.pos, near: self.pos, held: 0 };
            self.vel = self.vel.ground().at_height(0.0);
        }
        free
    }
}
