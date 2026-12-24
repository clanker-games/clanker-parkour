//! A runner as drawn: a figure of blocks whose hands are on the ledge it holds.
//! It holds no state: everything is told from the [`Runner`].

use engine::prelude::*;

use crate::geom::{cross, lerp, unit};
use crate::ledge::Ledges;
use crate::runner::{Mode, RUNNER, Runner, WayEnd, hold};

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

/// Where a runner's feet are drawn from and how the body is turned about them.
fn stance(runner: &Runner, ledges: &Ledges, pos: Vec3, ahead: Vec2) -> (Vec3, Turn3) {
    let facing = Turn3::about_z(runner.heading);
    // The head goes `angle` toward `way`, the feet staying.
    let toward = |way: Vec2, angle: f32| Turn3::about(vec3(-way.y, way.x, 0.0), angle) * facing;
    match runner.mode {
        Mode::Swing { bar, along, side, angle, .. } => {
            let Some(bar) = ledges.bar(bar) else {
                return (pos, facing);
            };
            let frame = toward(bar.across * side, -angle);
            (bar.at(along) + runner.slack - frame.apply(vec3(0.0, 0.0, RUNNER.reach)), frame)
        }
        Mode::Wall { out, side, .. } => {
            let angle = if side == 0.0 { 0.16 } else { 0.38 };
            (pos - (out * if side == 0.0 { 0.2 } else { 1.6 }).at_height(0.0), toward(out, angle))
        }
        Mode::Vault { from, edge, end, .. } => {
            // Over on to the hand, most as the body is over the edge.
            let gone = (pos - from).ground().length();
            let share = if gone < edge { gone / edge.max(0.1) } else { 1.0 - (gone - edge) / (end - edge).max(0.1) };
            (pos, toward(-ahead.perpendicular(), 0.6 * share.clamp(0.0, 1.0)))
        }
        _ => (pos, facing),
    }
}

/// Draws a runner, or of one's own seen through its eyes only the arms.
pub fn draw(d: &mut DrawList, runner: &Runner, ledges: &Ledges, seat: usize, whole: bool) {
    let tag = seat as u32;
    let shirt = SHIRTS[seat % SHIRTS.len()];
    let pos = runner.shown();
    let ahead = Vec2::from_angle(runner.heading);
    // The body's own way up and where its feet are from: straight, but for one who
    // swings, goes over something or has feet on a wall.
    let (foot, frame) = stance(runner, ledges, pos, ahead);
    let (fore, right, up) =
        (frame.apply(vec3(1.0, 0.0, 0.0)), frame.apply(vec3(0.0, 1.0, 0.0)), frame.apply(vec3(0.0, 0.0, 1.0)));
    let at = |forward: f32, side: f32, z: f32| foot + fore * forward + right * side + up * z;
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
    let mut knees = fore;
    let elbows = fore * -1.0 - up * 0.4;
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
                *foot = *foot + fore * (phase * 4.2 * pace) + up * (lift.max(0.0) * 3.0 * pace);
                let hand = &mut hands[side];
                *hand = *hand + fore * (lean - phase * 3.6 * pace) + up * (pace * 1.6);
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
        Mode::Vault { from, way, edge, top, .. } => {
            // One hand on it, and both legs past the other side of the body.
            let on = (from.ground() + way * (edge + 0.7) - ahead.perpendicular() * 1.6).at_height(top + 0.3);
            let near = ((pos - on).ground().length() - 4.0).max(0.0) / 6.0;
            hands = [lerp(on, at(3.0, -2.8, 9.0), near.min(1.0)), at(-1.0, 4.4, 11.0)];
            feet = [at(1.6, 2.6, 3.4), at(-2.4, 1.8, 2.8)];
        }
        Mode::Wall { side, .. } => {
            let (_, lift) = trig::sin_cos(runner.stride);
            for (index, foot) in feet.iter_mut().enumerate() {
                let sign = if index == 0 { 1.0 } else { -1.0 };
                *foot = if side == 0.0 {
                    // Toes on the wall, one over the other.
                    at(1.9, sign * -1.2, 2.6 + sign * swing * 2.6)
                } else {
                    at(sign * swing * 4.6, sign * -0.9, 0.6 + (lift * sign).max(0.0) * 2.8)
                };
            }
            hands = if side == 0.0 {
                [at(2.4, -2.4, 14.6 - swing), at(2.4, 2.4, 14.6 + swing)]
            } else {
                // The near hand is on the wall, and the far one out.
                let near = at(1.6, side * 3.6, 12.0);
                let far = at(0.6 - swing * 2.0, side * -5.2, 10.4);
                if side > 0.0 { [far, near] } else { [near, far] }
            };
        }
        Mode::Swing { bar, along, speed, .. } => {
            if let Some(bar) = ledges.bar(bar) {
                let p = bar.at(along) + runner.slack;
                let (step, _) = trig::sin_cos(runner.stride * 1.6);
                let way = unit(bar.b - bar.a);
                let way = if way.ground().dot(ahead.perpendicular()) < 0.0 { way * -1.0 } else { way };
                hands = [-1.0, 1.0].map(|sign: f32| p + way * (sign * (1.9 + step * 0.5)) + vec3(0.0, 0.0, 0.1));
            }
            // Legs go before the body on the way out, and after it on the way back.
            let kick = (speed / 40.0).clamp(-1.0, 1.0);
            feet = [at(kick * 3.4 - 0.2, -1.1, 0.7 + kick.abs() * 0.8), at(kick * 3.0 + 0.5, 1.1, 0.4 + kick.abs() * 0.8)];
        }
    }

    for (side, hand) in hands.into_iter().enumerate() {
        let sign = if side == 0 { -1.0 } else { 1.0 };
        let shoulder = at(lean, 2.7 * sign, SHOULDER);
        let (elbow, hand) = bend(shoulder, hand, UPPER_ARM, LOWER_ARM, elbows + right * (sign * 0.6));
        bone(d, shoulder, elbow, 1.4, shirt, tag);
        bone(d, elbow, hand, 1.1, SKIN, tag);
    }
    if !whole {
        return;
    }
    for (side, foot) in feet.into_iter().enumerate() {
        let sign = if side == 0 { -1.0 } else { 1.0 };
        let hip = at(0.0, 1.1 * sign, HIP);
        let (knee, foot) = bend(hip, foot + up * 0.4, THIGH, SHIN, knees);
        bone(d, hip, knee, 1.7, TROUSERS, tag);
        bone(d, knee, foot, 1.4, TROUSERS, tag);
        let toe = foot + fore * 0.6 - up * 0.3;
        d.block(toe, vec3(2.8, 1.5, 1.1), SHOES).orient(frame).tag("runner", tag);
    }
    let (hips, chest) = (at(0.0, 0.0, HIP), at(lean, 0.0, SHOULDER + 0.6));
    let tilt = trig::atan2(lean, SHOULDER + 0.6 - HIP);
    let turn = frame * Turn3::about(vec3(0.0, 1.0, 0.0), tilt);
    d.block(lerp(hips, chest, 0.5), vec3(2.8, 4.6, 6.0), shirt).orient(turn).tag("runner", tag);
    d.block(at(lean * 1.2, 0.0, 13.6), vec3(2.8, 2.6, 2.9), SKIN).orient(frame).tag("runner", tag);
    d.block(at(lean * 1.2 - 0.4, 0.0, 15.0), vec3(3.0, 3.0, 0.9), TROUSERS).orient(frame).tag("runner", tag);
}
