//! How a body is held in each move, worked out from the [`Runner`] alone: where hips,
//! hands and feet are, and which way knees and elbows point. [`crate::gait`] goes from
//! one to the next and keeps feet where they are put, and [`crate::figure`] draws it.
//!
//! [`target`] has an arm for each [`Mode`]: a new move gives back a [`Pose`] there and
//! is blended in and out like the rest.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::bar::Bar;
use crate::gait::Gait;
use crate::geom::{cross, lerp, unit};
use crate::{pose_dive, pose_low};
use crate::runner::{Mode, Place, RUNNER, Runner, WayEnd, hold};

/// How long each part of a body is, in units.
pub const THIGH: f32 = 3.5;
pub const SHIN: f32 = 3.45;
pub const UPPER_ARM: f32 = 2.85;
pub const FOREARM: f32 = 2.6;
/// From the middle of the hips to the foot of the neck.
pub const SPINE: f32 = 4.9;
/// How far each hip and each shoulder is to its side, and the shoulders under the neck.
pub const HIP_OUT: f32 = 1.1;
pub const SHOULDER_OUT: f32 = 2.08;
pub const SHOULDER_DOWN: f32 = 0.7;
/// From the ankle to the ball of the foot, down on the sole: ahead, and down.
pub const BALL: (f32, f32) = (1.55, 0.85);
/// How far that is.
pub const FOOT: f32 = 1.768;
/// How high the hips of one who stands are.
pub const STAND: f32 = 7.35;

/// The left of a pair is first.
const SIDES: [f32; 2] = [-1.0, 1.0];

/// A place and three ways, each of length 1 and square to the others: ahead, to the
/// right and up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub at: Vec3,
    pub fore: Vec3,
    pub right: Vec3,
    pub up: Vec3,
}

impl Frame {
    /// Upright at `at`, facing `heading`.
    pub fn level(at: Vec3, heading: f32) -> Frame {
        let fore = Vec2::from_angle(heading);
        Frame { at, fore: fore.at_height(0.0), right: fore.perpendicular().at_height(0.0), up: vec3(0.0, 0.0, 1.0) }
    }

    /// The same with its head gone `angle` toward the level way `way`, its feet staying.
    pub fn tipped(self, way: Vec2, angle: f32) -> Frame {
        let turn = Turn3::about(vec3(-way.y, way.x, 0.0), angle);
        Frame { at: self.at, fore: turn.apply(self.fore), right: turn.apply(self.right), up: turn.apply(self.up) }
    }

    /// A way in this frame as one in the scene, and back.
    pub fn way(&self, v: Vec3) -> Vec3 {
        self.fore * v.x + self.right * v.y + self.up * v.z
    }

    pub fn way_in(&self, v: Vec3) -> Vec3 {
        vec3(v.dot(self.fore), v.dot(self.right), v.dot(self.up))
    }

    /// A place in this frame as one in the scene, and back.
    pub fn place(&self, p: Vec3) -> Vec3 {
        self.at + self.way(p)
    }

    pub fn place_in(&self, p: Vec3) -> Vec3 {
        self.way_in(p - self.at)
    }
}

/// A body as it is held, x ahead of it, y to its right and z up from between its feet.
/// Pairs are the left one and then the right.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(into = "Vec<i16>", try_from = "Vec<i16>")]
pub struct Pose {
    /// Places: the middle of the hips, the foot of the neck, wrists and ankles.
    pub hips: Vec3,
    pub neck: Vec3,
    pub hands: [Vec3; 2],
    pub ankles: [Vec3; 2],
    /// Ways: from the left hip to the right, from the left shoulder to the right, where
    /// the face looks, the way up through the head, where elbows and knees point, and
    /// from each ankle to the ball of its foot.
    pub hip_right: Vec3,
    pub chest_right: Vec3,
    pub face: Vec3,
    pub crown: Vec3,
    pub elbows: [Vec3; 2],
    pub knees: [Vec3; 2],
    pub feet: [Vec3; 2],
}

/// A pose in a state is whole numbers of this part of a unit, so that one who joins a
/// match is sent little, and has it as everyone else does.
const FINE: f32 = 256.0;

impl From<Pose> for Vec<i16> {
    fn from(pose: Pose) -> Vec<i16> {
        let [a, b, c, d, e] = [pose.hands, pose.ankles, pose.elbows, pose.knees, pose.feet];
        let alone = [pose.hips, pose.neck, pose.hip_right, pose.chest_right, pose.face, pose.crown];
        (alone.into_iter().chain([a, b, c, d, e].into_iter().flatten()))
            .flat_map(|v| [v.x, v.y, v.z])
            .map(|x| (x * FINE).round() as i16)
            .collect()
    }
}

impl TryFrom<Vec<i16>> for Pose {
    type Error = &'static str;

    fn try_from(numbers: Vec<i16>) -> Result<Pose, &'static str> {
        let numbers: [i16; 48] = numbers.try_into().map_err(|_| "a pose is 48 numbers")?;
        let at = |k: usize| {
            let [x, y, z] = [0, 1, 2].map(|axis| f32::from(numbers[k * 3 + axis]) / FINE);
            vec3(x, y, z)
        };
        let two = |k: usize| [at(k), at(k + 1)];
        Ok(Pose {
            hips: at(0),
            neck: at(1),
            hip_right: at(2),
            chest_right: at(3),
            face: at(4),
            crown: at(5),
            hands: two(6),
            ankles: two(8),
            elbows: two(10),
            knees: two(12),
            feet: two(14),
        })
    }
}

