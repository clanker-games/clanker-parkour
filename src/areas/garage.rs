//! A round parking garage with a hole down its middle, after the spiral car parks of Chicago's
//! Marina City and many a town: one deck that goes round and up without a break from the street
//! to an open roof, cars all along it, a garden with a tree at the bottom of the hole, and a lane
//! round it all between two smooth walls, to kick from side to side in for as long as one likes.

use super::*;
use crate::shapes::{FACE, GARAGE, INNER, OUTER, PIPES, WALL};
use std::f32::consts::FRAC_PI_2;

/// The middle of the hole, from the area's own.
pub const MIDDLE: Vec2 = vec2(-72.0, -58.0);
/// A car's body and what one sits in, by its width, its length and its height, and how far out
/// its middle is.
const CAR: Vec3 = vec3(13.0, 28.0, 5.4);
const CABIN: Vec3 = vec3(11.4, 14.5, 4.0);
const CAR_AT: f32 = 81.5;

/// The body or the cabin of a car.
pub fn is_car(size: Vec3) -> bool {
    size == CAR || size == CABIN
}

/// The cars: the turn of the deck, the bay, of which there are 24 a turn, and the color. Some
/// stand with their nose to the wall.
const CARS: [(usize, usize, Color, bool); 32] = [
    (0, 4, paint::BRICK, false), (0, 5, paint::WHITE, true), (0, 7, paint::TEAL, false), (0, 10, paint::GOLD, false),
    (0, 11, paint::SLATE, true), (0, 12, paint::BLUE, false), (0, 15, paint::WHITE, false),
    (1, 1, paint::SLATE, false), (1, 2, paint::ORANGE, true), (1, 3, paint::WHITE, false), (1, 9, paint::BLUE, false),
    (1, 10, paint::BRICK, false), (1, 13, paint::TEAL, true), (1, 21, paint::GOLD, false), (1, 22, paint::WHITE, false),
    (2, 1, paint::TEAL, true), (2, 5, paint::WHITE, false), (2, 6, paint::BRICK, false), (2, 7, paint::SLATE, false),
    (2, 11, paint::ORANGE, true), (2, 12, paint::BLUE, false), (2, 19, paint::WHITE, false), (2, 20, paint::BRICK, true),
    (2, 22, paint::GOLD, false),
    (3, 1, paint::WHITE, false), (3, 5, paint::BLUE, true), (3, 6, paint::GOLD, false), (3, 9, paint::BRICK, false),
    (3, 11, paint::WHITE, true), (3, 12, paint::TEAL, false), (3, 18, paint::ORANGE, false), (3, 19, paint::SLATE, false),
];

pub(super) fn build(b: &mut Build) {
    let mut g = b.from(MIDDLE.at_height(0.0), 0.0);
    decks(&mut g);
    for (turn, bay, color, in_first) in CARS {
        car(&mut g, turn, bay, color, in_first);
    }
    hole(&mut g);
    roof(&mut g);
    lane(&mut g);
    // Once up all of it, from the street.
    let mut legs = vec![(Go::Run, vec3(12.0, 124.0, 0.0)), (Go::Run, GARAGE.way(46.0).at_height(0.0) * 58.0)];
    legs.extend((0..38).map(|k| 3 + k * 5).map(|side| (Go::Run, GARAGE.on(side / GARAGE.sides, (side % GARAGE.sides) as f32, 56.0, 0.0))));
    g.flow("up the garage", Level::Easy, vec3(12.0, 192.0, 0.0), &legs);
    gate(b);
}

