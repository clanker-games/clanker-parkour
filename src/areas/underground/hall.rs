//! The hall: round, under a dome, with an arch to each line and stairs down its middle from the
//! gallery one comes in on.

use super::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// How far its walls are from its middle, how many pieces they are of, how high they are and how
/// high the dome is over the floor.
const FAR: f32 = 112.0;
const SIDES: usize = 24;
const WALLS: f32 = 66.0;
const DOME: f32 = 102.0;
/// How high the gallery is, how far in it comes and how far round it goes to each side.
pub const GALLERY: f32 = 46.0;
const IN: f32 = 82.0;
const ROUND: f32 = 0.42;
/// How far from the middle an arch's wall is, and how thick it is.
const ARCH: f32 = 107.0;
const THICK: f32 = 8.0;
/// How wide and how high a door of the twin line is.
const DOOR: (f32, f32) = (24.0, 27.0);
/// How far from the middle a line's own tunnel begins.
pub const OUT: f32 = 121.0;

/// The way out to each line, as an angle.
pub const GOLD: f32 = PI;
pub const TEAL: f32 = PI / 3.0;
pub const NIGHT: f32 = PI * 2.0 / 3.0;
pub const WORKS: f32 = -FRAC_PI_2;
pub const CIRCLE: f32 = -PI / 4.0;
pub const GREEN: f32 = -PI * 3.0 / 4.0;
/// The doors of the twin line, out of the hall and back into it.
pub const TWIN: f32 = PI / 6.0;
pub const TWIN_IN: f32 = -PI / 12.0;
/// The way to the hole high in the wall that the circle line comes back by.
pub const HOLE: f32 = PI * 5.0 / 6.0;

/// The stairs from the plaza by the home, whose landing is at the gallery.
pub const GATE: Gate = Gate { at: vec2(366.0, 46.0), turn: 1, deep: -HALL.z - GALLERY, on: 366.0 - HALL.x - FAR, color: paint::GOLD };

/// The mouth of a tunnel, as wide as its line is.
pub const SIZE: Size = Size { half: 28.0, wall: 30.0, high: 58.0 };

