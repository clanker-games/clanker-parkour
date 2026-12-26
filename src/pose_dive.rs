//! How a body is held that goes head first or feet first through something, or lies on
//! its front. [`crate::pose::target`] asks for them.

use engine::prelude::*;

use crate::dive::{DIVE, FLAT};
use crate::geom::{lerp, unit};
use crate::pose::{Frame, Pose, SPINE, ease, foot, standing};
use crate::runner::{Mode, Place, Runner};
use crate::under::MIDDLE;

const SIDES: [f32; 2] = [-1.0, 1.0];

/// Head first, going `along` over the ground and `up`, `step` steps in. The body lies along
/// the way it came, legs where the chest was, so that what lets the one through lets
/// the others: over a sill they are still down behind as the hands go up over it, and up
/// behind as the hands go for the ground.
fn diving(along: f32, up: f32, gravity: f32, step: u32) -> Pose {
    let along = along.max(26.0);
    let slope = (up / along).clamp(-1.1, 0.7);
    let bend = (0.5 * gravity / (along * along)).min(0.05);
    let middle = (DIVE.lift + DIVE.height) * 0.5;
    let way = |s: f32| vec3(s, 0.0, middle + slope * s - bend * s * s);
    // Each part as far from the last as bones are long, along that.
    let on = |from: Vec3, s: f32, long: f32| from + unit(way(s) - from) * long;
    let neck = way(1.5);
    let hips = on(neck, -4.0, SPINE);
    let fore = unit(neck - hips);
    let square = unit(vec3(-fore.z, 0.0, fore.x));
    let mut pose = Pose::trunk(hips, 0.0, 0.0, 0.0, 0.0);
    pose.neck = neck;
    // Looking where it goes.
    pose.crown = unit(fore * 0.6 + square * 0.8);
    pose.face = unit(fore * 0.8 - square * 0.6);
    // Hands out ahead, and to the ground as it comes.
    let falls = ease(10.0, 55.0, -up);
    let kick = trig::sin_cos(step as f32 * 0.35).0 * 0.25;
    for (side, sign) in SIDES.into_iter().enumerate() {
        let hand = neck + fore * (4.6 - falls * 0.4) + vec3(0.0, sign * 1.15, -0.5 - falls * 0.8);
        pose.reach(side, hand, vec3(-0.1, sign, -0.35));
        let knee = way(-7.0);
        let ankle = on(hips, -10.0, 6.75) + vec3(0.0, sign * 0.75, 0.15 + kick * sign);
        pose.step(side, ankle, 0.0);
        let leg = unit(ankle - hips);
        // Toes pointed, soles up.
        pose.feet[side] = unit(leg * 0.9 - square * 0.4);
        pose.knees[side] = unit(square * -1.0 + (knee - hips) * 0.0 + vec3(0.0, 0.2 * sign, 0.0));
    }
    pose
}

/// On one's front, on elbows and knees by turns.
fn crawling(stride: f32) -> Pose {
    let (by, _) = trig::sin_cos(stride * 6.0);
    let middle = (FLAT.lift + FLAT.height) * 0.5 - 1.3;
    let mut pose = Pose::trunk(vec3(-3.6, by * 0.25, middle - 0.1), 0.0, 0.0, by * 0.16, 0.0);
    pose.neck = pose.hips + unit(vec3(1.0, 0.0, 0.17)) * SPINE;
    pose.chest_right = unit(vec3(by * 0.18, 1.0, 0.0));
    pose.crown = unit(vec3(0.85, 0.0, 0.6));
    pose.face = unit(vec3(0.9, 0.0, -0.35));
    for (side, sign) in SIDES.into_iter().enumerate() {
        let on = by * sign;
        pose.reach(side, vec3(4.2 + on * 1.1, sign * 1.7, 0.45), vec3(-0.3, sign, -0.2));
        pose.step(side, vec3(-9.2 - on * 1.0 + on.max(0.0) * 1.6, sign * (1.1 + on.max(0.0) * 0.6), 0.75), 0.0);
        pose.feet[side] = unit(vec3(-0.85, 0.25 * sign, -0.35));
        pose.knees[side] = unit(vec3(0.3, sign, -0.35));
    }
    pose
}