/// The deck, its walls and its posts.
fn decks(g: &mut Build) {
    g.solid("garage_ramp", Vec3::ZERO, 0.0, 1.0);
    g.solid("garage_hall", Vec3::ZERO, 0.0, 1.0);
    g.solid("garage_low", Vec3::ZERO, 0.0, 1.0);
    let floor = |turn: usize| vec3(0.0, 0.0, GARAGE.rise * turn as f32);
    for turn in 1..GARAGE.turns {
        g.solid("garage_deck", floor(turn), 0.0, 1.0);
    }
    for (name, turn, _, _) in INNER.into_iter().chain(OUTER) {
        g.solid(name, floor(turn), 0.0, 1.0);
    }
    for (name, _, _, _) in FACE.into_iter().chain(WALL) {
        g.solid(name, Vec3::ZERO, 0.0, 1.0);
    }
    for (name, _, _) in PIPES {
        for turn in 1..GARAGE.turns {
            g.solid(name, floor(turn), 0.0, 1.0);
        }
    }
    for name in ["paint_face", "paint_wall"] {
        g.solid(name, Vec3::ZERO, 0.0, 1.0).hard = false;
    }
    // Posts from the ground to under the roof, through every deck.
    let post = |g: &mut Build, side: usize, far: f32| {
        let foot = (GARAGE.way(side as f32) * far).at_height(-1.0);
        let top = GARAGE.on(GARAGE.turns - 1, side as f32, 0.0, -1.5).z;
        g.turned(foot, vec3(3.0, 3.0, top + 1.0), GARAGE.way(side as f32).angle(), paint::STONE);
    };
    for side in [0, 9, 18, 24, 33, 42] {
        post(g, side, 43.0);
    }
    for k in 0..12 {
        post(g, k * 4 + 2, 95.4);
    }
}

/// A car in a bay, its nose to the lane or `in_first` to the wall. It leans as the deck does.
fn car(g: &mut Build, turn: usize, bay: usize, color: Color, in_first: bool) {
    let side = 2.0 * bay as f32 + 1.0;
    let at = GARAGE.on(turn, side, CAR_AT, 0.0);
    parked(g, at, GARAGE.way(side).angle() + FRAC_PI_2, trig::atan2(GARAGE.rise, std::f32::consts::TAU * CAR_AT), color, in_first);
}

/// A car that stands across the way of `turn`, which goes up by `tilt`: its nose is to the way's
/// right, or to its left for one that is `turned`.
fn parked(g: &mut Build, at: Vec3, turn: f32, tilt: f32, color: Color, turned: bool) {
    let mut car = g.from(at, turn);
    let nose = if turned { -1.0 } else { 1.0 };
    leant(&mut car, 0.0, 0.2, vec3(11.6, 25.0, 2.2), tilt, paint::ROAD);
    leant(&mut car, 0.0, 2.4, CAR, tilt, color);
    leant(&mut car, -3.4 * nose, 2.4 + CAR.z, CABIN, tilt, color);
    for (y, low, size, color) in [
        (-3.4, 2.9 + CAR.z, vec3(11.8, 14.9, 2.6), paint::GLASS),
        (13.9, 4.6, vec3(11.0, 0.4, 1.5), paint::WHITE),
        (-13.9, 4.9, vec3(11.0, 0.4, 1.3), paint::BRICK),
        (-8.6, 0.1, vec3(13.4, 4.6, 4.6), paint::GLASS),
        (8.6, 0.1, vec3(13.4, 4.6, 4.6), paint::GLASS),
    ] {
        leant(&mut car, y * nose, low, size, tilt, color).hard = false;
    }
}

/// A block of a car, `y` along it and `low` over what it stands on, square to that.
fn leant<'a>(car: &'a mut Build, y: f32, low: f32, size: Vec3, tilt: f32, color: Color) -> &'a mut Part {
    let (sin, cos) = trig::sin_cos(tilt);
    let up = low + size.z / 2.0;
    let part = car.put(Form::Block { size }, vec3(-sin * up, y, cos * up), 0.0, color);
    part.tilt = tilt;
    part
}

