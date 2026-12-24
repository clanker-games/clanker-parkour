//! Down on the ground at a run, and on under what is low.
//!
//! The drop button, pressed at a run, is a slide, and it goes on while the button is
//! held and there is speed left. A slide keeps the run's speed and loses it a little at
//! a time, more goes on to it down a slope, and a jump, a vault or the edge of a roof
//! takes what there is. Under something low one stays down whatever is held, and goes
//! on at a crawl if the speed is gone, so nothing low ever holds anyone.
//!
//! Slower than a run the same button is what it was: down over an edge, to hang.

use engine::prelude::*;

use crate::geom::Body;
use crate::runner::{Did, Mode, Moves, Place, RUNNER, Runner, Want, wrapped};
use crate::dive::{DIVE, FLAT};
use crate::under::MID;
use crate::vault::By;

/// The body of one who slides or rolls: a meter high, and as good at going over a curb.
pub const LOW: Body = Body { radius: 2.4, height: 8.0, lift: 3.2 };

/// How far a stick held back shortens a slide: so many times as much speed is lost.
const BRAKES: f32 = 3.0;
/// How far one who crawls and holds nothing turns where it is stopped, in radians: never
/// the same way twice soon.
const TURNS: f32 = 2.4;
/// The fastest up that the end of a ramp throws one who slides off it, and down.
const THROWN: (f32, f32) = (-80.0, 26.0);

impl Runner {
    /// The body it has now: low for one who slides or rolls, and a ball for one who lies
    /// flat in the air or on the ground.
    pub fn body(&self) -> &'static Body {
        match self.mode {
            Mode::Slide { .. } | Mode::Roll { .. } => &LOW,
            Mode::Dive { .. } => &DIVE,
            Mode::Crawl { .. } => &FLAT,
            Mode::Under { .. } => &MID,
            _ => &RUNNER.body,
        }
    }

    /// Whether there is room to stand up right here.
    pub(crate) fn has_room(&self, place: Place<'_>) -> bool {
        place.solids.fits(&RUNNER.body, self.pos)
    }

    /// Goes down into a slide, for one on the ground who is fast enough.
    pub(crate) fn slide(&mut self, moves: &Moves, did: &mut Vec<Did>) -> bool {
        if self.vel.ground().length() < moves.slide_speed {
            return false;
        }
        self.mode = Mode::Slide { step: 0, tilt: 0.0 };
        self.drop_kept = 0;
        did.push(Did::Slid);
        true
    }

    pub(crate) fn on_slide(&mut self, place: Place<'_>, moves: &Moves, want: Want, did: &mut Vec<Did>) {
        let Mode::Slide { step, tilt } = self.mode else {
            return;
        };
        let step = step + 1;
        let room = self.has_room(place);
        let now = self.vel.ground();
        if room && self.jump_kept > 0 {
            // Up out of it, over what is ahead or off the ground.
            let up = Want { drop: false, ..want };
            if !self.vault(place, moves, up, now, By::Press, did) {
                self.off_ground = 0;
                self.jump(moves, did);
            }
            return;
        }
        let (speed, way) = (now.length(), if now.length() > 0.5 { now.normalized() } else { Vec2::from_angle(self.heading) });
        if room && step > moves.slide_least && (!want.drop || speed < moves.slide_end) {
            self.mode = Mode::Ground;
            self.vel = now.at_height(0.0);
            return;
        }
        // What the slope under it gives and the ground takes.
        let lift = LOW.lift;
        let normal = place.solids.floor(self.pos + vec3(0.0, 0.0, lift), lift * 2.0).map_or(vec3(0.0, 0.0, 1.0), |hit| hit.normal);
        let pull = normal.ground() * (moves.gravity * normal.z);
        let back = want.go.dot(way) < -0.5;
        let ease = moves.slide_ease * if back { BRAKES } else { 1.0 };
        let next = now + pull * DT;
        let fast = (next.length() - ease * DT).clamp(0.0, moves.slide_most);
        let mut way = if next.length() > 0.5 { next.normalized() } else { way };
        if want.go != Vec2::ZERO && !back {
            let most = moves.slide_turn * DT;
            way = Vec2::from_angle(way.angle() + wrapped(want.go.angle() - way.angle()).clamp(-most, most));
        }
        let mut level = way * fast;
        let crawls = !room && fast < moves.slide_crawl;
        if crawls {
            // On hands and knees: where the stick says, or on and out by itself.
            let way = if want.go == Vec2::ZERO { Vec2::from_angle(self.heading) } else { want.go };
            level = way * moves.slide_crawl;
        }
        let rises = trig::atan2(-normal.ground().dot(way), normal.z);
        self.mode = Mode::Slide { step, tilt: tilt + (rises - tilt) * 0.25 };
        self.vel = level.at_height(0.0);
        let from = self.pos.ground();
        self.go_low(place, normal, room);
        if crawls && want.go == Vec2::ZERO && (self.pos.ground() - from).length() < moves.slide_crawl * DT * 0.4 {
            // Something is in the way: another way out.
            self.heading = wrapped(self.heading + TURNS);
        }
    }

    /// Moves one who is low by its speed, over ground that faced `normal`, and into the
    /// air where that ends.
    pub(crate) fn go_low(&mut self, place: Place<'_>, normal: Vec3, room: bool) {
        let from = self.pos;
        self.pos = self.pos + self.vel.ground().at_height(0.0) * DT;
        self.clear(place, true);
        let level = self.vel.ground();
        self.stride = wrapped(self.stride + level.length() * DT * 0.1);
        self.face(level, 0.3);
        let step = self.body().lift;
        if let Some(z) = self.ground(place, self.pos, step, step) {
            self.sunk = (self.sunk + z - self.pos.z).clamp(-step, step);
            self.pos.z = z;
            self.off_ground = 0;
            self.footing = z;
            self.clear(place, true);
            return;
        }
        if !self.has_room(place) {
            // The ground ends under something low, a window say: out of it where there is
            // room for a whole body just past it, and else there is no way out there.
            if level.length() > 0.5 && self.out_of_hole(place, level.normalized()) {
                return;
            }
            self.pos = from;
            self.vel = Vec3::ZERO;
            return;
        }
        // On the way the ground went, up off a ramp or down off a slope.
        let climbs = if room { -normal.ground().dot(level) / normal.z.max(0.1) } else { 0.0 };
        self.vel = level.at_height(climbs.clamp(THROWN.0, THROWN.1));
        self.mode = Mode::Air;
        self.off_ground = 1;
    }
}
