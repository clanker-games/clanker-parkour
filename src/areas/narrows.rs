//! Walls to go between, from one to the other and back, beside the garage: a long lane to learn
//! it in, a canal with no floor to run on, a stair with no steps, four lanes that each end a kick
//! higher than they began, and panels in the sea with nothing across from any of them. After the
//! lanes of the old town, where one does it and gets nowhere by it.
//!
//! A kick lands on the wall across at any speed where that is 13 off, whether feet were on the
//! last one for 6 steps or for 40, and with a stick that is hardly turned at it: `docs/places.md`
//! has what was measured. Walls are 47 over where one begins, since hands hold what is 44 up.

use super::*;
use crate::shapes::GARAGE;
use std::f32::consts::FRAC_PI_2;

/// How far apart two walls are, how thick each is, and how high over where one sets off.
const WIDE: f32 = 13.0;
const THICK: f32 = 4.0;
const HIGH: f32 = 47.0;
/// How high the wall behind a landing of the stair is: one who comes there is as high over where
/// they set off as they get, so hands do not get to its top.
const BACK: f32 = 28.0;

/// The canal, on the island.
pub const CANAL: Rect = Rect::new(345.0, -880.0, WIDE, 170.0);

/// The panels in the sea: the side each is on and from where to where along their way.
const PANELS: [(f32, f32, f32); 4] = [(1.0, 37.0, 83.0), (-1.0, 83.0, 129.0), (1.0, 129.0, 175.0), (-1.0, 175.0, 221.0)];

/// The stair: from where to where along the area its lanes go, how deep a landing is, how much
/// higher each is than the last, how high the first is and how far down one falls beside it.
const NORTH: f32 = -122.0;
const SOUTH: f32 = 8.0;
const LANDING: f32 = 28.0;
const RISE: f32 = 22.0;
const FIRST: f32 = 14.0;
/// The middle of its first lane, and of each next one so far to the west.
const LANE: f32 = 127.5;
const NEXT: f32 = WIDE + THICK;

pub(super) fn build(b: &mut Build) {
    ground(b);
    long_lane(b);
    canal(b);
    stair(b);
    old_town(b);
    van(b);
    panels(b);
    from_wall_to_wall(b);
}

/// What `land` left out for the canal: its banks to the east and at both ends, its bed and its
/// water.
fn ground(b: &mut Build) {
    let north = LANDS[1];
    let (x, east) = (CANAL.x, north.x + north.w);
    let (y0, y1) = (CANAL.y, CANAL.y + CANAL.h);
    for rect in [
        Rect::new(x, north.y, east - x, y0 - north.y),
        Rect::new(x, y1, east - x, north.y + north.h - y1),
        Rect::new(x + CANAL.w, y0, east - x - CANAL.w, CANAL.h),
    ] {
        slab(b.parts, rect, BED - 4.0, 0.0, paint::PAVING, "ground");
    }
    slab(b.parts, CANAL, WATER - 1.0, WATER, paint::WATER, "water");
}

/// A wall of a lane, in a frame whose x goes along it: from `x` to `x`, its middle at `y`, from
/// `foot` to `top`, with a band of a color along its top.
fn fin(b: &mut Build, (from, to): (f32, f32), y: f32, (foot, top): (f32, f32), color: Color) {
    const BAND: f32 = 4.0;
    let at = vec3((from + to) / 2.0, y, foot);
    b.block(at, vec3(to - from, THICK, top - BAND - foot), paint::CONCRETE);
    b.block(at + vec3(0.0, 0.0, top - BAND - foot), vec3(to - from, THICK, BAND), color);
}

/// A wall across the end of a lane, `x` along it, for one who comes flying out of that: with a
/// band along its top, `high` over a floor at `foot`.
fn behind(b: &mut Build, x: f32, wide: f32, (foot, high): (f32, f32), color: Color) {
    const BAND: f32 = 4.0;
    b.block(vec3(x + 1.0, 0.0, foot), vec3(2.0, wide, high - BAND), paint::CONCRETE);
    b.block(vec3(x + 1.0, 0.0, foot + high - BAND), vec3(2.0, wide, BAND), color);
}

/// A line of paint on a wall, from `a` to `c` along its middle.
fn line(b: &mut Build, a: Vec3, c: Vec3, thick: f32, color: Color) {
    let way = vec2((c - a).ground().length(), c.z - a.z).normalized();
    // Square to it, and up: a plank goes by its top.
    let up = ((c - a).ground().normalized() * (-way.y * thick / 2.0)).at_height(way.x * thick / 2.0);
    b.plank(a + up, c + up, 0.3, thick, color).hard = false;
}

