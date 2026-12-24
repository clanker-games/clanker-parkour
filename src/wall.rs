//! Feet on a wall: up it, and along it.
//!
//! Only with jump held, and never on a tap, so that a jump beside a wall stays a
//! jump. The run it comes with says which: square at the wall it goes up, and
//! askew it goes along. Up always ends as high over where the runner last stood,
//! and hands go for what is there; along goes on for as long as `wall_steps` or
//! the wall, and sinks as it goes. A new press of jump kicks off it at any time.
//! The same wall is not run on twice before something is stood on or held, and no
//! kick goes higher than `wall_most` over where that was, so a lane between two
//! walls is run from side to side for ever and is no way up.

use engine::prelude::*;

use crate::geom::Solids;
use crate::runner::{Did, Mode, Moves, Place, Runner, Want, rise, wrapped};

/// How high over the feet a wall is looked for: a knee's and a chest's.
const LOOKS: [f32; 2] = [5.0, 10.8];
/// How far the body's middle is from a wall it runs on, and how far off one it is
/// found.
const HOLD: f32 = 2.5;
const FIND: f32 = 3.9;
/// The most a wall leans, as the share of its normal that is up or down.
const LEAN: f32 = 0.26;
/// How square a run is at a wall that is run up, and not along: 46 degrees.
const SQUARE: f32 = 0.72;
/// Steps after a kick in which hands leave the wall it was off alone.
pub(crate) const KICKED: u32 = 14;

/// The wall `toward` which there is one within `far` of a body at `feet`: the way
/// out of it, and how far it is.
fn wall_at(solids: &Solids, feet: Vec3, toward: Vec2, far: f32) -> Option<(Vec2, f32)> {
    let mut found: Option<(Vec2, f32)> = None;
    for up in LOOKS {
        let from = feet + vec3(0.0, 0.0, up);
        let hit = solids.ray(from, from + (toward * far).at_height(0.0))?;
        if hit.normal.z.abs() > LEAN {
            return None;
        }
        let out = hit.normal.ground().normalized();
        let out = if out.dot(toward) > 0.0 { -out } else { out };
        let away = hit.share * far * -out.dot(toward);
        found = Some(match found {
            None => (out, away),
            Some((one, _)) if one.dot(out) < 0.9 => return None,
            Some((one, least)) => (one, least.min(away)),
        });
    }
    found
}

/// The way along a wall whose way out is `out`, to the right of one who faces it
/// for a `side` of 1.
fn along(out: Vec2, side: f32) -> Vec2 {
    out.perpendicular() * -side
}

impl Runner {
    /// Puts feet on a wall that is there, for one who holds jump and comes at it
    /// fast enough. `came` is how fast it went up or down.
    pub(crate) fn take_wall(
        &mut self, place: Place<'_>, moves: &Moves, want: Want, going: Vec2, came: f32, did: &mut Vec<Did>,
    ) {
        let speed = going.length();
        if self.jump_for < moves.wall_hold.max(1) || want.drop || want.go.length() < 0.5 || speed < moves.wall_speed {
            return;
        }
        let way = going * (1.0 / speed);
        let side = way.perpendicular();
        const S: f32 = std::f32::consts::FRAC_1_SQRT_2;
        let mut best: Option<(Vec2, f32)> = None;
        for toward in [way, (way + side) * S, (way - side) * S, side, -side] {
            if let Some((out, away)) = wall_at(place.solids, self.pos, toward, FIND)
                && best.is_none_or(|(_, least)| away < least - 1e-3)
            {
                best = Some((out, away));
            }
        }
        let Some((out, away)) = best else {
            return;
        };
        let square = -way.dot(out);
        if square < -0.1 || self.ran.is_some_and(|ran| ran.dot(out) > 0.7) {
            return;
        }
        let beside = |by: Vec2| {
            wall_at(place.solids, self.pos + by.at_height(0.0), -out, FIND).is_some_and(|(two, _)| two.dot(out) > 0.8)
        };
        let up = square > SQUARE;
        let mut goes = 0.0;
        if up {
            // Never more than from the ground, for one who came from higher up. One who comes
            // down gets it for as long as feet are over where they left from: lower than that,
            // a wall would save a jump that was too short.
            let left = (self.footing + moves.wall_up - self.pos.z).min(moves.wall_up);
            let right = along(out, 1.0) * 1.6;
            if came < -12.0 && self.pos.z < self.footing + 1.0 || left < 3.0 || want.go.dot(out) > -0.5 || !beside(right) || !beside(-right) {
                return;
            }
            self.vel = vec3(0.0, 0.0, rise(left, moves.gravity));
        } else {
            goes = if way.dot(along(out, 1.0)) >= 0.0 { 1.0 } else { -1.0 };
            let on = along(out, goes);
            if came < -moves.wall_fall || want.go.dot(on) < 0.3 || speed * way.dot(on) < moves.wall_speed * 0.8 || !beside(on * 5.0) {
                return;
            }
            // It turns along the wall and keeps its speed, and half a fall's: a wall is no
            // way to save a jump that was much too short.
            self.vel = (on * speed).at_height(if came < 0.0 { came * 0.5 } else { came.min(moves.wall_rise) });
        }
        self.pos = self.pos + (out * (HOLD - away).clamp(-1.4, 1.4)).at_height(0.0);
        self.clear(place, false);
        self.mode = Mode::Wall { out, side: goes, step: 0 };
        (self.ran, self.wall) = (Some(out), None);
        (self.jump_kept, self.caught_up) = (0, 0);
        self.off_ground = moves.jump_late + 1;
        did.push(Did::WallRan { up });
    }