/// What is in the hole: a garden at its foot, pipes to climb by and bars over it.
fn hole(g: &mut Build) {
    g.solid("garage_garden", Vec3::ZERO, 0.0, 1.0);
    // One that has stood so long that a tree came up through it.
    parked(g, vec3(-4.0, 3.0, 1.2), 0.5, 0.0, paint::TEAL, false);
    g.solid("trunk", vec3(-2.4, -0.2, 1.0), 0.8, 0.52);
    for (at, turn, scale) in [(vec3(-2.0, 0.0, 41.0), 0.0, 0.62), (vec3(5.0, 4.0, 35.0), 2.0, 0.5), (vec3(-9.0, 5.0, 37.0), 4.0, 0.5), (vec3(-3.0, -8.0, 34.0), 1.0, 0.45)] {
        g.leaves(at, turn, scale, turn as usize);
    }
    // Bars half way over it, each in reach of a jump out of the gap in a low wall: with the swing of
    // one there is speed enough for the deck a turn up.
    for (z, from, to) in [(59.0, 24.0, 0.0), (82.0, 18.0, 42.0)] {
        let (from, to) = (GARAGE.way(from) * (GARAGE.hole + 3.0), GARAGE.way(to) * 41.8);
        g.plank(from.at_height(z), to.at_height(z), 1.4, 1.4, paint::GOLD);
    }
    // Plates that stick out over it on the open deck.
    for side in [6.0, 30.0] {
        let at = GARAGE.on(3, side, GARAGE.hole + 0.5, 0.0);
        g.turned(at - vec3(0.0, 0.0, 1.2), vec3(6.0, 14.0, 1.3), GARAGE.way(side).angle(), paint::SLATE);
    }
    let on = |turn: usize, side: f32, far: f32| GARAGE.on(turn, side, far, 0.0);
    g.line("over a corner of the hole", Level::Easy, on(3, 46.7, 44.6), on(3, 34.0, 42.0));
    g.line("over the hole and down", Level::Hard, on(3, 30.0, 84.0), on(3, 6.0, 46.0));
    g.line("over the hole and up", Level::Wild, on(3, 6.0, 84.0), on(3, 30.0, 46.0));
    g.trick("the bar over the hole", By::Swing, Level::Easy, on(2, 30.0, 70.0), on(3, 6.0, 46.0));
    g.mark("the car with a tree in it", Level::Easy, vec3(1.0, 9.0, 11.8));
}

/// The end of the deck, and the sign over it.
fn roof(g: &mut Build) {
    let end = GARAGE.on(3, 48.0, 0.0, 0.0).z;
    let way = GARAGE.way(48.0);
    for (from, to) in [(GARAGE.hole + 2.0, 56.0), (78.0, GARAGE.face - 1.0)] {
        g.turned((way * ((from + to) / 2.0) + way.perpendicular() * -1.2).at_height(end - 1.0), vec3(to - from, 2.0, GARAGE.low + 1.0), way.angle(), paint::ORANGE);
    }
    g.mark("the top of the garage", Level::Easy, GARAGE.on(3, 47.0, 66.0, 0.0));
    // The sign, seen from all over the island.
    let deck = GARAGE.on(3, 45.0, 93.0, 0.0);
    let mut sign = g.from(deck, 0.0);
    for x in [-10.0, 10.0] {
        sign.block(vec3(x, 0.0, -1.0), vec3(2.2, 2.2, 18.0), paint::SLATE);
    }
    sign.block(vec3(0.0, 0.0, 16.0), vec3(27.0, 3.4, 27.0), paint::BLUE);
    letter(&mut sign, vec3(0.0, 0.0, 16.0), 27.0, 3.4);
    sign.rungs(vec3(0.0, -1.7, 0.0), -FRAC_PI_2, 7.0, [23.5, 33.5], paint::SLATE);
    sign.mark("the top of the sign", Level::Hard, vec3(0.0, 0.0, 43.0));
}