pub(super) fn build(works: &mut Works) {
    round(works);
    let lines = [(GOLD, paint::GOLD, 1), (TEAL, paint::TEAL, 2), (NIGHT, paint::BLUE, 3), (WORKS, paint::ORANGE, 2), (CIRCLE, paint::BRICK, 2), (GREEN, paint::LEAF, 1)];
    let mut b = works.b(HALL, 0.0);
    // The wall between the arches, and over the way in from the stairs.
    let wide = 2.0 * (FAR + THICK) * trig::tan(PI / SIDES as f32);
    for k in 0..SIDES {
        let angle = TAU * k as f32 / SIDES as f32;
        let off = |other: f32| crate::runner::wrapped(angle - other).abs();
        if lines.iter().any(|(line, ..)| off(*line) < 0.3) {
            continue;
        }
        let middle = (Vec2::from_angle(angle) * (FAR + THICK / 2.0)).at_height(0.0);
        let mut panel = |low: f32, high: f32, paint: Color| {
            b.turned(middle + vec3(0.0, 0.0, low), vec3(THICK, wide, high - low), angle, paint);
        };
        // The doors of the twin line go down to the floor.
        panel(-6.0, if [2, 23].contains(&k) { -0.1 } else { 12.0 }, paint::BRICK);
        if [0, 6, 10].contains(&k) {
            // The way in from the stairs, and those the night and the circle line come back by. They
            // are open up to the dome, which goes over the walls.
            panel(12.0, GALLERY, paint::WHITE);
        } else if [2, 23].contains(&k) {
            panel(DOOR.1, WALLS + 6.0, paint::WHITE);
        } else {
            panel(12.0, WALLS + 6.0, paint::WHITE);
        }
        if [2, 23].contains(&k) {
            let side = Vec2::from_angle(angle).perpendicular();
            for hand in [-1.0, 1.0] {
                let beside = (wide - DOOR.0) / 2.0;
                let at = (middle.ground() + side * (hand * (DOOR.0 + beside) / 2.0)).at_height(-0.1);
                b.turned(at, vec3(THICK, beside, DOOR.1 + 0.1), angle, paint::WHITE);
            }
        }
        // A pillar at each seam.
        let seam = angle + PI / SIDES as f32;
        b.turned((Vec2::from_angle(seam) * FAR).at_height(0.0), vec3(5.0, 5.0, WALLS + 4.0), seam, paint::PLASTER);
    }
    // The floor's lines, each to its arch.
    for (angle, color, _) in lines {
        let way = Vec2::from_angle(angle);
        b.plank((way * 34.0).at_height(0.25), (way * OUT).at_height(0.25), 5.0, 0.5, color).hard = false;
    }
    // Beside each arch its color hangs, with a mark for how hard it is: one, two or three.
    for (angle, color, marks) in lines {
        let mut b = b.from(Vec3::ZERO, angle);
        for side in [-37.2, 37.2] {
            b.seen(vec3(ARCH - 0.5, side, 18.0), vec3(0.6, 12.0, 38.0), color);
            b.seen(vec3(ARCH - 0.6, side, 56.0), vec3(1.4, 14.0, 1.4), paint::SLATE);
            for k in 0..marks {
                let z = 50.0 - 8.0 * k as f32;
                b.plank(vec3(ARCH - 0.9, side - 2.6, z - 2.6), vec3(ARCH - 0.9, side + 2.6, z + 2.6), 0.5, 5.0, paint::WHITE).hard = false;
            }
        }
    }
    // The twin line has a door, and what is hung beside an arch is over it.
    {
        let mut b = b.from(Vec3::ZERO, TWIN);
        b.seen(vec3(FAR - 0.4, 0.0, DOOR.1 + 5.0), vec3(0.6, 16.0, 26.0), paint::SAND);
        b.seen(vec3(FAR - 0.6, 0.0, DOOR.1 + 7.0), vec3(0.6, 12.0, 22.0), paint::SLATE);
        for z in [40.0, 50.0] {
            b.plank(vec3(FAR - 1.0, -2.6, z - 2.6), vec3(FAR - 1.0, 2.6, z + 2.6), 0.5, 5.0, paint::WHITE).hard = false;
        }
        for side in [-1.0, 1.0] {
            b.seen(vec3(FAR - 0.3, side * (DOOR.0 / 2.0 + 1.0), 0.0), vec3(0.8, 2.0, DOOR.1 + 2.0), paint::SAND);
        }
        b.seen(vec3(FAR - 0.3, 0.0, DOOR.1), vec3(0.8, DOOR.0, 2.0), paint::SAND);
        b.plank(vec3(34.0, 0.0, 0.25), vec3(FAR, 0.0, 0.25), 5.0, 0.5, paint::SAND).hard = false;
    }
    // Where one waited.
    let angle = TAU / SIDES as f32;
    b.turned((Vec2::from_angle(angle) * (FAR - 5.0)).at_height(0.0), vec3(5.0, 19.0, 5.6), angle, paint::WOOD);
    gallery(&mut b);
    // Over the heads of those who leap out of the walls.
    b.clock(vec3(0.0, 0.0, 80.0), 9.0, 16.0);
    GATE.build(works);
    light(works);
}

/// The map of it all, on a board on the wall by the arch of the gold line: every line as it goes, north up.
pub(super) fn map(works: &mut Works) {
    const BOARD: f32 = 34.0;
    /// How far from the middle of the island the map goes.
    const REACH: f32 = 980.0;
    /// How far off the straight way from one place to another those between may be.
    const NEAR: f32 = 26.0;
    let flows: Vec<(Vec<Vec2>, Color)> = (works.named.flows.iter().zip([paint::GOLD, paint::TEAL, paint::ORANGE, paint::BLUE, paint::BRICK, paint::LEAF, paint::ROAD, paint::SAND]))
        .map(|(flow, color)| {
            let all: Vec<Vec2> = std::iter::once(flow.from.ground()).chain(flow.legs.iter().map(|leg| leg.1.ground())).collect();
            (straightened(&all, NEAR), color)
        })
        .collect();
    let angle = HOLE;
    let mut b = works.b(HALL + (Vec2::from_angle(angle) * (FAR - 6.0)).at_height(0.0), angle);
    b.block(vec3(0.0, 0.0, 6.0), vec3(2.0, BOARD + 3.0, BOARD + 3.0), paint::SLATE);
    b.seen(vec3(-0.9, 0.0, 7.5), vec3(1.0, BOARD, BOARD), paint::WHITE);
    for side in [-1.0, 1.0] {
        b.block(vec3(0.0, side * BOARD * 0.4, 0.0), vec3(1.6, 3.0, 6.0), paint::SLATE);
    }
    let on = |at: Vec2, over: f32| vec3(-1.5 - over, at.x / REACH * BOARD / 2.0, 7.5 + BOARD / 2.0 - at.y / REACH * BOARD / 2.0);
    for (k, (places, color)) in flows.iter().enumerate() {
        let over = 0.12 * k as f32;
        for two in places.windows(2) {
            b.plank(on(two[0], over), on(two[1], over), 0.5, 1.3, *color).hard = false;
        }
        let end = on(*places.last().expect("it has some"), 0.7);
        b.seen(end - vec3(0.0, 0.0, 1.5), vec3(0.5, 3.0, 3.0), *color);
        b.seen(end - vec3(0.2, 0.0, 0.9), vec3(0.5, 1.8, 1.8), paint::WHITE);
    }
    let here = on(HALL.ground(), 0.7);
    b.seen(here - vec3(0.0, 0.0, 2.6), vec3(0.5, 5.2, 5.2), paint::BRICK);
    b.seen(here - vec3(0.2, 0.0, 1.5), vec3(0.5, 3.0, 3.0), paint::WHITE);
}

