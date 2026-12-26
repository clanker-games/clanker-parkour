//! A runner as drawn: a [`Pose`] made into [`Joints`], each bone as long as it is, and
//! the parts of a body on them. It holds no state.

use engine::prelude::*;

use crate::gait::Gait;
use crate::geom::{cross, unit};
use crate::look::{Look, Worn};
use crate::pose::{BALL, FOOT, FOREARM, Frame, HIP_OUT, Pose, SHIN, SPINE, THIGH, UPPER_ARM};
use crate::runner::{Mode, Runner};

/// How far under the eye, and behind it, the neck of one's own arms is held.
const UNDER: f32 = 1.6;
const BEHIND: f32 = 0.6;

/// Where every joint of a body is in the scene, for whatever moves it: a [`Pose`], or
/// bodies that fall. Pairs are the left one and then the right.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Joints {
    pub hips: Vec3,
    /// The foot of the neck.
    pub neck: Vec3,
    /// From the left hip to the right, and the left shoulder to the right.
    pub hip_right: Vec3,
    pub chest_right: Vec3,
    /// Where the face looks, and the way up through the head.
    pub face: Vec3,
    pub crown: Vec3,
    pub shoulders: [Vec3; 2],
    pub elbows: [Vec3; 2],
    pub wrists: [Vec3; 2],
    pub hip_joints: [Vec3; 2],
    pub knees: [Vec3; 2],
    pub ankles: [Vec3; 2],
    /// The way from each ankle to the ball of its foot.
    pub feet: [Vec3; 2],
}

/// The middle joint of a limb from `a` that reaches for `b`, bent toward `pole`, and
/// where the limb ends: at `b`, or as far as it goes.
fn bend(a: Vec3, b: Vec3, upper: f32, lower: f32, pole: Vec3) -> (Vec3, Vec3) {
    let way = b - a;
    let far = way.length().clamp((upper - lower).abs() + 0.3, upper + lower - 0.01);
    let ahead = unit(way);
    let along = ((far * far + upper * upper - lower * lower) / (2.0 * far)).clamp(-upper, upper);
    let aside = (upper * upper - along * along).max(0.0).sqrt();
    let bent = unit(pole - ahead * pole.dot(ahead));
    (a + ahead * along + bent * aside, a + ahead * far)
}

impl Joints {
    /// A pose in the scene, with every bone as long as it is.
    pub fn of(pose: &Pose, frame: &Frame) -> Joints {
        let spine = unit(pose.neck - pose.hips);
        let square = |right: Vec3| unit(right - spine * right.dot(spine));
        let pose = Pose { neck: pose.hips + spine * SPINE, chest_right: square(pose.chest_right), ..*pose };
        let hip_right = unit(pose.hip_right);
        let arms = [0, 1].map(|side| {
            let from = pose.shoulder(side);
            (from, bend(from, pose.hands[side], UPPER_ARM, FOREARM, pose.elbows[side]))
        });
        let legs = [-1.0, 1.0].map(|sign: f32| {
            let side = usize::from(sign > 0.0);
            let from = pose.hips + hip_right * (sign * HIP_OUT);
            (from, bend(from, pose.ankles[side], THIGH, SHIN, pose.knees[side]))
        });
        let place = |p: Vec3| frame.place(p);
        let way = |v: Vec3| frame.way(v);
        Joints {
            hips: place(pose.hips),
            neck: place(pose.neck),
            hip_right: way(hip_right),
            chest_right: way(pose.chest_right),
            face: way(unit(pose.face)),
            crown: way(unit(pose.crown)),
            shoulders: arms.map(|arm| place(arm.0)),
            elbows: arms.map(|arm| place(arm.1.0)),
            wrists: arms.map(|arm| place(arm.1.1)),
            hip_joints: legs.map(|leg| place(leg.0)),
            knees: legs.map(|leg| place(leg.1.0)),
            ankles: legs.map(|leg| place(leg.1.1)),
            feet: pose.feet.map(|foot| way(unit(foot))),
        }
    }
}

/// A turn that has a thing's own z go `up` and its y as near to `right` as that lets it.
pub(crate) fn turned(up: Vec3, right: Vec3) -> Turn3 {
    let z = unit(up);
    let x = unit(cross(right, z));
    let y = cross(z, x);
    // The quaternion of the three, by its largest part.
    let m = [[x.x, y.x, z.x], [x.y, y.y, z.y], [x.z, y.z, z.z]].map(|row| row.map(f64::from));
    let trace = m[0][0] + m[1][1] + m[2][2];
    if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        return Turn3::new((m[2][1] - m[1][2]) / s, (m[0][2] - m[2][0]) / s, (m[1][0] - m[0][1]) / s, s / 4.0);
    }
    if m[0][0] > m[1][1] && m[0][0] > m[2][2] {
        let s = (1.0 + m[0][0] - m[1][1] - m[2][2]).sqrt() * 2.0;
        return Turn3::new(s / 4.0, (m[0][1] + m[1][0]) / s, (m[0][2] + m[2][0]) / s, (m[2][1] - m[1][2]) / s);
    }
    if m[1][1] > m[2][2] {
        let s = (1.0 + m[1][1] - m[0][0] - m[2][2]).sqrt() * 2.0;
        return Turn3::new((m[0][1] + m[1][0]) / s, s / 4.0, (m[1][2] + m[2][1]) / s, (m[0][2] - m[2][0]) / s);
    }
    let s = (1.0 + m[2][2] - m[0][0] - m[1][1]).sqrt() * 2.0;
    Turn3::new((m[0][2] + m[2][0]) / s, (m[1][2] + m[2][1]) / s, s / 4.0, (m[1][0] - m[0][1]) / s)
}