/// An arrow on a wall that `y` is the place of, its tip at `tip` and the way it points `way`.
fn arrow(b: &mut Build, y: f32, tip: Vec2, way: Vec2, size: f32, color: Color) {
    let thick = size * 0.38;
    for side in [-1.0, 1.0] {
        let arm = (way - way.perpendicular() * side).normalized();
        let (from, to) = (tip - arm * size * 1.4, tip + arm * (thick / 2.0));
        line(b, vec3(from.x, y, from.y), vec3(to.x, y, to.y), thick, color);
    }
}

/// The paint on the face of a wall, `y` its place and `out` the way out of it, that says what it
/// is for: arrows where one begins and a stripe from there on, which goes up where the way does.
fn stripe(b: &mut Build, y: f32, out: f32, from: Vec2, to: Vec2, color: Color) {
    let y = y + out * 0.05;
    let way = (to - from).normalized();
    for k in 0..3 {
        arrow(b, y, from + way * (9.0 + 8.0 * k as f32), way, 6.4, paint::WHITE);
    }
    let on = from + way * 31.0;
    if (to - from).length() > 40.0 {
        line(b, vec3(on.x, y, on.y), vec3(to.x, y, to.y), 3.0, color);
    }
}

/// A straight lane on the ground, the first thing one sees beside the garage: to learn it in.
fn long_lane(b: &mut Build) {
    let (from, to, y) = (-36.0, 140.0, 90.5);
    for side in [-1.0, 1.0] {
        fin(b, (from, to), y + side * (WIDE + THICK) / 2.0, (0.0, HIGH), paint::GOLD);
        stripe(b, y + side * WIDE / 2.0, -side, vec2(from, 17.0), vec2(to, 17.0), paint::GOLD);
    }
    // The same arrows on the outside, for one who looks for the way in from the road.
    for k in 0..3 {
        arrow(b, y + WIDE / 2.0 + THICK + 0.1, vec2(from + 5.0 + 9.0 * k as f32, 20.0), vec2(-1.0, 0.0), 8.0, paint::GOLD);
    }
    b.trick("the long lane", By::Between, Level::Easy, vec3(from - 6.0, y, 0.0), vec3(to + 14.0, y, 0.0));
}

/// A lane with water for a floor.
fn canal(b: &mut Build) {
    let (x, y0, y1) = (156.5, 60.0, -110.0);
    // The walls go on a little over the banks, for feet that are on one there.
    const ON: f32 = 14.0;
    let mut b = b.from(vec3(x, y0, 0.0), -FRAC_PI_2);
    let long = y0 - y1;
    for side in [-1.0, 1.0] {
        fin(&mut b, (-ON, long + ON), side * (WIDE + THICK) / 2.0, (0.0, HIGH), paint::BLUE);
        stripe(&mut b, side * WIDE / 2.0, -side, vec2(-ON, 17.0), vec2(long + ON, 17.0), paint::BLUE);
    }
    // One who comes out of it fast flies far, and no further than this.
    behind(&mut b, long + 62.0, 38.0, (0.0, HIGH), paint::BLUE);
    b.trick("the canal", By::Between, Level::Easy, vec3(-32.0, 0.0, 0.0), vec3(long + 34.0, 0.0, 0.0));
}