/// The places of `all` that a way with no others stays `near` enough to.
fn straightened(all: &[Vec2], near: f32) -> Vec<Vec2> {
    let (Some(&a), Some(&b)) = (all.first(), all.last()) else {
        return Vec::new();
    };
    let way = (b - a).normalized();
    let off = |at: Vec2| if a == b { (at - a).length() } else { (at - a).dot(way.perpendicular()).abs() };
    let Some((far, _)) = (1..all.len() - 1).map(|k| (k, off(all[k]))).filter(|(_, off)| *off > near).max_by(|a, b| a.1.total_cmp(&b.1)) else {
        return vec![a, b];
    };
    let mut first = straightened(&all[..=far], near);
    first.pop();
    first.extend(straightened(&all[far..], near));
    first
}

/// What of it is round: the floor, the dome and the walls round the arches.
fn round(works: &mut Works) {
    let way = |k: usize| Vec2::from_angle(TAU * (k as f32 + 0.5) / SIDES as f32);
    let ring = |far: f32, z: f32| -> Vec<Vec3> { (0..SIDES).map(|k| HALL + (way(k) * far).at_height(z)).collect() };
    works.mesh("hall_floor", |name| {
        let all = [ring(FAR + 10.0, -6.0), ring(FAR + 10.0, 0.0), ring(72.0, 0.0), ring(66.0, 0.0), ring(34.0, 0.0)];
        rings(name, HALL - vec3(0.0, 0.0, 6.0), &all, HALL, |ring, k| match ring {
            3 => ('r', 0),
            5 => ('n', if k % 2 == 0 { 0 } else { -14 }),
            2 => ('i', 0),
            _ => ('n', 0),
        })
    });
    // The dome goes from the walls to a round of glass in its top.
    let arc = |k: usize, more: f32| {
        let (sin, cos) = trig::sin_cos(FRAC_PI_2 * k as f32 / 4.6);
        ((FAR + 1.0 + more) * cos, WALLS + (DOME - WALLS) * sin + more * 0.3)
    };
    works.mesh("hall_dome", |name| {
        let mut section: Vec<(f32, f32)> = (0..5).map(|k| arc(k, 0.0)).collect();
        section.extend((0..5).rev().map(|k| arc(k, 8.0)));
        turned(name, &section, |k| match k {
            0 => ('m', 0),
            1..4 => ('V', -4 * (k as i32 % 2)),
            _ => ('f', 0),
        })
    });
    for angle in [GOLD, TEAL, NIGHT, WORKS, CIRCLE, GREEN] {
        works.mesh("hall_arch", |name| arch(name, angle));
    }
}

/// A shape all the way round the hall's middle: its section by how far out and how high each
/// corner is.
fn turned(name: &'static str, section: &[(f32, f32)], skin: impl Fn(usize) -> crate::shapes::Skin) -> Shape {
    let many = section.len();
    let mut corners = Vec::new();
    for side in 0..SIDES {
        let way = Vec2::from_angle(TAU * (side as f32 + 0.5) / SIDES as f32);
        corners.extend(section.iter().map(|&(far, z)| tidy(HALL + (way * far).at_height(z))));
    }
    let mut faces = Vec::new();
    for side in 0..SIDES {
        for k in 0..many {
            let next = (side + 1) % SIDES;
            let (a, b, c, d) = (side * many + k, side * many + (k + 1) % many, next * many + (k + 1) % many, next * many + k);
            faces.extend([([a, b, c], skin(k)), ([a, c, d], skin(k))]);
        }
    }
    Shape { name, corners, faces, paints: Vec::new() }
}

fn tidy(v: Vec3) -> Vec3 {
    let tidy = |x: f32| (x * 100.0).round() / 100.0 + 0.0;
    vec3(tidy(v.x), tidy(v.y), tidy(v.z))
}