/// The way from the ankle to the ball of a foot whose toes point `down` radians down
/// from level.
pub fn foot(down: f32) -> Vec3 {
    let (sin, cos) = trig::sin_cos(down);
    let (x, z) = (BALL.0 / FOOT, -BALL.1 / FOOT);
    vec3(x * cos + z * sin, 0.0, z * cos - x * sin)
}

fn smooth(share: f32) -> f32 {
    let share = share.clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

/// How far `x` has got from `a` to `b`, eased at both ends.
pub fn ease(a: f32, b: f32, x: f32) -> f32 {
    smooth((x - a) / (b - a))
}

fn mix(a: f32, b: f32, share: f32) -> f32 {
    a + (b - a) * share
}

impl Pose {
    /// Of two poses, one of each of their numbers.
    pub fn with(&self, other: &Pose, f: impl Fn(Vec3, Vec3) -> Vec3) -> Pose {
        let two = |a: [Vec3; 2], b: [Vec3; 2]| [f(a[0], b[0]), f(a[1], b[1])];
        Pose {
            hips: f(self.hips, other.hips),
            neck: f(self.neck, other.neck),
            hands: two(self.hands, other.hands),
            ankles: two(self.ankles, other.ankles),
            hip_right: f(self.hip_right, other.hip_right),
            chest_right: f(self.chest_right, other.chest_right),
            face: f(self.face, other.face),
            crown: f(self.crown, other.crown),
            elbows: two(self.elbows, other.elbows),
            knees: two(self.knees, other.knees),
            feet: two(self.feet, other.feet),
        }
    }

    /// The same to a [`FINE`]th, as a state has it.
    pub fn fine(&self) -> Pose {
        let fine = |x: f32| (x.clamp(-120.0, 120.0) * FINE).round() / FINE;
        self.with(self, |v, _| vec3(fine(v.x), fine(v.y), fine(v.z)))
    }

    pub fn toward(&self, other: &Pose, share: f32) -> Pose {
        self.with(other, |a, b| lerp(a, b, share))
    }

    /// The same body as `to` has it, held as this is in `from`.
    pub fn seen_from(&self, from: &Frame, to: &Frame) -> Pose {
        let place = |p: Vec3| to.place_in(from.place(p));
        let way = |v: Vec3| to.way_in(from.way(v));
        Pose {
            hips: place(self.hips),
            neck: place(self.neck),
            hands: self.hands.map(place),
            ankles: self.ankles.map(place),
            hip_right: way(self.hip_right),
            chest_right: way(self.chest_right),
            face: way(self.face),
            crown: way(self.crown),
            elbows: self.elbows.map(way),
            knees: self.knees.map(way),
            feet: self.feet.map(way),
        }
    }

    /// A trunk with its hips at `hips` that leans `ahead` and `aside`, in radians, its
    /// hips turned by `hips_turn` and its shoulders by `chest_turn`: more than 0 has the
    /// left one ahead. Limbs hang down until they are set.
    pub fn trunk(hips: Vec3, ahead: f32, aside: f32, hips_turn: f32, chest_turn: f32) -> Pose {
        let (sin, cos) = trig::sin_cos(ahead);
        let (side, _) = trig::sin_cos(aside);
        let spine = unit(vec3(sin, side, cos));
        let right = |turn: f32| {
            let (sin, cos) = trig::sin_cos(turn);
            unit(vec3(-sin, cos, -side))
        };
        let mut pose = Pose {
            hips,
            neck: hips + spine * SPINE,
            hands: [Vec3::ZERO; 2],
            ankles: SIDES.map(|side| vec3(0.0, side * HIP_OUT, BALL.1)),
            hip_right: right(hips_turn),
            chest_right: right(chest_turn),
            // The head keeps itself level, or nearly.
            face: unit(vec3(1.0, 0.0, -0.25 * sin)),
            crown: unit(vec3(sin * 0.45, side * 0.4, 1.0)),
            elbows: [vec3(-1.0, 0.0, -0.3); 2],
            knees: [vec3(1.0, 0.0, 0.2); 2],
            feet: [foot(0.0); 2],
        };
        for side in 0..2 {
            pose.arm(side, 0.1, 0.12, 0.3, 0.0);
        }
        pose
    }

    pub fn shoulder(&self, side: usize) -> Vec3 {
        let spine = unit(self.neck - self.hips);
        self.neck - spine * SHOULDER_DOWN + unit(self.chest_right) * (SIDES[side] * SHOULDER_OUT)
    }

    /// Sets an arm by its joints: how far it is `raised` ahead from hanging, how far
    /// `out` to its side, how far its elbow is `bent` and how far the hand comes `over`
    /// to the other side, all in radians.
    pub fn arm(&mut self, side: usize, raised: f32, out: f32, bent: f32, over: f32) {
        let sign = SIDES[side];
        let up = unit(self.neck - self.hips);
        let right = unit(self.chest_right);
        let fore = unit(cross(right, up));
        let along = |angle: f32, out: f32| {
            let (sin, cos) = trig::sin_cos(angle);
            let (aside, level) = trig::sin_cos(out);
            fore * (sin * level) + right * (sign * aside) - up * (cos * level)
        };
        let shoulder = self.shoulder(side);
        let elbow = shoulder + along(raised, out) * UPPER_ARM;
        let hand = elbow + along(raised + bent, out - over) * FOREARM;
        self.hands[side] = hand;
        // The elbow points away from the middle of the line from shoulder to hand.
        let bend = elbow - (shoulder + hand) * 0.5;
        self.elbows[side] = if bend.length() > 0.05 { unit(bend) } else { fore * -1.0 };
    }

    /// Puts a hand at `at`, its elbow toward `elbow`.
    pub(crate) fn reach(&mut self, side: usize, at: Vec3, elbow: Vec3) {
        self.hands[side] = at;
        self.elbows[side] = unit(elbow);
    }

    /// Puts a foot with its ankle at `at`, its toes `down` radians.
    pub(crate) fn step(&mut self, side: usize, at: Vec3, down: f32) {
        self.ankles[side] = at;
        self.feet[side] = foot(down);
    }
}

/// How far one goes in a cycle, two steps, at a speed: a walk's are short and a run's
/// long.
pub fn stride(speed: f32) -> f32 {
    // Over a run's speed the steps get quicker more than longer.
    10.0 + 0.4 * speed - 0.2 * (speed - RUN).max(0.0)
}

/// About the speed of a full run, and how much of a sprint a speed over that is.
const RUN: f32 = 50.0;

fn sprint(speed: f32) -> f32 {
    ease(RUN + 1.0, RUN + 16.0, speed)
}

/// How far the ball of a foot that is down goes back under the body, from `AHEAD` of it.
const UNDER: f32 = 8.0;
const AHEAD: f32 = 3.8;

/// The part of a cycle that a foot is down for: as long as the body takes to go over it.
/// Under half of it is a run, with both feet off the ground between steps.
pub fn down_for(speed: f32) -> f32 {
    (UNDER / stride(speed)).min(0.62)
}

/// Where in its own cycle a side is: the left foot comes down at 0 and the right at a half.
pub fn own_phase(phase: f32, side: usize) -> f32 {
    (phase + 0.5 * side as f32).rem_euclid(1.0)
}

/// A smooth curve through `keys`, each a share, a place ahead and up, and how far toes
/// point down, that begins and ends going `ends`.
fn through(keys: &[[f32; 4]], ends: [[f32; 3]; 2], at: f32) -> [f32; 3] {
    let last = keys.len() - 1;
    let k = (1..last).find(|&k| at < keys[k][0]).unwrap_or(last);
    let (a, b) = (keys[k - 1], keys[k]);
    let going = |k: usize, axis: usize| match k {
        0 => ends[0][axis],
        k if k == last => ends[1][axis],
        k => (keys[k + 1][axis + 1] - keys[k - 1][axis + 1]) / (keys[k + 1][0] - keys[k - 1][0]),
    };
    let long = b[0] - a[0];
    let t = ((at - a[0]) / long).clamp(0.0, 1.0);
    let (t2, t3) = (t * t, t * t * t);
    std::array::from_fn(|axis| {
        let (from, to) = (a[axis + 1], b[axis + 1]);
        let (out, into) = (going(k - 1, axis) * long, going(k, axis) * long);
        from * (2.0 * t3 - 3.0 * t2 + 1.0) + out * (t3 - 2.0 * t2 + t) + to * (3.0 * t2 - 2.0 * t3) + into * (t3 - t2)
    })
}

/// How one runs, which each player chooses at the mirror. It is only seen: steps are as long,
/// as many and as far off the ground's in both.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Style {
    /// Feet under their own hips, elbows clear of the ribs, arms straight ahead and back, and a
    /// trunk that hardly turns.
    #[default]
    Athletic,
    /// Feet nearly on one line, elbows in, hands to the middle of the chest, and hips and
    /// shoulders that turn against each other.
    Light,
}