/// Feet first under a bar whose top is at `hands` in the frame, `gone` of the way to where
/// they let go, `under` 0 as the body is under the bar and more past it, in units.
fn shooting(hands: [Vec3; 2], under: f32) -> Pose {
    // Back flat as the chest and the head come through, and up again behind it.
    let back = 1.5 * ease(-7.0, -0.5, under) - 0.75 * ease(6.5, 11.0, under);
    let (sin, cos) = trig::sin_cos(back);
    let spine = vec3(-sin, 0.0, cos);
    let hips = vec3(0.7 * sin, 0.0, MIDDLE - 0.8 * cos - 0.35 * sin);
    let mut pose = Pose::trunk(hips, -back, 0.0, 0.0, 0.0);
    pose.neck = hips + spine * SPINE;
    // Chin down, eyes on the feet.
    pose.crown = unit(spine + vec3(0.5, 0.0, 0.25));
    pose.face = unit(vec3(cos + 0.6, 0.0, sin * 0.45));
    let tuck = ease(-8.0, -3.5, under) * (1.0 - ease(-3.0, 0.5, under));
    for (side, sign) in SIDES.into_iter().enumerate() {
        // Knees up to get over what is below, and then straight.
        let long = 6.6 - 2.0 * tuck;
        let leg = unit(vec3(sin + 0.25 * tuck, 0.0, -cos * 0.95 + 0.06 * sign));
        let ankle = hips + leg * long + vec3(0.0, sign * 0.85, 0.0);
        pose.step(side, ankle, 0.0);
        let sole = foot(0.35);
        pose.feet[side] = unit(vec3(cos, 0.0, sin) * sole.x + leg * -sole.z);
        pose.knees[side] = unit(vec3(cos, 0.15 * sign, sin + 0.2));
        // On the bar for as long as arms are, and then they trail up behind.
        let shoulder = pose.shoulder(side);
        let to = hands[side] - shoulder;
        let far = to.length();
        let held = 1.0 - ease(5.4, 6.4, far);
        let loose = shoulder + unit(vec3(-0.55 * sin, sign * 0.55, 0.75)) * 4.2;
        let reach = shoulder + to * (5.3 / far.max(5.3));
        pose.reach(side, lerp(loose, reach, held), vec3(-0.2, sign, -0.35));
    }
    pose
}

/// Hands and feet that are no more than `deep` in what is there come to it and not through it.
pub(crate) fn stays_over(pose: &mut Pose, place: Place<'_>, frame: &Frame, deep: f32) {
    for p in pose.hands.iter_mut().chain(&mut pose.ankles) {
        let at = frame.place(*p);
        if let Some(floor) = place.solids.floor(at + vec3(0.0, 0.0, deep), deep + 0.5) {
            p.z += (floor.at.z + 0.5 - at.z).max(0.0);
        }
    }
}

/// How one who goes through something is held, in the level frame it is drawn in.
pub(crate) fn target(runner: &Runner, place: Place<'_>, frame: &Frame) -> Pose {
    match runner.mode {
        Mode::Dive { step, .. } => {
            let mut pose = diving(runner.vel.ground().length(), runner.vel.z, 160.0, step);
            stays_over(&mut pose, place, frame, 3.5);
            pose
        }
        Mode::Crawl { .. } => crawling(runner.stride),
        Mode::Under { from, way, edge, top, .. } => {
            let gone = (runner.pos - from).ground().dot(way);
            let bar = (from.ground() + way * (edge + 0.7)).at_height(top + 0.1) + runner.slack;
            let hands = SIDES.map(|sign| frame.place_in(bar + (way.perpendicular() * (sign * 1.9)).at_height(0.0)));
            shooting(hands, gone - edge - 0.7)
        }
        _ => standing(0.0),
    }
}
