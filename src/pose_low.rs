//! How a body is held near the ground: in a slide, rolled up, limp and on its way up
//! again, and in a fall that is past saving. [`crate::pose::target`] asks for them, and [`crate::gait`] blends them in and
//! out like the rest.

use engine::prelude::*;

use crate::fall::{ELBOWS, FEET, HANDS, HEAD, HIPS, KNEES, Limp, SHOULDERS};
use crate::geom::{cross, lerp, unit};
use crate::pose::{BALL, Frame, Pose, SHOULDER_DOWN, SPINE, ease, foot, standing};
use crate::runner::{Mode, Runner};

const SIDES: [f32; 2] = [-1.0, 1.0];

/// Feet first and leaning back, one leg out and the other under it, a hand behind on the
/// ground. `shake` is what the ground does to it.
fn sliding(shake: f32) -> Pose {
    let mut pose = Pose::trunk(vec3(-1.6, 0.0, 1.75), -0.98, 0.06, 0.12, -0.3);
    pose.face = unit(vec3(1.0, 0.0, 0.12));
    pose.crown = unit(vec3(-0.3, 0.0, 1.0));
    pose.step(1, vec3(5.0, 1.0, 1.35 + shake), -0.95);
    pose.knees[1] = vec3(0.1, 0.15, 1.0);
    pose.step(0, vec3(0.2, -1.5, 0.95), 0.75);
    pose.knees[0] = vec3(0.6, -0.8, 0.65);
    pose.reach(0, vec3(-6.4, -5.2, 0.55), vec3(-0.6, -0.7, 0.5));
    pose.reach(1, vec3(-1.2, 4.6, 5.6 + shake * 1.5), vec3(-0.2, 1.0, -0.3));
    pose
}

/// Past saving: flat on the air with the face to the ground, arms and legs out and beating it,
/// which no fall that can be saved looks like.
pub(crate) fn lost(time: u32) -> Pose {
    let mut pose = Pose::trunk(vec3(-2.4, 0.0, LOST_HIGH), 1.5, 0.0, 0.0, 0.0);
    // The back is hollow, and the head up to see it come.
    pose.neck = pose.hips + unit(vec3(1.0, 0.0, 0.16)) * SPINE;
    pose.crown = unit(vec3(0.75, 0.0, 0.7));
    pose.face = unit(vec3(0.75, 0.0, -0.65));
    for (side, sign) in SIDES.into_iter().enumerate() {
        let (beat, sway) = trig::sin_cos(time as f32 * 0.6 + std::f32::consts::PI * side as f32);
        let shoulder = pose.shoulder(side);
        pose.reach(side, shoulder + vec3(2.0 + sway * 0.7, sign * 3.8, 1.5 + beat * 1.2), vec3(-0.6, sign * 0.5, -0.5));
        pose.step(side, pose.hips + vec3(-5.2, sign * (2.9 + sway * 0.4), 1.7 - beat * 1.2), 0.0);
        pose.feet[side] = unit(vec3(-0.9, 0.3 * sign, 0.35));
        // Ahead as well, as the knees of one who stands: a body goes limp from here.
        pose.knees[side] = unit(vec3(0.9, sign * 0.45, -0.7));
    }
    pose
}
/// How high over where feet would be that is: as low as a body lies as it hits the ground.
const LOST_HIGH: f32 = 4.4;

/// Rolled up small, about the place it turns round.
fn ball() -> Pose {
    let mut pose = Pose::trunk(vec3(-1.5, 0.0, -1.7), 0.42, 0.0, 0.0, 0.0);
    pose.face = unit(vec3(0.75, 0.0, -1.0));
    pose.crown = unit(vec3(1.0, 0.0, 0.75));
    for (side, sign) in SIDES.into_iter().enumerate() {
        pose.step(side, vec3(0.4, sign * 1.0, -2.7), 0.35);
        pose.knees[side] = vec3(1.0, 0.25 * sign, 0.45);
        pose.reach(side, vec3(2.5, sign * 1.5, -1.0), vec3(0.1, sign, -0.1));
    }
    pose
}
/// How high over the ground that is.
const BALL_HIGH: f32 = 4.0;

/// A share `gone` of the way through a roll: down on to a shoulder, over, and up on the feet.
fn rolling(gone: f32, frame: &Frame) -> Pose {
    let turn = std::f32::consts::TAU * ease(-0.12, 0.92, gone).clamp(0.0, 1.0);
    let (sin, cos) = trig::sin_cos(turn);
    let (fore, up) = (frame.fore * cos - frame.up * sin, frame.up * cos + frame.fore * sin);
    // Over a shoulder and not the head: askew, most as it is upside down.
    let aside = 0.32 * (1.0 - cos) * 0.5;
    let right = unit(frame.right + fore * aside);
    let middle = frame.at + frame.up * BALL_HIGH;
    let turned = Frame { at: middle, fore: cross(right, up), right, up };
    let rolled = ball().seen_from(&turned, frame);
    // Feet reach for the ground as it ends, and the body comes up over them.
    let mut low = kneeling();
    low.hips.z += 0.6;
    rolled.toward(&low, ease(0.78, 1.0, gone))
}