/// What a [`Style`] is made of. Three numbers are for a walk, a run and what a sprint adds or
/// has, and angles are in radians.
struct Carriage {
    /// How far each foot is out from the middle, and its toes turned out.
    feet: [f32; 2],
    toes: f32,
    /// How far hips turn after the leg that goes ahead, and shoulders against them.
    hips_turn: [f32; 2],
    chest_turn: [f32; 3],
    /// How far the hip of the leg in the air is over the other, and hips go aside over the
    /// foot that is down, and how much of that the shoulders take back.
    hips_tilt: f32,
    sway: [f32; 2],
    against: f32,
    /// How high hips are, and how far they go up and down.
    hips: [f32; 3],
    bob: [f32; 3],
    lean: [f32; 3],
    /// How far an upper arm goes each way, and how far back from hanging its middle is.
    swing: [f32; 3],
    back: [f32; 3],
    /// How far an elbow is off the ribs, and how much further on its way back.
    elbow: [f32; 3],
    elbow_back: f32,
    /// How far it is bent, how much more ahead than behind, and how much less half way.
    bent: [f32; 3],
    bent_ahead: [f32; 2],
    opens: f32,
    /// How far a forearm is turned in from the way its elbow is out, always and as it goes
    /// ahead.
    over: [f32; 2],
    over_ahead: [f32; 3],
    /// Where the ankle of a foot on its way is at a run, ahead and up, as the heel comes up, as it
    /// goes by the other leg, and with the knee at its highest.
    through: [[f32; 2]; 3],
}