/// The wall with the arch of a line in it, flat, between two seams of the hall's.
fn arch(name: &'static str, angle: f32) -> Shape {
    let (out, side) = (Vec2::from_angle(angle), Vec2::from_angle(angle).perpendicular());
    let (half, top) = (46.4, 80.0);
    let Size { half: hole, wall, high } = SIZE;
    // Inside it is the tunnel's own section, and outside a wall's.
    let mut inner = vec![(hole, -6.0), (hole, wall)];
    let mut outer = vec![(half, -6.0), (half, wall)];
    for k in 1..6 {
        let (sin, cos) = trig::sin_cos(PI * k as f32 / 6.0);
        inner.push((hole * cos, wall + (high - wall) * sin));
        outer.push(([half, half * 0.6, 0.0, -half * 0.6, -half][k - 1], [top, top, top, top, top][k - 1]));
    }
    inner.extend([(-hole, wall), (-hole, -6.0)]);
    outer.extend([(-half, wall), (-half, -6.0)]);
    let many = inner.len();
    let mut corners = Vec::new();
    for far in [ARCH, OUT + 2.0] {
        for section in [&inner, &outer] {
            corners.extend(section.iter().map(|&(aside, z)| tidy(HALL + (out * far + side * aside).at_height(z))));
        }
    }
    let at = |back: usize, outer: usize, k: usize| (back * 2 + outer) * many + k;
    let mut faces = Vec::new();
    let mut four = |a: usize, b: usize, c: usize, d: usize, skin| faces.extend([([a, b, c], skin), ([a, c, d], skin)]);
    for k in 1..many {
        for back in [0, 1] {
            four(at(back, 0, k - 1), at(back, 0, k), at(back, 1, k), at(back, 1, k - 1), ('V', 0));
        }
        for edge in [0, 1] {
            four(at(0, edge, k - 1), at(0, edge, k), at(1, edge, k), at(1, edge, k - 1), ('m', 0));
        }
    }
    for k in [0, many - 1] {
        four(at(0, 0, k), at(0, 1, k), at(1, 1, k), at(1, 0, k), ('f', 0));
    }
    Shape { name, corners, faces, paints: Vec::new() }
}

/// The gallery on the side of the stairs, and the way down from it to the middle of the floor:
/// steps on both sides, and between them something smooth.
fn gallery(b: &mut Build) {
    const PIECES: usize = 6;
    let each = ROUND * 2.0 / PIECES as f32;
    for k in 0..PIECES {
        let angle = -ROUND + each * (k as f32 + 0.5);
        let way = Vec2::from_angle(angle);
        let wide = 2.0 * (FAR + 2.0) * trig::tan(each / 2.0) + 0.6;
        b.turned((Vec2::from_angle(angle + each / 2.0) * (IN + 6.0)).at_height(0.0), vec3(4.0, 4.0, GALLERY - 3.0), angle, paint::GOLD);
        // Its inner edge is straight across, so that the pieces meet.
        b.turned((way * ((FAR + IN) / 2.0 + 1.0)).at_height(GALLERY - 3.0), vec3(FAR - IN + 2.0, wide, 3.0), angle, paint::PLASTER);
        // A low wall along the edge, but where the stairs come up: the pieces next to them begin
        // beside the rail.
        let (at, long) = match k {
            0 | 5 => (angle, wide - 6.0),
            1 | 4 => (angle.signum() * 0.262, 4.0),
            _ => continue,
        };
        b.turned((Vec2::from_angle(at) * (IN + 1.0)).at_height(GALLERY), vec3(1.6, long, 7.5), at, paint::GOLD);
    }
    let run = GALLERY / 2.6 * 4.6;
    for side in [-1.0, 1.0] {
        b.stairs(vec3(IN - run, side * 12.0, 0.0), 0.0, 12.0, GALLERY, paint::PLASTER);
        b.plank(vec3(IN - run - 2.0, side * 18.6, 5.0), vec3(IN, side * 18.6, GALLERY + 5.0), 1.2, 5.0, paint::GOLD);
    }
    b.plank(vec3(IN - run, 0.0, 0.0), vec3(IN, 0.0, GALLERY), 12.0, 3.0, paint::SLATE);
}

fn light(works: &mut Works) {
    let warm = Color::hex(0xff_dc_a0);
    for k in 0..6 {
        let angle = TAU * (k as f32 + 0.5) / 6.0;
        works.lamp(HALL + (Vec2::from_angle(angle) * 80.0).at_height(56.0), angle, 96.0, warm);
    }
    works.lamp(HALL + vec3(110.0, 0.0, GALLERY + 24.0), 0.0, 90.0, warm);
}