/// The way up out of a shoe, by the way from its ankle to the ball of its foot.
fn shoe_up(foot: Vec3, right: Vec3) -> Vec3 {
    unit(cross(foot, right)) * (BALL.0 / FOOT) - foot * (BALL.1 / FOOT)
}

/// Draws a runner of a look.
pub fn draw(d: &mut DrawList, runner: &Runner, gait: &Gait, look: &Look, seat: usize) {
    body(d, &Joints::of(&gait.shown, &gait.frame(runner)), &look.worn(), seat, true);
}

/// Draws the arms of the one whose eye `eye` is. It takes up what is sudden (`src/camera.rs`),
/// so in a quick move the shoulders of the figure are over it or before it, and a sleeve would
/// be all there is to see: they are held under it and behind it, as far as it is off the
/// `head`. Hands go down with them but for those that hold something.
pub fn arms(d: &mut DrawList, runner: &Runner, gait: &Gait, look: &Look, seat: usize, (head, eye): (Vec3, Vec3)) {
    let frame = gait.frame(runner);
    let mut pose = gait.shown;
    let (neck, off) = (frame.place(pose.neck) - eye, head - eye);
    let ahead = Vec2::from_angle(gait.facing).at_height(0.0);
    let over = (neck.z + UNDER).clamp(0.0, off.z.max(0.0));
    let before = (neck.dot(ahead) + BEHIND).clamp(0.0, off.dot(ahead).max(0.0));
    let back = frame.way_in(ahead * -before - vec3(0.0, 0.0, over));
    (pose.neck, pose.hips) = (pose.neck + back, pose.hips + back);
    let least = match runner.mode {
        Mode::Swing { .. } | Mode::Hang { .. } | Mode::Way { .. } | Mode::Under { .. } => f32::INFINITY,
        // Never into what is under them.
        Mode::Vault { top, .. } => top + 0.6,
        _ => f32::NEG_INFINITY,
    };
    for hand in &mut pose.hands {
        let high = frame.place(*hand).z;
        *hand = *hand - frame.way_in(vec3(0.0, 0.0, (high - least).clamp(0.0, off.z.max(0.0))));
    }
    body(d, &Joints::of(&pose, &frame), &look.worn(), seat, false);
}

/// Draws a body by its joints.
pub fn body(d: &mut DrawList, joints: &Joints, worn: &Worn, seat: usize, whole: bool) {
    each(joints, worn, whole, |name, at, turn| d.solid(name, at).orient(turn).tag("runner", seat as u32));
}

/// Draws the one who shows how a move goes: it gives light, and casts no shadow.
pub fn ghost(d: &mut DrawList, joints: &Joints) {
    each(joints, &crate::look::GHOST, true, |name, at, turn| d.solid(name, at).orient(turn).no_shadow().shine(0.55).tag("ghost", 0));
}

/// Every solid of a body, with its place and its turn.
fn each(joints: &Joints, worn: &Worn, whole: bool, mut put: impl FnMut(&'static str, Vec3, Turn3)) {
    let mut put_all = |names: &[Option<&'static str>], at: Vec3, up: Vec3, right: Vec3| {
        let turn = turned(up, right);
        for name in names.iter().flatten() {
            put(name, at, turn);
        }
    };
    for side in 0..2 {
        let (shoulder, elbow, wrist) = (joints.shoulders[side], joints.elbows[side], joints.wrists[side]);
        // Square to the bend of the arm, so its muscles and the thumb are where it bends to.
        let across = across(shoulder, elbow, wrist, joints.chest_right, 1.0);
        put_all(&worn.upper_arm, shoulder, shoulder - elbow, across);
        put_all(&worn.forearm, elbow, elbow - wrist, across);
        put_all(&worn.hand, wrist, elbow - wrist, across);
    }
    if !whole {
        return;
    }
    for side in 0..2 {
        let (hip, knee, ankle) = (joints.hip_joints[side], joints.knees[side], joints.ankles[side]);
        let across = across(hip, knee, ankle, joints.hip_right, -1.0);
        put_all(&[Some(worn.thigh)], hip, hip - knee, across);
        put_all(&worn.shin, knee, knee - ankle, across);
        let right = unit(across - joints.feet[side] * across.dot(joints.feet[side]));
        put_all(&[Some(worn.shoe)], ankle, shoe_up(joints.feet[side], right), right);
    }
    let up = unit(joints.neck - joints.hips);
    put_all(&[Some(worn.chest)], joints.neck, up, joints.chest_right);
    put_all(&[Some(worn.hips)], joints.hips, up, joints.hip_right);
    put_all(&worn.head, joints.neck, joints.crown, unit(cross(joints.crown, joints.face)));
}

/// The way across a limb that bends from `a` over `b` to `c`, its far end `forward` of
/// the bend for 1 and behind it for −1, or `right` where it is straight.
fn across(a: Vec3, b: Vec3, c: Vec3, right: Vec3, forward: f32) -> Vec3 {
    let bent = cross(b - a, c - b) * -forward;
    let sure = (bent.length() / 3.0).min(1.0);
    unit(unit(right) * (1.0 - sure) + unit(bent) * sure)
}