const LIGHT: Carriage = Carriage {
    feet: [0.95, 0.55],
    toes: 0.0,
    hips_turn: [0.1, 0.2],
    chest_turn: [0.12, 0.34, 0.1],
    hips_tilt: 0.07,
    sway: [0.35, 0.15],
    against: 0.12,
    hips: [7.15, 6.95, 0.05],
    bob: [-0.14, 0.42, 0.32],
    lean: [0.05, 0.2, 0.16],
    swing: [0.4, 0.92, 0.33],
    back: [0.0, 0.12, -0.05],
    elbow: [0.16, 0.16, 0.0],
    elbow_back: 0.06,
    bent: [0.45, 1.6, 0.1],
    bent_ahead: [0.15, 0.4],
    opens: 0.0,
    over: [0.1, 0.1],
    over_ahead: [0.0, 0.45, -0.2475],
    through: [[-4.5, 4.3], [-1.5, 4.7], [1.7, 4.1]],
};

const ATHLETIC: Carriage = Carriage {
    feet: [1.15, 1.0],
    toes: 0.1,
    hips_turn: [0.05, 0.08],
    chest_turn: [0.07, 0.15, 0.03],
    hips_tilt: 0.0,
    sway: [0.25, 0.12],
    against: 0.0,
    hips: [7.1, 6.85, 0.05],
    bob: [-0.12, 0.34, 0.28],
    lean: [0.05, 0.19, 0.15],
    swing: [0.42, 0.95, 0.27],
    back: [0.0, 0.1, -0.05],
    elbow: [0.22, 0.33, 0.0],
    elbow_back: 0.08,
    bent: [0.45, 1.66, 0.04],
    bent_ahead: [0.12, 0.12],
    opens: 0.16,
    over: [0.18, 0.44],
    over_ahead: [0.0, 0.1, 0.0],
    through: [[-4.3, 4.2], [-1.1, 4.9], [2.1, 4.4]],
};

impl Style {
    fn carriage(self) -> &'static Carriage {
        match self {
            Style::Athletic => &ATHLETIC,
            Style::Light => &LIGHT,
        }
    }
}

/// Where the ankle of a foot is that has gone `at` of its own cycle, ahead and up, and
/// how far its toes point down. While it is down its ball stays where it is and the body
/// goes over it: heel up last, off the toes.
fn footfall(own: &Carriage, at: f32, speed: f32) -> [f32; 3] {
    let run = ease(12.0, 44.0, speed);
    let fast = sprint(speed);
    let down = down_for(speed);
    let under = down * stride(speed);
    let ahead = AHEAD * under / UNDER;
    let stance = |share: f32| {
        // Down on the heel at a walk, nearly flat at a run and on the ball at a sprint, flat,
        // and up on the toes.
        let pitch = mix(mix(-0.28, -0.06, run), 0.2, fast) * (1.0 - ease(0.0, 0.25, share)) + mix(0.8, 1.05, run) * ease(0.45, 1.05, share);
        let way = foot(pitch);
        [ahead - under * share - way.x * FOOT, -way.z * FOOT + 0.02, pitch]
    };
    if at < down {
        return stance(at / down);
    }
    let swing = (at - down) / (1.0 - down);
    let (off, on) = (stance(1.0), stance(0.0));
    // Heel up behind, knee through, shin out and the foot going back again as it lands.
    // At a sprint the heel is up at the seat, the knee over the hip and the shin far out.
    let key = |walks: f32, runs: f32, sprints: f32| mix(mix(walks, runs, run), sprints, fast);
    let [heel, by, knee] = own.through;
    let keys = [
        [0.0, off[0], off[1], off[2]],
        [0.24, key(-2.4, heel[0], -4.7), key(2.3, heel[1], 5.0), key(0.75, 1.35, 1.6)],
        [0.46, key(0.2, by[0], -0.6), key(1.7, by[1], 5.3), key(0.25, 0.9, 0.9)],
        [0.66, key(2.0, knee[0], 2.8), key(1.4, knee[1], 4.7), key(-0.05, 0.3, 0.3)],
        [0.86, key(3.0, 4.0, 4.8), key(1.3, 2.3, 2.7), key(-0.25, -0.15, 0.05)],
        [1.0, on[0], on[1], on[2]],
    ];
    let back = -stride(speed) * (1.0 - down);
    through(&keys, [[back * 0.7, 5.0, 1.0], [back, mix(-1.0, -5.0, run), 0.0]], swing)
}

/// Going at `speed`, `phase` through the cycle. `drive` is the lean of one who gathers
/// speed or stops, and `bank` of one who turns, in radians.
pub fn going(style: Style, speed: f32, phase: f32, drive: f32, bank: f32) -> Pose {
    use std::f32::consts::TAU;
    let run = ease(12.0, 44.0, speed);
    let fast = sprint(speed);
    let down = down_for(speed);
    let own = style.carriage();
    let wave = |at: f32| trig::sin_cos(TAU * at).1;
    // Of a walk's and a run's, and with what a sprint adds.
    let of = |[walks, runs]: [f32; 2]| mix(walks, runs, run);
    let all = |[walks, runs, more]: [f32; 3]| mix(walks, runs, run) + more * fast;
    // Lowest as a foot is under the body at a run and highest between steps, and the
    // other way about at a walk.
    let bob = wave(2.0 * (phase - down * 0.48)) * mix(of([own.bob[0], own.bob[1]]), own.bob[2], fast);
    let sway = wave(phase - down * 0.5) * of(own.sway);
    let hips = vec3(-0.35 * drive, -sway + bank * 1.5, all(own.hips) - bob);
    // Hips turn after the leg that goes ahead, and shoulders against them.
    let leads = wave(phase + 0.09);
    let lean = all(own.lean) + drive;
    let mut pose = Pose::trunk(hips, lean, bank + sway * own.against, leads * of(own.hips_turn), -leads * all(own.chest_turn));
    pose.hip_right.z += wave(phase - down * 0.5) * own.hips_tilt;
    for side in 0..2 {
        let sign = SIDES[side];
        let [x, z, pitch] = footfall(own, own_phase(phase, side), speed);
        pose.step(side, vec3(x, sign * of(own.feet) + bank * 0.8, z), pitch);
        let (sin, cos) = trig::sin_cos(own.toes * sign);
        let foot = pose.feet[side];
        pose.feet[side] = vec3(foot.x * cos, foot.x * sin, foot.z);
        // An arm goes with the leg of the other side, its elbow bent.
        let ahead = -SIDES[1 - side] * leads;
        // At a sprint the hands go from the hip to the chin.
        let raised = ahead * all(own.swing) - all(own.back) - lean * 0.6;
        let bent = all(own.bent) + ahead * of(own.bent_ahead) - own.opens * run * (1.0 - ahead * ahead);
        let over = of(own.over) + ahead.max(0.0) * all(own.over_ahead);
        pose.arm(side, raised, all(own.elbow) - ahead * own.elbow_back, bent, over);
    }
    pose
}