    pub(crate) fn on_wall(&mut self, place: Place<'_>, moves: &Moves, want: Want, pressed_drop: bool, did: &mut Vec<Did>) {
        let Mode::Wall { out, side, step } = self.mode else {
            return;
        };
        let step = step + 1;
        let up = side == 0.0;
        if self.jump_kept > 0 {
            self.kick(moves, want, out, side, did);
            return;
        }
        if pressed_drop {
            self.let_go(moves);
            did.push(Did::Dropped);
            return;
        }
        let on = along(out, side);
        let away = want.go.dot(out);
        if away > 0.6 || !up && (want.go == Vec2::ZERO || want.go.dot(on) < -0.3) {
            self.off_wall(moves, out);
            return;
        }
        if !up && away < -0.7 {
            // Turned at the wall: hands, where there is something for them.
            self.catch(place, moves, want, did);
            if !matches!(self.mode, Mode::Wall { .. }) {
                return;
            }
        }
        let from = self.pos;
        let falls = if up { 1.0 } else { moves.wall_gravity };
        self.vel.z -= moves.gravity * falls * DT;
        self.pos = self.pos + self.vel * DT;
        self.stride = wrapped(self.stride + self.vel.length() * DT * 0.26);
        self.face(if up { -out } else { on }, 0.3);
        let Some((next, off)) = wall_at(place.solids, self.pos, -out, HOLD + 2.4).filter(|(next, _)| next.dot(out) > 0.8) else {
            // Over its top, or past its end.
            self.clear(place, false);
            self.off_wall(moves, out);
            return;
        };
        self.pos = self.pos + (next * (HOLD - off).clamp(-0.6, 0.6)).at_height(0.0);
        let meant = self.vel;
        self.clear(place, false);
        let moved = self.pos - from;
        if up {
            // Under something, or as high as it goes.
            if moved.z < self.vel.z * DT * 0.4 || self.vel.z <= moves.catch_rise {
                self.off_wall(moves, next);
                return;
            }
        } else {
            if self.vel.z <= 0.0 && self.land(place, moves, want, from.z, self.vel, did) {
                return;
            }
            // The end of a sill, say, that the head or a shoulder runs into: hands go
            // for it.
            let speed = self.vel.ground().length();
            if (meant - self.vel).length() > 8.0 || moved.ground().dot(on) < speed * DT * 0.5 || step >= moves.wall_steps {
                self.off_wall(moves, next);
                return;
            }
            let fast = speed.max(moves.wall_speed);
            self.vel = (along(next, side) * fast).at_height(self.vel.z);
        }
        self.mode = Mode::Wall { out: next, side, step };
    }

    /// Feet leave the wall, and hands reach for it.
    fn off_wall(&mut self, moves: &Moves, out: Vec2) {
        let vel = self.vel;
        self.let_go(moves);
        self.vel = vel.ground().at_height(vel.z.min(moves.catch_rise));
        (self.wall, self.ran) = (Some(-out), Some(out));
        self.wall_late = moves.jump_late + 1;
    }

    /// Jumps off the wall whose way out is `out`: away from it, and on along it.
    pub(crate) fn kick(&mut self, moves: &Moves, want: Want, out: Vec2, side: f32, did: &mut Vec<Did>) {
        let speed = self.vel.ground().length();
        let flat = if side == 0.0 {
            // Up it: straight off, or to a side the stick is at.
            let right = along(out, 1.0);
            let aside = want.go.dot(right);
            let way = if aside.abs() > 0.7 { (out + right * aside.signum()).normalized() } else { out };
            way * moves.wall_kick
        } else {
            let on = along(out, side) * speed + out * (moves.wall_kick * 0.75);
            let most = speed.max(moves.run_speed) * 1.15;
            if on.length() > most { on.normalized() * most } else { on }
        };
        let high = moves.wall_kick_height.min(self.footing + moves.wall_most - self.pos.z);
        self.let_go(moves);
        self.vel = flat.at_height(rise(high.max(1.0), moves.gravity));
        self.heading = flat.angle();
        self.jump_kept = 0;
        (self.wall, self.ran, self.kicked, self.wall_late) = (None, Some(out), KICKED, 0);
        did.push(Did::Kicked);
    }
}
