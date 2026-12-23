//! A runner as drawn: a figure of blocks whose hands are on the ledge it holds.
//! It holds no state: everything is told from the [`Runner`].

use engine::prelude::*;

use crate::geom::{cross, lerp, unit};
use crate::ledge::Ledges;
use crate::runner::{Mode, Runner, WayEnd, hold};

const SKIN: Color = Color::hex(0xd9_a0_78);
const TROUSERS: Color = Color::hex(0x3a_42_58);
const SHOES: Color = Color::hex(0xe8_e4_dc);
/// Each seat's shirt.
const SHIRTS: [Color; 4] =
    [Color::hex(0xe8_6a_33), Color::hex(0x3f_7f_e0), Color::hex(0x4f_b0_5a), Color::hex(0xb0_5a_c8)];

const UPPER_ARM: f32 = 3.0;
const LOWER_ARM: f32 = 3.0;
const THIGH: f32 = 3.5;
const SHIN: f32 = 3.6;
const HIP: f32 = 6.8;
const SHOULDER: f32 = 11.4;

/// A block from `a` to `b`.
fn bone(d: &mut DrawList, a: Vec3, b: Vec3, thick: f32, color: Color, tag: u32) {
    let way = b - a;
    let length = way.length();
    if length < 0.01 {
        return;
    }
    let up = vec3(0.0, 0.0, 1.0);
    let axis = cross(up, way);
    let turn = if axis.length() < 1e-3 {
        Turn3::NONE
    } else {
        Turn3::about(unit(axis), trig::atan2(axis.length(), way.z))
    };
    d.block(lerp(a, b, 0.5), vec3(thick, thick, length + thick * 0.4), color).orient(turn).tag("runner", tag);
}

/// The middle joint of a limb from `a` that reaches for `b`, bent toward `pole`,
/// and where the limb ends: at `b`, or as far as it goes.
fn bend(a: Vec3, b: Vec3, upper: f32, lower: f32, pole: Vec3) -> (Vec3, Vec3) {
    let way = b - a;
    let far = way.length().clamp(0.1, upper + lower - 0.01);
    let ahead = unit(way);
    let along = ((far * far + upper * upper - lower * lower) / (2.0 * far)).clamp(-upper, upper);
    let aside = (upper * upper - along * along).max(0.0).sqrt();
    let bent = unit(pole - ahead * pole.dot(ahead));
    (a + ahead * along + bent * aside, a + ahead * far)
}