/// Standing, `time` seconds in: breath, and weight that goes from one leg to the other.
pub fn standing(time: f32) -> Pose {
    let (breath, _) = trig::sin_cos(time * 1.9);
    let (shift, _) = trig::sin_cos(time * 0.45);
    let shift = shift.clamp(-0.6, 0.6) / 0.6;
    let mut pose = Pose::trunk(vec3(0.0, shift * 0.4, STAND + breath * 0.04), 0.03 + breath * 0.015, -shift * 0.05, 0.05 * shift, 0.0);
    pose.hip_right.z += shift * 0.07;
    let (look, _) = trig::sin_cos(time * 0.31 + 0.7);
    pose.face = unit(vec3(1.0, look * look * look * 0.7, 0.0));
    for (side, sign) in SIDES.into_iter().enumerate() {
        pose.step(side, vec3(if side == 0 { 0.5 } else { -0.5 }, sign * 1.35, BALL.1), 0.0);
        let (sin, cos) = trig::sin_cos(0.28 * sign);
        let flat = pose.feet[side];
        pose.feet[side] = vec3(flat.x * cos, flat.x * sin, flat.z);
        pose.knees[side] = vec3(1.0, 0.25 * sign, 0.0);
        pose.arm(side, 0.06 - breath * 0.02, 0.17 + breath * 0.015, 0.34, 0.12);
    }
    pose
}

/// In the air, going up at `rise`, the leg of `lead` first, for `time` steps.
fn flying(rise: f32, lead: usize, speed: f32, time: u32) -> Pose {
    // Off the toes with a knee up, legs passing, and feet reaching for the ground.
    let up = ease(8.0, 42.0, rise);
    let down = ease(4.0, 46.0, -rise);
    let fast = ease(8.0, 40.0, speed);
    let long = ease(85.0, 150.0, -rise);
    // Off a sprint the legs are further apart.
    let wide = 1.0 + 0.25 * sprint(speed);
    let spread = (up, down, 1.0 - up - down);
    let by = |a: f32, b: f32, c: f32| a * spread.0 + b * spread.1 + c * spread.2;
    let turn = if lead == 0 { 1.0 } else { -1.0 };
    let lean = by(0.12, 0.3, 0.2) * mix(0.5, 1.0, fast);
    let mut pose = Pose::trunk(vec3(0.0, 0.0, by(7.3, 7.2, 7.5)), lean, 0.0, turn * 0.16 * fast, -turn * 0.2 * fast);
    pose.face = unit(vec3(1.0, 0.0, by(0.05, -0.45, -0.15)));
    let other = 1 - lead;
    let leading = vec3(by(2.4, 2.9, 3.3) * mix(0.35, wide, fast), SIDES[lead] * 0.9, by(4.0, 1.7, 3.4) + 0.4 * (1.0 - fast));
    let trailing = vec3(by(-3.9, 0.3, -2.7) * mix(0.3, wide, fast), SIDES[other] * 1.0, by(1.4, 1.5, 3.2));
    pose.step(lead, leading, by(0.35, 0.05, 0.1));
    pose.step(other, trailing, by(1.25, 0.25, 0.9));
    // The arm across from the leading leg goes up with it, then both are out for balance.
    pose.arm(other, by(1.75, 1.0, 1.35), by(0.3, 0.95, 0.65), by(0.95, 0.75, 0.8), 0.2);
    pose.arm(lead, by(-0.55, 0.7, 0.3), by(0.35, 1.05, 0.8), by(1.1, 0.75, 0.8), 0.1);
    if long > 0.0 {
        // A long way down: arms go round and legs run on nothing.
        let mut wild = pose;
        for (side, sign) in SIDES.into_iter().enumerate() {
            let (sin, cos) = trig::sin_cos(time as f32 * 0.32 + std::f32::consts::PI * side as f32);
            wild.arm(side, 1.7 + sin * 0.9, 0.9 + cos * 0.4, 0.5, 0.0);
            wild.step(side, vec3(0.6 + cos * 2.2, sign * 1.2, 1.8 + sin * 0.9), 0.4);
        }
        pose = pose.toward(&wild, long);
    }
    pose
}