/// The letter of a car park on both sides of a board `wide` and as high, its foot at `foot`.
fn letter(g: &mut Build, foot: Vec3, wide: f32, thick: f32) {
    let one = wide / 9.0;
    for (x, z, w, h) in [(-1.7, 1.2, 1.4, 6.6), (0.45, 6.4, 2.9, 1.4), (0.45, 3.5, 2.9, 1.4), (1.9, 3.9, 1.4, 3.5)] {
        for side in [-1.0, 1.0] {
            // Seen from either side it is the right way round.
            let at = foot + vec3(x * one * side, side * (thick / 2.0), z * one);
            g.seen(at, vec3(w * one, 0.5, h * one), paint::WHITE);
        }
    }
}

/// The lane round the garage: its ways in have a wall over them, to run on along.
fn lane(g: &mut Build) {
    let out = GARAGE.wall + 3.5;
    let way = GARAGE.way(40.5);
    g.rungs((way * (out - 0.2)).at_height(0.0), way.angle(), 12.0, [23.5, 32.5, 41.0], paint::SLATE);
    g.mark("the wall round the garage", Level::Easy, (way * (GARAGE.wall + 1.8)).at_height(GARAGE.high + 2.0));
}

/// The way in for cars, from the old town: a bar that says how high one may be, a booth, and a
/// barrier over the way out.
fn gate(b: &mut Build) {
    b.seen(vec3(MIDDLE.x, 113.0, -0.1), vec3(40.0, 154.0, 0.34), paint::ROAD);
    // It turns east there, and goes along the old town's edge to the tall houses.
    let (west, east) = (MIDDLE.x - 20.0, 205.0);
    b.seen(vec3((west + east) / 2.0, 200.0, -0.1), vec3(east - west, 20.0, 0.34), paint::ROAD);
    for k in 0..8 {
        b.seen(vec3(-32.0 + 30.0 * k as f32, 200.0, -0.1), vec3(12.0, 0.9, 0.42), paint::WHITE);
    }
    let mut gate = b.from(vec3(MIDDLE.x, 86.0, 0.0), -FRAC_PI_2);
    gate.under_bar(vec3(0.0, -11.0, 0.0), 12.0, (6.5, 16.0), [paint::GRANITE, paint::GOLD, paint::BLUE, paint::SLATE]);
    gate.block(vec3(-2.0, 0.0, 0.0), vec3(13.0, 6.4, 7.0), paint::BLUE);
    gate.block(vec3(-2.0, 0.0, 7.0), vec3(12.4, 5.8, 6.4), paint::GLASS);
    gate.block(vec3(-2.0, 0.0, 13.4), vec3(15.0, 8.4, 1.6), paint::WHITE);
    gate.block(vec3(2.0, 5.2, 0.0), vec3(2.4, 2.4, 9.0), paint::GOLD);
    gate.block(vec3(2.0, 13.0, 6.8), vec3(1.0, 14.0, 1.2), paint::WHITE);
    for k in 0..3 {
        gate.seen(vec3(2.0, 9.0 + 4.6 * k as f32, 6.75), vec3(1.1, 2.3, 1.3), paint::BRICK);
    }
    gate.block(vec3(2.0, 21.0, 0.0), vec3(2.0, 2.0, 7.4), paint::SLATE);
    b.trick("the height bar", By::Bar, Level::Easy, vec3(MIDDLE.x - 11.0, 120.0, 0.0), vec3(MIDDLE.x - 11.0, 60.0, 0.0));
    // A sign by the road.
    let mut sign = b.from(vec3(MIDDLE.x - 36.0, 92.0, 0.0), 0.0);
    sign.block(vec3(0.0, 0.0, 0.0), vec3(1.8, 1.8, 26.0), paint::SLATE);
    sign.block(vec3(0.0, 0.0, 26.0), vec3(13.5, 2.0, 13.5), paint::BLUE);
    letter(&mut sign, vec3(0.0, 0.0, 26.0), 13.5, 2.0);
}