/// Draws a runner, or of one's own seen through its eyes only the arms.
pub fn draw(d: &mut DrawList, runner: &Runner, ledges: &Ledges, seat: usize, whole: bool) {
    let tag = seat as u32;
    let shirt = SHIRTS[seat % SHIRTS.len()];
    let pos = runner.pos - vec3(0.0, 0.0, runner.sunk);
    let ahead = Vec2::from_angle(runner.heading);
    let right = ahead.perpendicular();
    let at = |forward: f32, side: f32, z: f32| pos + (ahead * forward + right * side).at_height(z);
    let speed = runner.vel.ground().length();
    let pace = (speed / 50.0).min(1.2);
    let (swing, _) = trig::sin_cos(runner.stride);
    let lean = match runner.mode {
        Mode::Ground | Mode::Air => pace * 1.4,
        _ => 0.0,
    };

    // Where hands and feet go, the left and then the right.
    let mut hands = [at(0.8, -2.6, 6.4), at(0.8, 2.6, 6.4)];
    let mut feet = [at(0.0, -1.1, 0.5), at(0.0, 1.1, 0.5)];
    let mut knees = ahead.at_height(0.0);
    let elbows = (ahead * -1.0).at_height(-0.4);
    let grips = |place: Option<(Vec3, Vec2)>, apart: f32| {
        place.map(|(p, out)| {
            let along = -out.perpendicular();
            [-apart, apart].map(|side| p + (along * side - out * 0.5).at_height(0.3))
        })
    };
    match runner.mode {
        Mode::Ground => {
            for (side, foot) in feet.iter_mut().enumerate() {
                let phase = if side == 0 { swing } else { -swing };
                let (_, lift) = trig::sin_cos(runner.stride + if side == 0 { 0.0 } else { std::f32::consts::PI });
                *foot = *foot + (ahead * (phase * 4.2 * pace)).at_height(lift.max(0.0) * 3.0 * pace);
                let hand = &mut hands[side];
                *hand = *hand + (ahead * (lean - phase * 3.6 * pace)).at_height(pace * 1.6);
            }
        }
        Mode::Air => {
            let up = (runner.vel.z / 40.0).clamp(-1.0, 1.0);
            feet = [at(-1.5, -1.2, 1.6 + up), at(2.4, 1.2, 2.6 + up)];
            hands = [at(2.6, -3.2, 12.0 + 2.5 * up), at(2.6, 3.2, 12.0 + 2.5 * up)];
        }
        Mode::Hang { ledge, along, round } => {
            let (step, _) = trig::sin_cos(runner.stride * 1.6);
            hands = grips(hold(ledges, ledge, along, round), 2.0 + step * 0.6).unwrap_or(hands);
            feet = [at(1.6, -1.2 - step * 0.5, 1.6), at(1.6, 1.2 + step * 0.5, 0.9)];
        }
        Mode::Way { step, steps, end, .. } => {
            let share = step as f32 / steps as f32;
            let (id, along) = match end {
                WayEnd::Hang { ledge, along } => (ledge, Some(along)),
                WayEnd::Stand { ledge } => (ledge, None),
            };
            if let Some(ledge) = ledges.get(id) {
                let along = along.unwrap_or_else(|| ledge.nearest(pos.ground()));
                hands = grips(hold(ledges, id, along, 0.0), 2.0).unwrap_or(hands);
                if matches!(end, WayEnd::Stand { .. }) {
                    // A knee comes up, then the feet are under it.
                    feet[1] = at(1.5, 1.4, 1.0 + 4.0 * (1.0 - share));
                    knees = ahead.at_height(0.6);
                }
            }
        }
    }

    for (side, hand) in hands.into_iter().enumerate() {
        let sign = if side == 0 { -1.0 } else { 1.0 };
        let shoulder = at(lean, 2.7 * sign, SHOULDER);
        let (elbow, hand) = bend(shoulder, hand, UPPER_ARM, LOWER_ARM, elbows + (right * (sign * 0.6)).at_height(0.0));
        bone(d, shoulder, elbow, 1.4, shirt, tag);
        bone(d, elbow, hand, 1.1, SKIN, tag);
    }
    if !whole {
        return;
    }
    for (side, foot) in feet.into_iter().enumerate() {
        let sign = if side == 0 { -1.0 } else { 1.0 };
        let hip = at(0.0, 1.1 * sign, HIP);
        let (knee, foot) = bend(hip, foot + vec3(0.0, 0.0, 0.4), THIGH, SHIN, knees);
        bone(d, hip, knee, 1.7, TROUSERS, tag);
        bone(d, knee, foot, 1.4, TROUSERS, tag);
        let toe = foot + (ahead * 0.6).at_height(-0.3);
        d.block(toe, vec3(2.8, 1.5, 1.1), SHOES).turn(runner.heading).tag("runner", tag);
    }
    let (hips, chest) = (at(0.0, 0.0, HIP), at(lean, 0.0, SHOULDER + 0.6));
    let tilt = trig::atan2(lean, chest.z - hips.z);
    let turn = Turn3::about_z(runner.heading) * Turn3::about(vec3(0.0, 1.0, 0.0), tilt);
    d.block(lerp(hips, chest, 0.5), vec3(2.8, 4.6, 6.0), shirt).orient(turn).tag("runner", tag);
    d.block(at(lean * 1.2, 0.0, 13.6), vec3(2.8, 2.6, 2.9), SKIN).turn(runner.heading).tag("runner", tag);
    d.block(at(lean * 1.2 - 0.4, 0.0, 15.0), vec3(3.0, 3.0, 0.9), TROUSERS).turn(runner.heading).tag("runner", tag);
}