/// Off a hold and up or along the wall, with both hands out for the next one.
fn reaching(rise: f32, lead: usize) -> Pose {
    let up = ease(-20.0, 40.0, rise);
    let mut pose = Pose::trunk(vec3(-0.2, 0.0, 7.4), mix(0.02, 0.12, up), 0.0, 0.0, 0.0);
    pose.face = unit(vec3(1.0, 0.0, 0.5));
    pose.crown = unit(vec3(-0.35, 0.0, 1.0));
    let other = 1 - lead;
    pose.step(lead, vec3(1.7, SIDES[lead] * 1.1, mix(1.6, 3.6, up)), 0.3);
    pose.step(other, vec3(mix(0.2, -1.2, up), SIDES[other] * 1.1, mix(1.5, 0.9, up)), mix(0.5, 1.1, up));
    pose.arm(lead, 2.55, 0.12, 0.35, 0.0);
    pose.arm(other, 2.2, 0.15, 0.6, 0.0);
    pose
}

/// Where each of two hands is on an edge as the body's middle goes `along` it: each stays
/// where it holds while the other goes on. How far from the middle, and how far up off it.
pub fn hand_over(along: f32) -> [(f32, f32); 2] {
    const STEP: f32 = 3.2;
    [0, 1].map(|side| {
        let gone = along / STEP + 0.5 * side as f32;
        let whole = gone.floor();
        let part = ((gone - whole - 0.62) / 0.38).clamp(0.0, 1.0);
        let at = (whole + smooth(part) - 0.5 * side as f32 + 0.31) * STEP;
        (SIDES[side] * 1.9 + (at - along) * 0.75, 4.0 * part * (1.0 - part) * 0.7)
    })
}

/// Hanging by hands at `grips` with feet on the wall `wall` ahead, or on nothing.
fn hanging(grips: [Vec3; 2], wall: Option<f32>, stride: f32) -> Pose {
    let (step, _) = trig::sin_cos(stride * 1.6);
    let mut pose = match wall {
        Some(wall) => {
            let mut pose = Pose::trunk(vec3(wall - 3.9, 0.0, 6.5), 0.02, 0.0, 0.0, step * 0.06);
            for (side, sign) in SIDES.into_iter().enumerate() {
                // The sole on the wall, one foot over the other, knees out to the sides.
                let at = vec3(wall - 1.25, sign * (1.5 + step * 0.3 * sign), 2.3 - 0.55 * sign + 0.4 * step * sign);
                pose.step(side, at, -0.75);
                pose.knees[side] = vec3(0.6, sign * 0.75, 0.4);
            }
            pose
        }
        None => {
            let mut pose = Pose::trunk(vec3(-0.5, step * 0.25, 6.5), 0.0, 0.0, 0.0, step * 0.06);
            for (side, sign) in SIDES.into_iter().enumerate() {
                pose.step(side, vec3(-0.7 - 0.35 * sign, sign * 0.85 + step * 0.4, 0.7 - 0.2 * sign), 0.95);
            }
            pose
        }
    };
    for side in 0..2 {
        pose.reach(side, grips[side], vec3(-0.5, SIDES[side] * 0.9, -0.4));
    }
    pose.face = unit(vec3(1.0, 0.0, 0.22));
    pose.crown = unit(vec3(-0.16, 0.0, 1.0));
    pose
}

/// Up over an edge, or down from it, with hands at `grips`. `on` is how far the body is
/// over the top, 0 to 1, and `top` where on it, ahead, a foot is put.
fn mantling(grips: [Vec3; 2], wall: Option<f32>, on: f32, top: f32) -> Pose {
    let over = (grips[0].z + grips[1].z) * 0.5;
    let hang = hanging(grips, wall, 0.0);
    // Pressing up: hands under the shoulders, elbows back, one foot on its way up.
    let press = ease(13.5, 8.5, over);
    let low = ease(9.0, 1.5, over) * (1.0 - ease(0.35, 1.0, on));
    let mut pose = Pose::trunk(vec3(mix(-0.4, -1.3, low), 0.0, mix(7.3, 5.4, low)), mix(0.3, 0.95, low), 0.0, -0.25 * low, 0.1);
    pose.face = unit(vec3(1.0, 0.0, 0.1));
    for side in 0..2 {
        pose.reach(side, grips[side], vec3(-1.0, SIDES[side] * 0.55, 0.15));
    }
    let up = ease(10.0, 4.5, over);
    let edge = wall.unwrap_or(2.6);
    let stand = ease(0.5, 1.0, on);
    // The right foot comes up on to the top and takes the weight, and the left after it.
    let first = vec3(mix(edge - 1.2, top, up), 1.4, mix(2.6, over + 0.9 + 1.4 * up * (1.0 - up) * 4.0, up).max(BALL.1));
    let last = vec3(mix(edge - 1.4, -2.4, up), -1.2, mix(1.6, 0.9, up));
    pose.step(1, lerp(first, vec3(-0.4, 1.3, BALL.1), stand), mix(-0.6, 0.0, up));
    pose.step(0, lerp(last, vec3(0.6, -1.3, BALL.1), stand), mix(0.8, 0.0, stand));
    pose.knees[1] = vec3(1.0, 0.45, 0.5);
    let done = ease(0.45, 0.95, on);
    if done > 0.0 {
        let stood = standing(0.0);
        pose.hands = [0, 1].map(|k| lerp(pose.hands[k], stood.hands[k], done));
        pose.elbows = [0, 1].map(|k| lerp(pose.elbows[k], stood.elbows[k], done));
    }
    hang.toward(&pose, press)
}