/// Four lanes side by side, there and back again, each up to a landing a kick higher.
fn stair(b: &mut Build) {
    let lane = |k: usize| LANE - NEXT * k as f32;
    let high = |k: usize| FIRST + RISE * k as f32;
    let color = paint::ORANGE;
    // The walls: before the first lane, between any two, and after the last. One that has a landing
    // on both its sides ends where that begins.
    for k in 0..=4 {
        let x = LANE + NEXT / 2.0 - NEXT * k as f32;
        let north = if matches!(k, 0 | 2 | 4) { NORTH } else { NORTH - LANDING };
        let south = if k == 1 || k == 3 { SOUTH } else { SOUTH + LANDING };
        let mut b = b.from(vec3(x, 0.0, 0.0), FRAC_PI_2);
        fin(&mut b, (north, south), 0.0, (0.0, high(k.min(3)) + HIGH), color);
    }
    // The landings: where one sets off, and one at the end of each lane, which the next begins on.
    let mut landing = |k: usize, wide: f32, x: f32| {
        let y = if k.is_multiple_of(2) { NORTH - LANDING / 2.0 } else { SOUTH + LANDING / 2.0 };
        b.block(vec3(x, y, 0.0), vec3(wide, LANDING, high(k)), paint::CONCRETE);
        let back = if k.is_multiple_of(2) { -1.0 } else { 1.0 };
        if k > 0 {
            b.block(vec3(x, y + back * (LANDING / 2.0 + 1.0), 0.0), vec3(wide, 2.0, high(k)), paint::CONCRETE);
            behind(&mut b.from(vec3(x, y, 0.0), back * FRAC_PI_2), LANDING / 2.0, wide, (high(k), BACK), color);
        }
    };
    landing(0, WIDE + THICK, lane(0) + THICK / 2.0);
    for k in 1..4 {
        landing(k, WIDE + NEXT, lane(k) + NEXT / 2.0);
    }
    landing(4, WIDE, lane(3));
    // One who falls is a jump under where they set off, and not under where they were going.
    for k in 1..4 {
        b.block(vec3(lane(k), (NORTH + SOUTH) / 2.0, 0.0), vec3(WIDE, SOUTH - NORTH, high(k) - FIRST), paint::PAVING);
    }
    b.block(vec3(lane(0) + WIDE / 2.0 + THICK + 5.0, NORTH - LANDING / 2.0, 0.0), vec3(10.0, LANDING, FIRST / 2.0), paint::CONCRETE);
    for (k, name) in ["the first wall stair", "the second wall stair", "the third wall stair", "the last wall stair"].into_iter().enumerate() {
        let south = k.is_multiple_of(2);
        let from = vec3(lane(k), if south { NORTH } else { SOUTH }, high(k));
        let mut b = b.from(from, if south { FRAC_PI_2 } else { -FRAC_PI_2 });
        let long = SOUTH - NORTH;
        for side in [-1.0, 1.0] {
            stripe(&mut b, side * WIDE / 2.0, -side, vec2(0.0, 12.0), vec2(long, 12.0 + RISE), color);
        }
        b.trick(name, By::Between, Level::Easy, vec3(-22.0, 0.0, 0.0), vec3(long + 12.0, 0.0, RISE));
    }
    // A board from the last one out at the garage's open deck.
    let top = high(4);
    let x = lane(3) - WIDE / 2.0;
    b.block(vec3(x - 15.0, NORTH - LANDING / 2.0, top - 3.0), vec3(30.0, LANDING, 3.0), color);
    b.block(vec3(x - 18.0, NORTH - LANDING / 2.0, 0.0), vec3(4.0, 4.0, top - 3.0), paint::SLATE);
    b.mark("the top of the wall stair", Level::Easy, vec3(x - 8.0, NORTH - LANDING / 2.0, top));
}

/// Three more houses of the old town, whose roofs are on the way from there to the lanes.
fn old_town(b: &mut Build) {
    for (x0, x1, y0, y1, high, color) in [
        (112.0, 150.0, 146.0, 186.0, 42.0, paint::PLASTER),
        (156.0, 192.0, 138.0, 182.0, 38.0, paint::RED_ROCK),
        (100.0, 148.0, 101.0, 140.0, 44.0, paint::SAND),
    ] {
        let mut house = b.from(vec3((x0 + x1) / 2.0, (y0 + y1) / 2.0, 0.0), 0.0);
        let size = vec2(x1 - x0, y1 - y0);
        house.block(Vec3::ZERO, size.at_height(high), color);
        for (at, flat) in [(vec2(0.0, size.y / 2.0), vec2(8.0, 0.5)), (vec2(size.x / 2.0, 0.0), vec2(0.5, 8.0))] {
            house.seen((at + flat * 1.4).at_height(high - 14.0), (flat * 0.6 + vec2(0.4, 0.4)).at_height(5.0), paint::GLASS);
        }
        house.rungs(vec3(size.x / -2.0, 0.0, 0.0), std::f32::consts::PI, 12.0, [23.5, 34.0], paint::WOOD);
    }
    b.mark("the roof by the long lane", Level::Easy, vec3(124.0, 120.0, 44.0));
}

