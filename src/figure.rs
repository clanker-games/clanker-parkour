//! A runner as drawn: a [`Pose`] made into [`Joints`], each bone as long as it is, and
//! the parts of a body on them. It holds no state.

use engine::prelude::*;

use crate::gait::Gait;
use crate::geom::{cross, lerp, unit};
use crate::pose::{BALL, FOOT, FOREARM, Frame, HIP_OUT, Pose, SHIN, SPINE, THIGH, UPPER_ARM};
use crate::runner::Runner;

const SKIN: Color = Color::hex(0xd9_a0_78);
const TROUSERS: Color = Color::hex(0x3a_42_58);
const SHOES: Color = Color::hex(0xe8_e4_dc);
/// Each seat's shirt.
const SHIRTS: [Color; 4] =
    [Color::hex(0xe8_6a_33), Color::hex(0x3f_7f_e0), Color::hex(0x4f_b0_5a), Color::hex(0xb0_5a_c8)];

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
fn turned(up: Vec3, right: Vec3) -> Turn3 {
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

/// The ways ahead and up of a shoe, by the way from its ankle to the ball of its foot.
fn shoe(foot: Vec3, right: Vec3) -> (Vec3, Vec3) {
    let (ahead, down) = (BALL.0 / FOOT, BALL.1 / FOOT);
    let over = unit(cross(foot, right));
    (foot * ahead + over * down, over * ahead - foot * down)
}

/// Draws a runner, or of one's own seen through its eyes only the arms.
pub fn draw(d: &mut DrawList, runner: &Runner, gait: &Gait, seat: usize, whole: bool) {
    body(d, &Joints::of(&gait.shown, &gait.frame(runner)), seat, whole);
}

/// Draws a body by its joints.
pub fn body(d: &mut DrawList, joints: &Joints, seat: usize, whole: bool) {
    let tag = seat as u32;
    let shirt = SHIRTS[seat % SHIRTS.len()];
    let mut bone = |a: Vec3, b: Vec3, right: Vec3, thick: f32, more: f32, color: Color| {
        let long = (b - a).length();
        d.block(lerp(a, b, 0.5), vec3(thick, thick, long + more), color).orient(turned(a - b, right)).tag("runner", tag);
    };
    for side in 0..2 {
        bone(joints.shoulders[side], joints.elbows[side], joints.chest_right, 1.4, 0.5, shirt);
        bone(joints.elbows[side], joints.wrists[side], joints.chest_right, 1.1, 0.5, SKIN);
        let on = unit(joints.wrists[side] - joints.elbows[side]);
        bone(joints.wrists[side], joints.wrists[side] + on * 0.8, joints.chest_right, 1.2, 0.0, SKIN);
    }
    if !whole {
        return;
    }
    for side in 0..2 {
        bone(joints.hip_joints[side], joints.knees[side], joints.hip_right, 1.8, 0.6, TROUSERS);
        bone(joints.knees[side], joints.ankles[side], joints.hip_right, 1.4, 0.4, TROUSERS);
    }
    let up = unit(joints.neck - joints.hips);
    bone(joints.neck, joints.hips + up * 1.0, joints.chest_right, 2.9, 0.0, shirt);
    for side in 0..2 {
        let foot = joints.feet[side];
        let right = unit(joints.hip_right - foot * joints.hip_right.dot(foot));
        let (level, sole) = shoe(foot, right);
        d.block(joints.ankles[side] + level * 0.6 - sole * 0.4, vec3(2.9, 1.5, 0.95), SHOES).orient(turned(sole, right)).tag("runner", tag);
    }
    let across = unit(joints.chest_right);
    d.block(lerp(joints.neck, joints.hips, 0.32), vec3(2.6, 4.4, 3.4), shirt).orient(turned(up, across)).tag("runner", tag);
    d.block(joints.hips, vec3(2.5, 3.4, 2.0), TROUSERS).orient(turned(up, joints.hip_right)).tag("runner", tag);
    let side = unit(cross(joints.crown, joints.face));
    let head = turned(joints.crown, side);
    d.block(joints.neck + joints.crown * 1.8, vec3(2.8, 2.6, 2.9), SKIN).orient(head).tag("runner", tag);
    d.block(joints.neck + joints.crown * 3.3 - joints.face * 0.3, vec3(3.0, 3.0, 0.9), TROUSERS).orient(head).tag("runner", tag);
}
