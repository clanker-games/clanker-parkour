//! Feet first through the gap under a bar, with hands on it: an underbar.
//!
//! Drop, pressed in the air by one who comes at a bar, is the way under it, as it is the
//! way under anything along the ground. Hands take the bar, legs go on ahead through what is
//! below it, over a wall or another rail say, and let go once the head is through.
//!
//! Which bars those are is asked as it is pressed, of the ledges that are there: what a hand
//! goes round, with a gap under it as high as a body that lies flat. So a rail much too low
//! to swing on is one, and none is marked. All of the way is looked at before it begins,
//! with a place to stand or fall free at its end, or it does not begin.

use engine::prelude::*;

use crate::bar::WIDEST;
use crate::geom::Body;
use crate::runner::{Did, Mode, Moves, Place, RUNNER, Runner, Want};

/// The body of one who goes under: a ball round the middle of the one who stands.
pub const MID: Body = Body { radius: 2.4, height: 10.4, lift: 5.6 };
/// How high its middle is.
pub const MIDDLE: f32 = 8.0;

/// The least and the most an edge is ahead for hands that take it.
const AHEAD: (f32, f32) = (0.6, 10.0);
/// And over the feet, the least.
const OVER: f32 = 5.0;
/// How far back it may begin from where one is, the least that does.
const BACK: [f32; 3] = [0.0, 1.0, 2.0];
/// How far past the bar hands let go: the head is through then.
const PAST: f32 = 8.5;
/// How squarely it is come at.
const SQUARE: f32 = 0.6;
/// The steepest a bar runs, height for length.
const STEEPEST: f32 = 0.3;

/// Where the middle of one who goes under is, `gone` units on: down to `low` by the bar at
/// `edge`, `wide` with it, and a little up behind it.
fn height(from: f32, low: f32, edge: f32, wide: f32, end: f32, gone: f32) -> f32 {
    let near = (edge - 1.0).max(edge * 0.6);
    let clear = edge + wide + MID.radius;
    let smooth = |x: f32| {
        let x = x.clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    };
    if gone < near {
        from + (low - from) * smooth(gone / near)
    } else if gone < clear {
        low
    } else {
        low + 1.2 * smooth((gone - clear) / (end - clear))
    }
}

impl Runner {
    /// Takes the nearest bar ahead that there is a way under, if there is one.
    pub(crate) fn under(&mut self, place: Place<'_>, moves: &Moves, want: Want, going: Vec2, did: &mut Vec<Did>) -> bool {
        let speed = going.length();
        if speed < moves.under_speed {
            return false;
        }
        let way = going * (1.0 / speed);
        if want.go.dot(way) < -0.3 {
            return false;
        }
        let here = self.pos.ground();
        let mut best: Option<(f32, f32, f32, f32)> = None;
        for id in place.ledges.near(here, AHEAD.1) {
            let ledge = place.ledges.get(id).expect("near gives ledges");
            let facing = -way.dot(ledge.out);
            let run = ledge.b - ledge.a;
            if facing < SQUARE || run.z.abs() > STEEPEST * ledge.length {
                continue;
            }
            let edge = (here - ledge.a.ground()).dot(ledge.out) / facing;
            let along = (here + way * edge - ledge.a.ground()).dot(ledge.along());
            let level = run.ground().length();
            if edge < AHEAD.0 || edge > AHEAD.1 || along < 0.0 || along > level || best.is_some_and(|(least, ..)| edge >= least) {
                continue;
            }
            let p = ledge.at(along / level * ledge.length);
            let over = p.z - self.pos.z;
            if over < OVER || over > RUNNER.reach + moves.catch_over {
                continue;
            }
            // Thin from under it, and nothing goes on behind it.
            let inside = p.ground() + way * 0.4;
            let Some(hit) = place.solids.ray(inside.at_height(p.z - WIDEST - 1.5), inside.at_height(p.z)) else {
                continue;
            };
            let thick = p.z - hit.at.z;
            let wide = WIDEST / facing + 0.3;
            let behind = p.ground() + way * wide;
            if thick > WIDEST || place.solids.ray(behind.at_height(p.z + 1.0), behind.at_height(p.z - thick)).is_some() {
                continue;
            }
            best = Some((edge, p.z, thick, wide));
        }
        let Some((edge, top, thick, wide)) = best else {
            return false;
        };
        let low = top - thick - MID.radius - 0.08 - MIDDLE;
        // One who presses late is up against the bar or the wall under it already, with no
        // room to come down to the gap: a little back from it there is.
        let near = edge;
        for back in BACK {
            let (from, edge) = (self.pos - (way * back).at_height(0.0), near + back);
            if back > 0.0 && !place.solids.fits(&RUNNER.body, from) {
                break;
            }
            if self.goes_under(place, (from, way, speed), (edge, wide, top, low)) {
                did.push(Did::WentUnder);
                return true;
            }
        }
        false
    }

    /// Begins the way under a bar from `from`, where all of it is free.
    fn goes_under(&mut self, place: Place<'_>, (from, way, speed): (Vec3, Vec2, f32), (edge, wide, top, low): (f32, f32, f32, f32)) -> bool {
        // Free of the bar behind it, and a little further where another thing is in the way
        // of one who stands up.
        for more in [0.0, 2.0, 4.0] {
            let end = edge + wide + PAST + more;
            let steps = (end / (speed * DT)).ceil() as u32;
            let at = |gone: f32| (from.ground() + way * gone).at_height(height(from.z, low, edge, wide, end, gone));
            if !(1..=steps).all(|step| place.solids.fits(&MID, at((speed * DT * step as f32).min(end)))) {
                return false;
            }
            if self.lets_out(place, at(end)).is_none() {
                continue;
            }
            self.hold_on();
            if from != self.pos {
                self.moved_at_once(from);
            }
            self.footing = top - RUNNER.reach;
            self.vel = (way * speed).at_height(0.0);
            self.heading = way.angle();
            (self.under_kept, self.roll_kept, self.drop_kept) = (0, 0, 0);
            self.mode = Mode::Under { from, way, speed, edge, wide, top, low, end, step: 0 };
            return true;
        }
        false
    }

    /// Where feet are of one whose hands let go at `at`: on the ground, where it is higher.
    fn lets_out(&self, place: Place<'_>, at: Vec3) -> Option<Vec3> {
        let floor = place.solids.floor(at + vec3(0.0, 0.0, MIDDLE), MIDDLE);
        let feet = floor.map_or(at, |hit| hit.at);
        place.solids.fits(&RUNNER.body, feet).then_some(feet)
    }

    pub(crate) fn on_under(&mut self, place: Place<'_>, moves: &Moves) {
        let Mode::Under { from, way, speed, edge, wide, top, low, end, step } = self.mode else {
            return;
        };
        let step = step + 1;
        let gone = (speed * DT * step as f32).min(end);
        self.pos = (from.ground() + way * gone).at_height(height(from.z, low, edge, wide, end, gone));
        self.vel = (way * speed).at_height(0.0);
        self.mode = Mode::Under { from, way, speed, edge, wide, top, low, end, step };
        if gone < end {
            return;
        }
        if let Some(feet) = self.lets_out(place, self.pos) {
            self.moved_at_once(feet);
        }
        self.mode = Mode::Air;
        self.off_ground = moves.jump_late + 1;
        self.vel = (way * (speed + moves.under_kick)).at_height(moves.under_up);
    }
}