/// A van across the way with both its side doors open.
fn van(b: &mut Build) {
    let mut van = b.from(vec3(38.0, 160.0, 0.0), 0.0);
    const DEEP: f32 = 9.0;
    for (y, wide, foot, top) in [(0.0, 13.0, 1.5, 8.5), (0.0, 13.0, 18.5, 26.0), (12.0, 11.0, 1.5, 26.0), (-10.5, 8.0, 1.5, 26.0), (-18.5, 8.0, 1.5, 11.0)] {
        van.block(vec3(0.0, y, foot), vec3(DEEP, wide, top - foot), paint::TEAL);
    }
    for y in [-14.0, 11.0] {
        van.seen(vec3(0.0, y, 0.0), vec3(DEEP + 0.8, 5.0, 5.0), paint::GLASS);
    }
    van.seen(vec3(0.0, -13.9, 15.5), vec3(DEEP - 1.4, 1.6, 7.0), paint::GLASS);
    van.seen(vec3(0.0, -10.5, 16.0), vec3(DEEP + 0.5, 4.6, 6.0), paint::GLASS);
    van.seen(vec3(0.0, 1.0, 26.0), vec3(DEEP + 0.4, 33.0, 0.8), paint::WHITE);
    van.seen(vec3(0.0, -22.5, 4.0), vec3(DEEP - 1.0, 0.4, 1.8), paint::WHITE);
    b.trick("through the van", By::Dive, Level::Easy, vec3(-2.0, 160.0, 0.0), vec3(104.0, 160.0, 0.0));
}

/// Panels that stand in the sea along the shore, first on one side and then on the other, with
/// nothing across from any. The first is so far out that it takes a sprint, and the rest an early
/// kick and a light hand on the stick.
fn panels(b: &mut Build) {
    let mut b = b.from(vec3(214.0, 95.0, 0.0), -FRAC_PI_2);
    let color = paint::BRICK;
    for (side, from, to) in PANELS {
        fin(&mut b, (from, to), side * (WIDE + THICK) / 2.0, (BED, HIGH), color);
        stripe(&mut b, side * WIDE / 2.0, -side, vec2(from, 17.0), vec2(to, 17.0), color);
    }
    let end = PANELS[PANELS.len() - 1].2;
    // Benches on the shore, for those who watch.
    for x in [70.0, 105.0] {
        b.block(vec3(x, -23.0, 0.0), vec3(24.0, 5.0, 6.0), paint::WOOD);
    }
    b.block(vec3(-20.0, 0.0, BED), vec3(40.0, 28.0, -BED), paint::STONE);
    b.block(vec3(end + 16.0, 0.0, BED), vec3(32.0, 28.0, -BED), paint::STONE);
    b.trick("the panels in the sea", By::Between, Level::Wild, vec3(-28.0, 0.0, 0.0), vec3(end + 16.0, 0.0, 0.0));
}

/// All of it in one go: the long lane, the canal, up the stair and over to the garage's roof.
fn from_wall_to_wall(b: &mut Build) {
    let on = |k: usize, y: f32| vec3(LANE - NEXT * (k.min(4) as f32 - 1.0).max(0.0), y, FIRST + RISE * k as f32);
    let (north, south) = (NORTH - 14.0, SOUTH + 13.0);
    let mut legs = vec![
        (Go::Between, vec3(153.0, 90.5, 0.0)),
        (Go::Run, vec3(157.0, 80.0, 0.0)),
        (Go::Between, vec3(156.5, -138.0, 0.0)),
        (Go::Run, vec3(LANE + 4.0, north - 4.0, FIRST)),
        (Go::Between, on(1, south)),
        (Go::Run, on(2, 0.0).ground().at_height(0.0) + vec3(0.0, south + 5.0, FIRST + RISE)),
        (Go::Between, on(2, north)),
        (Go::Run, on(3, 0.0).ground().at_height(0.0) + vec3(0.0, north - 5.0, FIRST + RISE * 2.0)),
        (Go::Between, on(3, south)),
        (Go::Run, on(4, 0.0).ground().at_height(0.0) + vec3(0.0, south + 5.0, FIRST + RISE * 3.0)),
        (Go::Between, on(4, north)),
    ];
    let deck = |side: f32, far: f32| garage::MIDDLE.at_height(0.0) + GARAGE.on(3, side, far, 0.0);
    legs.push((Go::Leap, deck(28.0, 66.0)));
    legs.extend([32.0, 36.0, 40.0, 44.0, 47.0].map(|side| (Go::Run, deck(side, 56.0))));
    b.flow("from wall to wall", Level::Easy, vec3(-49.0, 92.0, 0.0), &legs);
}