/// Over something low, a share `gone` of the way: a hand on it, legs past the other side.
fn vaulting(hand: Vec3, gone: f32) -> Pose {
    let off = ease(0.55, 1.0, gone);
    let mut pose = Pose::trunk(vec3(-0.2, 0.3, 7.3), mix(0.5, 0.25, off), 0.0, 0.35 * (1.0 - off), -0.25);
    pose.reach(0, hand, vec3(-0.5, -0.8, 0.2));
    pose.arm(1, mix(0.9, -0.3, off), mix(1.0, 0.4, off), 0.8, 0.0);
    // The far leg first and nearly straight, the near one tucked under and through.
    pose.step(1, lerp(vec3(3.4, 2.4, 4.6), vec3(3.6, 0.8, 1.8), off), mix(0.5, 0.0, off));
    pose.step(0, lerp(vec3(-1.6, 2.2, 3.4), vec3(-0.8, 0.0, 3.6), off), 0.9);
    pose.knees = [vec3(1.0, 0.7, 0.4), vec3(1.0, 0.3, 0.5)];
    pose
}

/// Up a wall `wall` ahead, `phase` through the cycle of its steps.
fn up_wall(phase: f32, wall: f32) -> Pose {
    let wave = trig::sin_cos(std::f32::consts::TAU * phase).0;
    let mut pose = Pose::trunk(vec3(-0.6, 0.0, 7.2), 0.12, 0.0, wave * 0.18, -wave * 0.12);
    for (side, sign) in SIDES.into_iter().enumerate() {
        let at = own_phase(phase, side);
        // On the wall and going down it as the body goes up, then off it and up again.
        let (x, z) = if at < 0.5 {
            (wall - BALL.1, mix(5.6, 1.6, at * 2.0))
        } else {
            let share = at * 2.0 - 1.0;
            (wall - BALL.1 - 4.0 * share * (1.0 - share) * 1.4, mix(1.6, 5.6, smooth(share)))
        };
        pose.step(side, vec3(x, sign * 1.0, z), mix(-1.35, -0.7, ease(0.3, 0.6, at)));
        let high = trig::sin_cos(std::f32::consts::TAU * at).0;
        pose.reach(side, vec3(wall - 0.7, sign * 2.3, 14.4 + high * 1.5), vec3(-0.4, sign, -0.6));
    }
    pose.face = unit(vec3(1.0, 0.0, 0.9));
    pose.crown = unit(vec3(-0.5, 0.0, 1.0));
    pose
}

/// Along a wall that is on the side `near` is of, in a frame that leans away from it.
fn along_wall(style: Style, speed: f32, phase: f32, near: usize) -> Pose {
    let sign = SIDES[near];
    let mut pose = going(style, speed, phase, 0.0, 0.0);
    for side in 0..2 {
        pose.ankles[side].y += sign * 0.8;
        pose.feet[side].y += sign * 0.25;
    }
    // A hand on the wall as it goes by, and the other arm out.
    let wave = trig::sin_cos(std::f32::consts::TAU * phase).1;
    pose.reach(near, vec3(1.9 + wave * 0.5, sign * 4.6, 12.2), vec3(-0.7, sign * 0.4, -0.7));
    pose.arm(1 - near, 0.35 - wave * 0.3, 1.15, 0.45, 0.0);
    pose
}

/// Under a bar, going at `speed` out, with hands at `grips`.
fn swinging(grips: [Vec3; 2], speed: f32, stride: f32) -> Pose {
    // Legs go before the body on the way out, and trail on the way back.
    let kick = (speed / 42.0).clamp(-1.0, 1.0);
    let (step, _) = trig::sin_cos(stride * 1.6);
    let mut pose = Pose::trunk(vec3(kick * 0.9 - 0.1, step * 0.2, 6.85), -kick * 0.16, 0.0, 0.0, step * 0.06);
    let bend = kick.abs();
    for (side, sign) in SIDES.into_iter().enumerate() {
        let ahead = kick * if kick > 0.0 { 4.4 } else { 3.4 } + 0.25 * sign;
        pose.step(side, vec3(ahead - 0.3, sign * 0.75 + step * 0.3, 0.6 + bend * bend * 1.9), 0.75 - 0.35 * kick);
        pose.reach(side, grips[side], vec3(-0.35, sign, -0.2));
    }
    pose.face = unit(vec3(1.0, 0.0, 0.25 - kick * 0.2));
    pose
}

/// The two hands of one who holds a bar.
fn bar_hands(bar: &Bar, along: f32, ahead: Vec2, slack: Vec3) -> [Vec3; 2] {
    let way = unit(bar.b - bar.a);
    // To the right of the one who hangs, and how far that way the hands have gone.
    let turned = way.ground().dot(ahead.perpendicular()) < 0.0;
    let (way, gone) = if turned { (way * -1.0, -along) } else { (way, along) };
    hand_over(gone).map(|(aside, high)| bar.at(along) + slack + way * aside + vec3(0.0, 0.0, high - 0.35))
}

/// The two hands of one who holds an edge, on it, in the scene.
fn edge_hands(place: Place<'_>, ledge: u32, along: f32, round: f32) -> Option<[Vec3; 2]> {
    let (p, out) = hold(place.ledges, ledge, along, round)?;
    let right = -out.perpendicular();
    let one = place.ledges.get(ledge)?;
    // How far to the right along it, for hands that go one at a time. Round a corner both
    // go with the body.
    let gone = (p - one.a).ground().dot(right);
    let slope = (one.b.z - one.a.z) / one.length.max(1.0) * one.along().dot(right);
    let hands = if round == 0.0 { hand_over(gone) } else { [(-1.9, 0.0), (1.9, 0.0)] };
    Some(hands.map(|(aside, high)| p + (right * aside + out * 0.35).at_height(high + aside * slope - 0.35)))
}