/// Half way up: a knee and both hands on the ground.
fn kneeling() -> Pose {
    let mut pose = Pose::trunk(vec3(-1.2, 0.0, 3.9), 0.85, 0.0, 0.1, 0.0);
    pose.face = unit(vec3(1.0, 0.0, -0.25));
    pose.step(0, vec3(0.9, -1.3, BALL.1), 0.0);
    pose.knees[0] = vec3(1.0, -0.4, 0.6);
    pose.step(1, vec3(-3.4, 1.2, 1.3), 1.15);
    pose.knees[1] = vec3(0.6, 0.15, -0.8);
    for (side, sign) in SIDES.into_iter().enumerate() {
        pose.reach(side, vec3(3.6, sign * 2.5, 1.0), vec3(-0.5, sign * 0.8, 0.2));
    }
    pose
}

/// As the joints of a limp body are.
fn limp(limp: &Limp, frame: &Frame) -> Pose {
    let at = |k: usize| frame.place_in(limp.at[k]);
    let two = |pair: [usize; 2]| pair.map(at);
    let (hips, shoulders) = (two(HIPS), two(SHOULDERS));
    let (elbows, hands, knees, feet) = (two(ELBOWS), two(HANDS), two(KNEES), two(FEET));
    let (hip, shoulder) = (lerp(hips[0], hips[1], 0.5), lerp(shoulders[0], shoulders[1], 0.5));
    let spine = unit(shoulder - hip);
    let neck = shoulder + spine * SHOULDER_DOWN;
    let right = unit(shoulders[1] - shoulders[0]);
    let fore = unit(cross(right, spine));
    let crown = unit(unit(at(HEAD) - neck) + spine * 0.4);
    let mut pose = Pose::trunk(hip, 0.0, 0.0, 0.0, 0.0);
    (pose.neck, pose.hands, pose.ankles) = (neck, hands, feet);
    (pose.hip_right, pose.chest_right) = (unit(hips[1] - hips[0]), right);
    (pose.crown, pose.face) = (crown, unit(cross(right, crown)));
    for side in 0..2 {
        // Where a limb is bent, that way, and else as it is made to.
        let bent = |a: Vec3, b: Vec3, c: Vec3, or: Vec3| {
            let by = b - (a + c) * 0.5;
            let way = by + or * (0.4 - by.length()).max(0.02);
            // Square to the limb: one that points along it turns it right over at a touch.
            let limb = unit(c - a);
            unit(way - limb * way.dot(limb))
        };
        pose.elbows[side] = bent(shoulders[side], elbows[side], hands[side], fore * -1.0);
        pose.knees[side] = bent(hips[side], knees[side], feet[side], fore);
        // Square to the shin, a little pointed.
        let shin = unit(knees[side] - feet[side]);
        let toe = unit(fore - shin * fore.dot(shin));
        let flat = foot(0.45);
        pose.feet[side] = unit(toe * flat.x + shin * flat.z);
    }
    pose
}

/// How a runner who is low is held, in the level frame it is drawn in.
pub(crate) fn target(runner: &Runner, frame: &Frame) -> Pose {
    match runner.mode {
        Mode::Slide { tilt, .. } => {
            let fast = (runner.vel.ground().length() / 60.0).min(1.0);
            let shake = trig::sin_cos(runner.stride * 9.0).0 * 0.12 * fast;
            let tipped = frame.tipped(Vec2::from_angle(runner.heading), -tilt);
            sliding(shake).seen_from(&tipped, frame)
        }
        Mode::Roll { step, steps } => rolling(step as f32 / steps.max(1) as f32, frame),
        Mode::Rise { step, steps } => {
            let gone = step as f32 / steps.max(1) as f32;
            // Hips come up first, so that no knee is under the ground on the way.
            let mut low = kneeling();
            let up = vec3(0.0, 0.0, 1.1 * (1.0 - ease(0.35, 0.8, gone)));
            (low.hips, low.neck) = (low.hips + up, low.neck + up);
            low.toward(&standing(0.0), ease(0.35, 1.0, gone))
        }
        _ => match &runner.limp {
            Some(body) => limp(body, frame),
            None => standing(0.0),
        },
    }
}