/// How a runner is held, in the level frame it is drawn in, and which feet are on the
/// ground.
pub fn target(runner: &Runner, place: Place<'_>, gait: &Gait, frame: &Frame) -> (Pose, [bool; 2]) {
    let air = [false; 2];
    let ahead = Vec2::from_angle(runner.heading);
    // What is in front of the shins of one who hangs.
    let wall = |out: Vec2| {
        let from = runner.pos + vec3(0.0, 0.0, 2.6);
        let hit = place.solids.ray(from, from - (out * 5.5).at_height(0.0))?;
        Some(hit.share * 5.5)
    };
    match runner.mode {
        _ if runner.lost => (pose_low::lost(gait.since), air),
        Mode::Ground => {
            let moves = ease(3.0, 15.0, gait.speed);
            let stood = standing(gait.time);
            if moves == 0.0 {
                return (stood, [true; 2]);
            }
            let goes = going(gait.style, gait.speed, gait.phase, gait.drive, gait.bank);
            let down = if moves < 0.4 {
                [true; 2]
            } else {
                [0, 1].map(|side| own_phase(gait.phase, side) < down_for(gait.speed))
            };
            (stood.toward(&goes, moves), down)
        }
        Mode::Air if runner.wall.is_some() => (reaching(runner.vel.z, gait.lead()), air),
        Mode::Air => (flying(runner.vel.z, gait.lead(), runner.vel.ground().length(), gait.since), air),
        Mode::Hang { ledge, along, round } => {
            let Some(hands) = edge_hands(place, ledge, along, round) else {
                return (flying(0.0, 0, 0.0, 0), air);
            };
            let out = hold(place.ledges, ledge, along, round).map_or(-ahead, |(_, out)| out);
            (hanging(hands.map(|at| frame.place_in(at)), wall(out), runner.stride), air)
        }
        Mode::Way { via, to, end, .. } => {
            let (ledge, along) = match end {
                WayEnd::Hang { ledge, along } => (ledge, Some(along)),
                WayEnd::Stand { ledge } => (ledge, None),
            };
            let Some(one) = place.ledges.get(ledge) else {
                return (flying(0.0, 0, 0.0, 0), air);
            };
            let along = along.unwrap_or_else(|| one.nearest(to.ground()));
            let Some(hands) = edge_hands(place, ledge, along, 0.0) else {
                return (flying(0.0, 0, 0.0, 0), air);
            };
            let hands = hands.map(|at| frame.place_in(at));
            let (on, top) = match end {
                WayEnd::Hang { .. } => (0.0, 0.0),
                WayEnd::Stand { .. } => {
                    let whole = (to - via).ground().length().max(0.1);
                    let left = (to - runner.pos).ground().length();
                    // The foot goes where the body will be over it.
                    ((1.0 - left / whole).clamp(0.0, 1.0), frame.place_in(to).x - 0.4)
                }
            };
            (mantling(hands, wall(one.out), on, top), air)
        }
        Mode::Vault { from, way, edge, top, end, .. } => {
            let gone = (runner.pos - from).ground().length();
            // Over on to the hand, most as the body is over the edge.
            let share = if gone < edge { gone / edge.max(0.1) } else { 1.0 - (gone - edge) / (end - edge).max(0.1) };
            let tipped = frame.tipped(-ahead.perpendicular(), 0.55 * smooth(share));
            let on = (from.ground() + way * (edge + 0.9) - ahead.perpendicular() * 2.0).at_height(top + 0.6);
            // As far as an arm goes, and then it leaves it behind.
            let hand = tipped.place_in(on);
            let free = ease(3.0, 5.5, hand.x.abs());
            let hand = lerp(hand, vec3(if hand.x > 0.0 { 3.0 } else { -2.0 }, -3.6, 9.0), free);
            (vaulting(hand, gone / end.max(0.1)).seen_from(&tipped, frame), air)
        }
        Mode::Wall { out, side: 0.0, .. } => {
            let tipped = frame.tipped(out, 0.12);
            (up_wall(gait.phase, 2.9).seen_from(&tipped, frame), air)
        }
        Mode::Wall { out, .. } => {
            let tipped = Frame { at: frame.at - (out * 1.7).at_height(0.0), ..*frame }.tipped(out, 0.42);
            let near = usize::from(out.dot(ahead.perpendicular()) < 0.0);
            (along_wall(gait.style, runner.vel.length(), gait.phase, near).seen_from(&tipped, frame), air)
        }
        Mode::Swing { bar, along, side, angle, speed } => {
            let Some(bar) = place.ledges.bar(bar) else {
                return (flying(0.0, 0, 0.0, 0), air);
            };
            let way = bar.across * side;
            let tipped = frame.tipped(way, -angle);
            let under = tipped.way(vec3(0.0, 0.0, RUNNER.reach));
            let tipped = Frame { at: bar.at(along) + runner.slack - under, ..tipped };
            let hands = bar_hands(bar, along, way, runner.slack).map(|at| tipped.place_in(at));
            (swinging(hands, speed, runner.stride).seen_from(&tipped, frame), air)
        }
        Mode::Dive { .. } | Mode::Crawl { .. } | Mode::Under { .. } => (pose_dive::target(runner, place, frame), air),
        Mode::Slide { .. } | Mode::Roll { .. } | Mode::Down { .. } | Mode::Rise { .. } => (pose_low::target(runner, frame), air),
    }
}
