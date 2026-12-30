//! The tag house: four tall floors to play tag in with friends, each a map of its own, round one
//! shaft with a pool at its foot. The baths are open, the stores have a second way over the racks,
//! the rooms are doors and corners, and the garden is hedges and bars. The way from any floor to
//! the next is by two stairs, by two climbs, or down the shaft: water takes any fall, so one may
//! leap in from the roof.
//!
//! All of it is one half and the same turned half round, [`twice`], so whatever way out there is on
//! one side there is on the other, and no floor has an end to be cornered in: `tests/taghouse.rs`
//! holds it to that. A round of tag that begins in here stays in here, `src/tag.rs`.
//!
//! `docs/taghouse.md` is the design.

use super::*;
use std::f32::consts::{FRAC_PI_2, PI};

/// The middle of the house, which is the area's own.
pub const MIDDLE: Vec2 = vec2(-205.0, -770.0);
/// How far its rooms go from there to each side, and how thick its walls are.
pub const HALF: Vec2 = vec2(128.0, 96.0);
const WALL: f32 = 6.0;
/// How many floors it has, how far one is over the last, how thick each is, and how high the
/// roof is over the last of them.
pub const FLOORS: usize = 4;
pub const RISE: f32 = 64.0;
const SLAB: f32 = 4.0;
const TOP_RISE: f32 = 72.0;
pub const ROOF: f32 = RISE * 3.0 + TOP_RISE;
/// The low wall round the roof.
const PARAPET: f32 = 12.0;
/// The shaft through every floor and the roof, and the pool at its foot.
pub const SHAFT: Rect = Rect::new(-40.0, -30.0, 80.0, 60.0);
pub const POOL: Rect = Rect::new(MIDDLE.x - 64.0, MIDDLE.y - 32.0, 128.0, 64.0);
/// The stairs: how wide, and how far a flight goes along for how far it goes up, `Build::stairs`.
const STAIR: f32 = 18.0;
/// The doors to the outside, from where to where along the south wall. The other is across from it.
const DOOR: (f32, f32) = (-76.0, -52.0);
const DOOR_HIGH: f32 = 24.0;

/// What each floor is called.
pub const NAMES: [&str; FLOORS] = ["the baths", "the stores", "the rooms", "the garden"];
/// The color of each floor, on its walls and outside.
const COLORS: [Color; FLOORS] = [paint::TEAL, paint::ORANGE, paint::GOLD, paint::LEAF];

/// How high a floor is, and the roof after the last.
pub fn level(floor: usize) -> f32 {
    if floor < FLOORS { RISE * floor as f32 } else { ROOF }
}

/// The floor feet at `at` are on or over, `FLOORS` for the roof. In the pool it is the first.
pub fn floor_of(z: f32) -> usize {
    (0..=FLOORS).rev().find(|floor| z >= level(*floor) - 4.0).unwrap_or(0)
}

/// Whether `at` is in the house or on its roof.
pub fn inside(at: Vec3) -> bool {
    let off = at.ground() - MIDDLE;
    off.x.abs() < HALF.x + 2.0 && off.y.abs() < HALF.y + 2.0 && at.z > BED - 4.0
}

/// The two doors: a place a few steps in from each, and the way one looks who comes in.
pub fn doors() -> [(Vec3, f32); 2] {
    let x = (DOOR.0 + DOOR.1) / 2.0;
    let at = |side: f32| (MIDDLE + vec2(x * side, (HALF.y - 9.0) * side)).at_height(0.0);
    [(at(1.0), -FRAC_PI_2), (at(-1.0), FRAC_PI_2)]
}

/// Does the same twice, once as it is and once turned half round the shaft.
fn twice(b: &mut Build, floor: usize, mut set: impl FnMut(&mut Build)) {
    for turn in [0.0, PI] {
        set(&mut b.from(vec3(0.0, 0.0, level(floor)), turn));
    }
}

pub(super) fn build(b: &mut Build) {
    ground(b);
    shell(b);
    for floor in 1..=FLOORS {
        slab_of(b, floor);
    }
    stairs(b);
    baths(b);
    stores(b);
    rooms(b);
    garden(b);
    roof(b);
    names(b);
    within(b);
    without_it(b);
}

/// The land it stands on, west of the garage's, with the pool dug out of it.
fn ground(b: &mut Build) {
    let west = LANDS[2];
    for piece in without(west, &[POOL]) {
        slab(b.parts, piece, BED - 4.0, 0.0, paint::PAVING, "ground");
    }
    // The floor of the pool, a hair over the sand, and tiles round its rim.
    slab(b.parts, POOL, BED - 2.0, BED + 0.2, paint::TEAL, "ground");
    slab(b.parts, POOL, WATER - 1.0, WATER, paint::WATER, "water");
    let mut b = b.from(Vec3::ZERO, 0.0);
    for y in [-32.0, 32.0] {
        b.seen(vec3(0.0, y * 1.03, -0.1), vec3(132.0, 2.0, 0.55), paint::WHITE);
    }
    // Steps out of it at both ends, under the floor over it and not under the shaft.
    for (x, turn) in [(31.7, 0.0), (-31.7, PI)] {
        b.from(vec3(x, 0.0, BED), turn).stairs(Vec3::ZERO, 0.0, 63.8, -BED - 0.05, paint::WHITE);
    }
}

/// A hole in a wall: from where to where along it, and from how high to how high.
type Hole = ((f32, f32), (f32, f32));

/// A wall along x from `x.0` to `x.1` with its middle at `y`, and holes in it, each from where to
/// where along it and from how high to how high.
fn wall(b: &mut Build, x: (f32, f32), y: f32, thick: f32, high: f32, holes: &[Hole], paint: Color) {
    let mut from = x.0;
    let mut piece = |x: (f32, f32), z: (f32, f32)| {
        if x.1 - x.0 > 0.1 && z.1 - z.0 > 0.1 {
            b.block(vec3((x.0 + x.1) / 2.0, y, z.0), vec3(x.1 - x.0, thick, z.1 - z.0), paint);
        }
    };
    for &(hole, up) in holes {
        piece((from, hole.0), (0.0, high));
        piece(hole, (0.0, up.0));
        piece(hole, (up.1, high));
        from = hole.1;
    }
    piece((from, x.1), (0.0, high));
}

/// The four walls, brick without and white within, with their windows.
fn shell(b: &mut Build) {
    let high = ROOF + PARAPET;
    let door = [(DOOR, (0.0, DOOR_HIGH))];
    twice(b, 0, |b| {
        let (x, y) = (HALF.x + WALL, HALF.y);
        wall(b, (-x, x), y + 4.5, 3.0, high, &door, paint::BRICK);
        wall(b, (-HALF.x, HALF.x), y + 1.5, 3.0, ROOF, &door, paint::WHITE);
        // Turned a quarter: the walls at the sides.
        let mut side = b.from(Vec3::ZERO, -FRAC_PI_2);
        wall(&mut side, (-y - 3.0, y + 3.0), HALF.x + 4.5, 3.0, high, &[], paint::BRICK);
        wall(&mut side, (-y, y), HALF.x + 1.5, 3.0, ROOF, &[], paint::WHITE);
    });
}

/// How one floor is cut: the shaft, and where the stairs and the climbs from under it come up.
fn holes(floor: usize) -> Vec<Rect> {
    let one = match floor {
        1 => vec![Rect::new(-66.0, -HALF.y, 69.0, STAIR), Rect::new(66.0, -28.0, 44.0, 22.0)],
        2 => vec![Rect::new(HALF.x - STAIR, -23.0, STAIR, 69.0), Rect::new(-106.0, -66.0, 28.0, 28.0)],
        3 => vec![Rect::new(-3.0, -HALF.y, 69.0, STAIR), Rect::new(52.0, -72.0, 28.0, 20.0)],
        _ => vec![Rect::new(HALF.x - STAIR, -37.0, STAIR, 78.0)],
    };
    let turned = |r: &Rect| Rect::new(-r.x - r.w, -r.y - r.h, r.w, r.h);
    let mut all = vec![SHAFT];
    all.extend(one.iter().map(turned));
    all.extend(one);
    all
}

/// A floor, from under the feet on it down, with a yellow edge round every hole.
fn slab_of(b: &mut Build, floor: usize) {
    let top = level(floor);
    let paint = [paint::CONCRETE, paint::CONCRETE, paint::WOOD, paint::CONCRETE, paint::CONCRETE][floor];
    let all = Rect::new(-HALF.x, -HALF.y, HALF.x * 2.0, HALF.y * 2.0);
    let holes = holes(floor);
    for r in without(all, &holes) {
        b.block(vec3(r.x + r.w / 2.0, r.y + r.h / 2.0, top - SLAB), vec3(r.w, r.h, SLAB), paint);
        if floor == 3 {
            // Turf, which is no ceiling for the floor under it.
            b.seen(vec3(r.x + r.w / 2.0, r.y + r.h / 2.0, top - 0.1), vec3(r.w, r.h, 0.35), paint::GRASS);
        }
    }
    const EDGE: f32 = 1.2;
    for r in holes {
        let (x, y) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        for (at, size) in [
            (vec2(x, r.y - EDGE / 2.0), vec2(r.w + EDGE * 2.0, EDGE)),
            (vec2(x, r.y + r.h + EDGE / 2.0), vec2(r.w + EDGE * 2.0, EDGE)),
            (vec2(r.x - EDGE / 2.0, y), vec2(EDGE, r.h)),
            (vec2(r.x + r.w + EDGE / 2.0, y), vec2(EDGE, r.h)),
        ] {
            // None in a wall, where a flight goes along one.
            if at.x.abs() < HALF.x && at.y.abs() < HALF.y {
                b.seen(at.at_height(top - 0.1), size.at_height(0.4), paint::GOLD);
            }
        }
    }
}

/// Two flights from each floor to the next, along the walls and across from one another. No flight
/// begins where the last one ends, so whoever goes up goes by a part of each floor.
fn stairs(b: &mut Build) {
    let (x, y) = (HALF.x - STAIR / 2.0, HALF.y - STAIR / 2.0);
    let flights = [
        (vec2(-112.0, -y), 0.0, RISE),
        (vec2(x, 92.0), -FRAC_PI_2, RISE),
        (vec2(112.0, -y), PI, RISE),
        (vec2(x, 92.0), -FRAC_PI_2, TOP_RISE),
    ];
    for (floor, (foot, turn, rise)) in flights.into_iter().enumerate() {
        // In the color of the floor they lead to.
        let paint = COLORS.get(floor + 1).copied().unwrap_or(paint::SLATE);
        twice(b, floor, |b| b.stairs(foot.at_height(0.0), turn, STAIR, rise, paint));
    }
}

/// Four boxes in a square, each a jump over the last, the way they go up round it: `at` is the
/// middle of them, and the last two are under the hole.
fn boxes(b: &mut Build, at: Vec2, colors: [Color; 4]) {
    const WIDE: f32 = 22.0;
    for (k, (x, y)) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].into_iter().enumerate() {
        let foot = (at + vec2(x, y) * (WIDE / 2.0)).at_height(0.0);
        let high = 13.0 * (k + 1) as f32;
        b.block(foot, vec3(WIDE, WIDE, high), colors[k]);
        b.seen(foot + vec3(0.0, 0.0, high - 2.0), vec3(WIDE + 0.5, WIDE + 0.5, 2.1), paint::GOLD);
    }
}

/// The first floor: the pool, open all round it, with cabins in the middle of the long sides.
fn baths(b: &mut Build) {
    twice(b, 0, |b| {
        boxes(b, vec2(88.0, -28.0), [paint::TEAL, paint::WHITE, paint::TEAL, paint::WHITE]);
        // The wall of the cabins, with a hatch to dive through and a way by at each end.
        wall(b, (-92.0, -20.0), -55.0, 3.0, 30.0, &[((-62.0, -50.0), (9.0, 17.0))], paint::WHITE);
        b.seen(vec3(-56.0, -55.0, 24.0), vec3(72.2, 3.4, 3.0), paint::TEAL);
        for x in [-92.0, -20.0] {
            b.block(vec3(x, -55.0, 0.0), vec3(4.0, 9.0, 30.4), paint::TEAL);
        }
        // Benches to go over on the way from the door.
        b.block(vec3(18.0, -58.0, 0.0), vec3(5.0, 26.0, 7.0), paint::WOOD);
        b.block(vec3(40.0, -66.0, 0.0), vec3(5.0, 22.0, 7.0), paint::WOOD);
        // Posts at the pool.
        b.block(vec3(52.0, -40.0, 0.0), vec3(6.0, 6.0, RISE - SLAB), paint::WHITE);
        b.block(vec3(-52.0, -40.0, 0.0), vec3(6.0, 6.0, RISE - SLAB), paint::WHITE);
        // Towels, and a bar to go under feet first beside them.
        b.block(vec3(88.0, 14.0, 0.0), vec3(16.0, 12.0, 12.0), paint::GOLD);
    });
}

/// A rack along x from `x`, so many bays long: a board on posts to run on, over bays to run
/// through, and crates on it and under it by `loads`: `#` fills a bay, `-` is a crate on the board
/// alone, and `_` is low, to slide under or go over.
fn rack(b: &mut Build, x: f32, y: f32, loads: &str) {
    const BAY: f32 = 22.0;
    const DEEP: f32 = 13.0;
    const UP: f32 = 24.0;
    let long = BAY * loads.len() as f32;
    b.block(vec3(x + long / 2.0, y, UP - 2.0), vec3(long, DEEP, 2.0), paint::WOOD);
    for k in 0..=loads.len() {
        for side in [-1.0, 1.0] {
            b.block(vec3(x + BAY * k as f32, y + side * (DEEP / 2.0 - 0.8), 0.0), vec3(1.6, 1.6, UP - 2.0), paint::BLUE);
        }
    }
    let paints = [paint::BAMBOO, paint::TEAL, paint::BRICK];
    for (k, load) in loads.chars().enumerate() {
        let middle = x + BAY * (k as f32 + 0.5);
        let paint = paints[(k + (y.abs() as usize)) % 3];
        match load {
            '#' => _ = b.block(vec3(middle, y, 0.0), vec3(BAY - 3.0, DEEP - 1.0, UP - 2.0), paint),
            '-' => _ = b.block(vec3(middle, y, UP), vec3(10.0, 11.0, 8.0), paint),
            '_' => _ = b.block(vec3(middle, y, UNDER), vec3(BAY - 1.6, DEEP - 2.0, UP - 2.0 - UNDER), paint),
            _ => {}
        }
    }
}

/// The second floor: racks with lanes between them, and a way along their tops.
fn stores(b: &mut Build) {
    twice(b, 1, |b| {
        rack(b, -60.0, -56.0, " #_ ");
        rack(b, 46.0, -56.0, "- -");
        rack(b, 34.0, -80.0, " _# ");
        // Up to the next floor: a low stack and a high one.
        b.block(vec3(-92.0, -52.0, 0.0), vec3(28.0, 28.0, 22.0), paint::BAMBOO);
        b.block(vec3(-92.0, -59.0, 22.0), vec3(28.0, 14.0, 22.0), paint::BRICK);
        for (y, z, d) in [(-52.0, 20.0, 28.5), (-59.0, 42.0, 14.5)] {
            b.seen(vec3(-92.0, y, z), vec3(28.5, d, 2.1), paint::GOLD);
        }
        // Something to lift them with.
        b.block(vec3(84.0, 14.0, 0.0), vec3(22.0, 12.0, 9.0), paint::GOLD);
        b.block(vec3(90.0, 14.0, 9.0), vec3(8.0, 11.0, 11.0), paint::GLASS);
        b.block(vec3(71.0, 14.0, 0.0), vec3(2.0, 10.0, 26.0), paint::SLATE);
        // A bar over the shaft: two of them are a way across.
        shaft_bar(b, 17.0, 24.0);
    });
    b.trick("the bars over the pool", By::Swing, Level::Easy, vec3(-64.0, 0.0, RISE), vec3(50.0, 0.0, RISE));
}

/// A bar across the shaft at `x`, on two posts.
fn shaft_bar(b: &mut Build, x: f32, up: f32) {
    b.plank(vec3(x, -34.0, up), vec3(x, 34.0, up), 1.4, 1.4, paint::GOLD);
    for y in [-33.0, 33.0] {
        b.block(vec3(x, y, 0.0), vec3(1.6, 1.6, up - 1.4), paint::SLATE);
    }
}

/// How high the walls of the rooms are: a run up one gets hands on it, and one may go along on top.
const ROOM: f32 = 34.0;
/// A door in them, from its middle, and a window to go through over its sill.
const fn way(at: f32) -> Hole {
    ((at - 8.0, at + 8.0), (0.0, 22.0))
}
const fn window(at: f32) -> Hole {
    ((at - 7.0, at + 7.0), (8.0, 29.0))
}

/// The third floor: rooms with no ceiling of their own, each with two ways out or more.
fn rooms(b: &mut Build) {
    twice(b, 2, |b| {
        // Along the shaft, and square to it.
        wall(b, (-74.0, 100.0), -45.0, 4.0, ROOM, &[way(-58.0), window(-38.0), way(-12.0), way(34.0), window(66.0), way(88.0)], paint::PLASTER);
        let mut square = |x: f32, y: (f32, f32), paint: Color, holes: &[Hole]| {
            // From the south to the north: `along` of it is up the picture.
            let mut own = b.from(vec3(x, 0.0, 0.0), -FRAC_PI_2);
            wall(&mut own, y, 0.0, 4.0, ROOM, holes, paint);
        };
        square(-74.0, (43.0, 96.0), paint::TEAL, &[way(85.0)]);
        square(-30.0, (47.0, 96.0), paint::WHITE, &[way(58.0), window(80.0)]);
        square(22.0, (47.0, 78.0), paint::BRICK, &[way(66.0)]);
        square(100.0, (43.0, 78.0), paint::WHITE, &[way(62.0)]);
        square(56.0, (-43.0, 43.0), paint::TEAL, &[way(-26.0), window(0.0), way(26.0)]);
        square(100.0, (-43.0, 43.0), paint::WHITE, &[way(-32.0), way(8.0)]);
        // Up to the next floor: a chest, and rungs on the chimney over it.
        b.block(vec3(66.0, -75.0, 0.0), vec3(28.0, 5.9, RISE - 0.1), paint::BRICK);
        b.block(vec3(66.0, -64.0, 0.0), vec3(28.0, 16.0, 22.0), paint::WOOD);
        b.rungs(vec3(66.0, -72.0, 0.0), FRAC_PI_2, 24.0, [44.0, 54.0], paint::SLATE);
        // Tables, a bed and a sofa.
        b.block(vec3(-52.0, -74.0, 0.0), vec3(18.0, 11.0, 7.0), paint::WOOD);
        b.block(vec3(-8.0, -72.0, 0.0), vec3(10.0, 20.0, 7.0), paint::TEAL);
        b.block(vec3(78.0, 0.0, 0.0), vec3(16.0, 26.0, 7.0), paint::ORANGE);
        b.block(vec3(-102.0, -82.0, 0.0), vec3(12.0, 22.0, 7.0), paint::BLUE);
        // Boards over the shaft, a stride wide.
        b.plank(vec3(24.0, -31.0, 0.0), vec3(24.0, 31.0, 0.0), 6.0, 1.6, paint::WOOD);
    });
}

/// The fourth floor: hedges to go over and hedges to go round, beds, and bars on the way.
fn garden(b: &mut Build) {
    twice(b, 3, |b| {
        let hedge = |b: &mut Build, x: f32, y: f32, size: (f32, f32), high: f32| {
            b.block(vec3(x, y, 0.0), vec3(size.0, size.1, high), paint::LEAF);
        };
        // Bars to swing along by the shaft.
        for x in [-34.0, 0.0, 34.0] {
            b.rail(vec3(x, -58.0, 0.0), vec3(x, -36.0, 0.0), 24.0, paint::GOLD);
        }
        // Low ones across the way, high ones that hide who is behind them.
        hedge(b, -52.0, -68.0, (5.0, 34.0), 8.0);
        hedge(b, -78.0, -62.0, (6.0, 30.0), 22.0);
        hedge(b, 92.0, -44.0, (24.0, 6.0), 22.0);
        hedge(b, 66.0, -30.0, (30.0, 5.0), 8.0);
        hedge(b, 60.0, 14.0, (6.0, 32.0), 22.0);
        hedge(b, 88.0, 6.0, (28.0, 5.0), 8.0);
        // A bed with a tree in it, and stones to go along on.
        b.block(vec3(-20.0, -76.0, 0.0), vec3(24.0, 20.0, 8.0), paint::BRICK);
        b.solid("trunk", vec3(-20.0, -76.0, 7.0), 0.6, 0.45);
        for (x, y, z, turn, scale) in [(-20.0, -76.0, 46.0, 0.0, 0.75), (-12.0, -70.0, 40.0, 2.0, 0.6), (-30.0, -72.0, 41.0, 4.0, 0.6)] {
            b.leaves(vec3(x, y, z), turn, scale, turn as usize);
        }
        // A board to leap off, down to the pool.
        b.block(vec3(0.0, -27.0, -1.6), vec3(9.0, 22.0, 1.7), paint::WHITE);
    });
}

/// What stands on the roof.
fn roof(b: &mut Build) {
    twice(b, FLOORS, |b| {
        // Vents, to go over or up on.
        b.block(vec3(-60.0, -66.0, 0.0), vec3(26.0, 14.0, 9.0), paint::SLATE);
        b.block(vec3(4.0, -70.0, 0.0), vec3(12.0, 26.0, 13.0), paint::CONCRETE);
        b.block(vec3(70.0, -58.0, 0.0), vec3(30.0, 5.0, 8.0), paint::BRICK);
        // A court, painted on it.
        b.seen(vec3(74.0, -22.0, -0.1), vec3(56.0, 100.0, 0.4), paint::ORANGE);
        b.seen(vec3(74.0, -22.0, -0.1), vec3(50.0, 1.6, 0.6), paint::WHITE);
        for x in [-25.0, 25.0] {
            b.seen(vec3(74.0 + x, -22.0, -0.1), vec3(1.6, 94.0, 0.6), paint::WHITE);
        }
        for y in [-47.0, 47.0] {
            b.seen(vec3(74.0, -22.0 + y, -0.1), vec3(51.6, 1.6, 0.6), paint::WHITE);
        }
    });
    b.mark("the roof of the tag house", Level::Easy, vec3(80.0, 60.0, ROOF));
}

/// Where each floor is, for who asks for a way there.
fn names(b: &mut Build) {
    for (floor, name) in NAMES.into_iter().enumerate() {
        b.mark(name, Level::Easy, vec3(-44.0, -36.0, level(floor)));
    }
}

/// The strokes of a sign, each from where to where across it and up it, of 5 by 8.
fn strokes(sign: char) -> &'static [[f32; 4]] {
    match sign {
        'T' => &[[0.0, 5.0, 6.4, 8.0], [1.7, 3.3, 0.0, 6.4]],
        'A' => &[[0.0, 1.6, 0.0, 8.0], [3.4, 5.0, 0.0, 8.0], [1.6, 3.4, 6.4, 8.0], [1.6, 3.4, 2.6, 4.2]],
        'G' => &[[0.0, 1.6, 0.0, 8.0], [1.6, 5.0, 6.4, 8.0], [1.6, 5.0, 0.0, 1.6], [3.4, 5.0, 1.6, 4.4], [2.4, 3.4, 2.8, 4.4]],
        '1' => &[[1.8, 3.4, 0.0, 8.0], [0.6, 1.8, 5.2, 6.8]],
        '2' => &[[0.0, 5.0, 6.4, 8.0], [3.4, 5.0, 3.2, 6.4], [0.0, 3.4, 3.2, 4.8], [0.0, 1.6, 0.0, 3.2], [1.6, 5.0, 0.0, 1.6]],
        '3' => &[[0.0, 3.4, 6.4, 8.0], [3.4, 5.0, 0.0, 8.0], [0.8, 3.4, 3.2, 4.8], [0.0, 3.4, 0.0, 1.6]],
        '4' => &[[0.0, 1.6, 2.6, 8.0], [3.4, 5.0, 0.0, 8.0], [1.6, 3.4, 2.6, 4.2]],
        _ => &[],
    }
}

/// A sign on a wall, `at` its foot in the middle, `high` and as thick as it stands out.
fn sign(b: &mut Build, at: Vec3, high: f32, thick: f32, sign: char, paint: Color) {
    let one = high / 8.0;
    for &[x0, x1, z0, z1] in strokes(sign) {
        let foot = at + vec3(((x0 + x1) / 2.0 - 2.5) * one, 0.0, z0 * one);
        b.seen(foot, vec3((x1 - x0) * one, thick, (z1 - z0) * one), paint);
    }
}

/// The four walls: how each is turned, how far it goes to each side and how far off it is.
const WALLS: [(f32, f32, f32); 4] = [(0.0, HALF.x, HALF.y), (PI, HALF.x, HALF.y), (FRAC_PI_2, HALF.y, HALF.x), (-FRAC_PI_2, HALF.y, HALF.x)];
/// The windows are this far apart, and so wide, and from so high over their floor to so high.
const BAY: f32 = 32.0;
const PANE: (f32, f32, f32) = (15.0, 20.0, 48.0);
/// The number of a floor hangs in the place of a window on each wall.
const NUMBER: f32 = 80.0;

/// The windows along a wall that goes `half` to each side: their middles.
fn windows(half: f32) -> impl Iterator<Item = f32> {
    let count = (half * 2.0 / BAY) as i32;
    (0..count).map(move |k| (k as f32 + 0.5 - count as f32 / 2.0) * BAY)
}

/// What is only seen on the walls inside: the color of each floor all round it, its number, the
/// frames of the windows, and how the floors look.
fn within(b: &mut Build) {
    for (floor, color) in COLORS.into_iter().enumerate() {
        for (turn, half, off) in WALLS {
            let mut b = b.from(vec3(0.0, 0.0, level(floor)), turn);
            let doors: &[(f32, f32)] = if floor == 0 && half == HALF.x { &[(-DOOR.1, -DOOR.0)] } else { &[] };
            let mut from = -half;
            for &(low, high) in doors.iter().chain(&[(half, half)]) {
                b.seen(vec3((from + low) / 2.0, -off, 0.0), vec3(low - from, 0.5, 12.0), color);
                from = high;
            }
            b.seen(vec3(0.0, -off, 51.0), vec3(half * 2.0, 0.5, 2.0), color);
            let number = if half == HALF.x { NUMBER } else { 48.0 };
            sign(&mut b, vec3(number, -off, 20.0), 27.0, 0.8, ['1', '2', '3', '4'][floor], color);
            for x in windows(half).filter(|x| *x != number) {
                b.seen(vec3(x, -off, PANE.1 - 1.4), vec3(PANE.0 + 3.0, 0.5, PANE.2 - PANE.1 + 2.8), paint::SLATE);
            }
        }
    }
    // Pale flags round the pool, and mats along its sides.
    twice(b, 0, |b| {
        b.seen(vec3(0.0, -64.5, -0.1), vec3(256.0, 63.0, 0.35), paint::CHALK);
        b.seen(vec3(96.5, 0.0, -0.1), vec3(63.0, 66.0, 0.35), paint::CHALK);
        b.seen(vec3(64.0, -87.0, -0.1), vec3(24.0, 18.0, 0.6), paint::TEAL);
        for k in 0..3 {
            b.seen(vec3(-30.0 + 30.0 * k as f32, -37.0, -0.1), vec3(9.0, 5.0, 0.6), [paint::GOLD, paint::TEAL, paint::ORANGE][k]);
        }
    });
    // Lanes between the racks.
    twice(b, 1, |b| {
        for (x, y, w, d) in [(-10.0, -46.0, 140.0, 1.0), (24.0, -68.0, 1.0, 44.0), (112.0, -60.0, 1.0, 60.0)] {
            b.seen(vec3(x, y, -0.1), vec3(w, d, 0.35), paint::GOLD);
        }
    });
    // Rugs, and pictures on the walls of the rooms.
    twice(b, 2, |b| {
        for (x, y, w, d, color) in [(-52.0, -72.0, 30.0, 30.0, paint::TEAL), (-6.0, -66.0, 24.0, 32.0, paint::BRICK), (78.0, 0.0, 30.0, 52.0, paint::BLUE), (-100.0, -80.0, 34.0, 26.0, paint::GOLD), (46.0, -60.0, 20.0, 22.0, paint::LEAF)] {
            b.seen(vec3(x, y, -0.1), vec3(w, d, 0.4), color);
        }
        for (x, color) in [(-22.0, paint::ORANGE), (4.0, paint::TEAL), (50.0, paint::BLUE)] {
            b.seen(vec3(x, -47.0, 13.0), vec3(8.0, 0.6, 10.0), paint::WHITE);
            b.seen(vec3(x, -47.2, 14.5), vec3(5.4, 0.6, 7.0), color);
        }
    });
    // Paths in the garden, and what grows there.
    twice(b, 3, |b| {
        b.seen(vec3(16.0, -45.0, 0.1), vec3(130.0, 13.0, 0.35), paint::SAND);
        b.seen(vec3(50.0, 0.0, 0.1), vec3(14.0, 76.0, 0.35), paint::SAND);
        for (name, x, y, z, turn, scale) in [
            ("flowers_a", -12.0, -84.0, 8.0, 0.0, 1.0), ("flowers_b", -28.0, -70.0, 8.0, 1.0, 1.0), ("fern", -11.0, -69.0, 8.0, 2.0, 0.9),
            ("fern", 98.0, -84.0, 0.2, 0.4, 1.3), ("bush_a", 90.0, -88.0, 0.2, 1.4, 0.9), ("flowers_b", 82.0, -86.0, 0.2, 0.0, 1.1),
            ("grass_a", -96.0, -62.0, 0.2, 0.0, 1.0), ("fern", -70.0, -88.0, 0.2, 0.7, 1.2), ("flowers_a", 78.0, -22.0, 0.2, 2.0, 1.0),
            ("grass_b", 100.0, -30.0, 0.2, 2.0, 1.1), ("pot_b", 104.0, 30.0, 0.0, 0.0, 1.1), ("palm", 104.0, 30.0, 0.0, 0.6, 0.72),
        ] {
            b.solid(name, vec3(x, y, z), turn, scale).hard = false;
        }
    });
}

/// What is seen of it from outside: windows, a band for each floor, its name, and the way to it.
fn without_it(b: &mut Build) {
    for (turn, half, off) in WALLS {
        let mut b = b.from(Vec3::ZERO, turn);
        let off = off + WALL;
        for (floor, color) in COLORS.into_iter().enumerate() {
            let foot = level(floor);
            b.seen(vec3(0.0, off, foot + RISE - 7.0), vec3((half + WALL) * 2.0 + 1.6, 1.6, 5.0), paint::CHALK);
            for x in windows(half) {
                // Its name is over the last of them.
                if floor == 3 && x.abs() < 70.0 {
                    continue;
                }
                b.seen(vec3(x, off, foot + PANE.1 - 2.0), vec3(PANE.0 + 4.0, 1.2, PANE.2 - PANE.1 + 4.0), color);
                b.seen(vec3(x, off, foot + PANE.1), vec3(PANE.0, 2.0, PANE.2 - PANE.1), paint::GLASS);
                b.seen(vec3(x, off, foot + PANE.1 + 13.0), vec3(PANE.0 + 0.6, 2.4, 1.2), color);
            }
        }
        for (k, letter) in "TAG".chars().enumerate() {
            sign(&mut b, vec3((k as f32 - 1.0) * 36.0, off, level(3) + 12.0), 46.0, 5.0, letter, paint::WHITE);
        }
        b.seen(vec3(0.0, off, ROOF + PARAPET - 3.0), vec3((half + WALL) * 2.0 + 2.4, 2.4, 3.6), paint::CHALK);
        // The door, under a roof of its own, with mats before it.
        if half == HALF.x {
            let x = (DOOR.0 + DOOR.1) / 2.0;
            b.block(vec3(x, off + 5.0, DOOR_HIGH + 2.0), vec3(36.0, 10.0, 2.0), paint::TEAL);
            for side in [-1.0, 1.0] {
                b.seen(vec3(x + side * 13.55, off, 0.0), vec3(3.0, 1.6, DOOR_HIGH + 2.0), paint::WHITE);
                b.solid("pot_b", vec3(x + side * 22.0, off + 6.0, 0.0), 0.0, 1.2).hard = false;
                b.solid("palm", vec3(x + side * 22.0, off + 6.0, 0.0), side, 0.6).hard = false;
            }
            b.seen(vec3(x, off + 8.0, -0.1), vec3(22.0, 14.0, 0.45), paint::GOLD);
        }
    }
    // A road to its south door from the garage's, and one round to the other.
    let (door, south) = ((DOOR.0 + DOOR.1) / 2.0, 170.0);
    b.seen(vec3((door + 300.0) / 2.0 - 7.0, south, -0.1), vec3(300.0 - door + 14.0, 16.0, 0.34), paint::SAND);
    b.seen(vec3(door, (HALF.y + WALL + south) / 2.0, -0.1), vec3(16.0, south - HALF.y - WALL, 0.38), paint::SAND);
    b.seen(vec3(150.0, (south - 116.0) / 2.0, -0.1), vec3(16.0, south + 116.0, 0.38), paint::SAND);
    b.seen(vec3((150.0 - door) / 2.0, -124.0, -0.1), vec3(150.0 + door + 16.0, 16.0, 0.34), paint::SAND);
    // A sign where one comes from the garage.
    for (x, y) in [(196.0, 156.0)] {
        b.block(vec3(x, y, 0.0), vec3(1.8, 1.8, 24.0), paint::SLATE);
        b.block(vec3(x, y, 24.0), vec3(26.0, 2.0, 13.0), paint::ORANGE);
        for turn in [0.0, PI] {
            let mut own = b.from(vec3(x, y, 24.0), turn);
            for (k, letter) in "TAG".chars().enumerate() {
                sign(&mut own, vec3((k as f32 - 1.0) * 7.6, 1.1, 2.2), 8.6, 0.4, letter, paint::WHITE);
            }
        }
    }
}

/// How much an eye is in the house, from 0 outside, in its doors and on its roof to 1 a few steps
/// from there.
pub fn within_it(eye: Vec3) -> f32 {
    let off = eye.ground() - MIDDLE;
    let deep = HALF.y + WALL - off.y.abs();
    if off.x.abs() > HALF.x + WALL || deep < 0.0 || eye.z > ROOF {
        return 0.0;
    }
    let door = (DOOR.0 + DOOR.1) / 2.0 * off.y.signum();
    let by_it = (off.x - door).abs() < 18.0 && eye.z < DOOR_HIGH + 6.0;
    (if by_it { deep } else { 99.0 }.min(ROOF - eye.z) / 18.0).clamp(0.0, 1.0)
}

/// The shade, which is all there is under a roof: warmer and less of it, by how much one is in.
pub(super) fn shade(outside: Color, is_in: f32) -> Color {
    let inside = Color::rgba(150, 128, 150, 30);
    let one = |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * is_in).round() as u8;
    Color::rgba(one(outside.r, inside.r), one(outside.g, inside.g), one(outside.b, inside.b), one(outside.a, inside.a))
}

/// What of the island is seen from an eye, by the side a part is on, its middle and how far it goes
/// from there. Its windows show nothing of what is behind them, so
/// from inside there is only what is seen through a door, and from outside the same the other way.
pub(crate) fn seen_from(eye: Vec3) -> impl Fn(Side, Vec3, f32) -> bool {
    let off = eye.ground() - MIDDLE;
    let is_in = off.x.abs() < HALF.x + WALL && off.y.abs() < HALF.y + WALL && eye.z < ROOF;
    move |side: Side, middle: Vec3, round: f32| {
        let house = side == Side::In;
        if side == Side::Wall || house == is_in || house && eye.z > ROOF - 1.0 {
            return true;
        }
        if house && middle.z > RISE * 2.0 {
            return false;
        }
        // By a door: where the line to it is in its wall, as wide there as the part looks.
        [1.0, -1.0].into_iter().any(|side| {
            let wall = (HALF.y + WALL / 2.0) * side;
            let to = middle.ground() - MIDDLE;
            let (here, there) = ((off.y - wall).abs(), (to.y - wall).abs());
            if there < round && here < 40.0 {
                return true;
            }
            if (off.y - wall) * (to.y - wall) > 0.0 && there > round {
                return false;
            }
            let share = here / (here + there).max(1.0);
            let (x, z) = (off.x + (to.x - off.x) * share, eye.z + (middle.z - eye.z) * share);
            let wide = round * share + 3.0;
            let door = (DOOR.0 + DOOR.1) / 2.0 * side;
            (x - door).abs() < (DOOR.1 - DOOR.0) / 2.0 + wide && z < DOOR_HIGH + wide
        })
    }
}

/// Where a part of the island is as far as the house goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Side {
    /// In it, or on its roof.
    In,
    /// Its walls and the ground, which are seen from both sides.
    Wall,
    Out,
}

/// Which side a part is on, by its middle.
pub(crate) fn side(part: &Part) -> Side {
    let off = part.at.ground() - MIDDLE;
    let over = off.x.abs() < HALF.x + 0.6 && off.y.abs() < HALF.y + 0.6 && part.at.z > BED - 2.0;
    match part.tag.0 {
        "ground" if over && part.paint != paint::TEAL => Side::Wall,
        "ground" | "water" | "taghouse" if over => Side::In,
        "taghouse" if part.hard && off.x.abs() < HALF.x + WALL && off.y.abs() < HALF.y + WALL => Side::Wall,
        _ => Side::Out,
    }
}

/// The lamps of a floor hang here, and one more the other way round for each.
const LAMPS: [Vec2; 4] = [vec2(-90.0, -66.0), vec2(-30.0, -66.0), vec2(30.0, -66.0), vec2(90.0, -66.0)];
const LAMPLIGHT: Color = Color::hex(0xff_d9_9a);
const DAYLIGHT: Color = Color::hex(0xdc_ee_f2);

/// What gives light in the house, for an eye at `eye`: the day in its windows, and its lamps.
pub fn draw(d: &mut DrawList, eye: Vec3) {
    let is_in = within_it(eye);
    // Down through the roof one sees the top floors.
    let off = eye.ground() - MIDDLE;
    let over = eye.z > ROOF - 1.0 && off.x.abs() < HALF.x + WALL && off.y.abs() < HALF.y + WALL;
    if is_in <= 0.0 && !over {
        return;
    }
    let middle = MIDDLE.at_height(0.0);
    let mut id = 0;
    for (floor, paint) in COLORS.into_iter().enumerate() {
        let foot = level(floor);
        for (turn, half, off) in WALLS {
            let ahead = Vec2::from_angle(turn);
            let number = if half == HALF.x { NUMBER } else { 48.0 };
            for x in windows(half).filter(|x| *x != number) {
                for (low, high) in [(PANE.1, PANE.1 + 13.0), (PANE.1 + 14.4, PANE.2)] {
                    let at = middle + (ahead * x + ahead.perpendicular() * -off).at_height(foot + (low + high) / 2.0);
                    d.block(at, vec3(PANE.0, 0.8, high - low), DAYLIGHT).turn(turn).no_shadow().shine(0.85).tag("taghouse", 1);
                }
            }
        }
        let high = foot + if floor + 1 == FLOORS { TOP_RISE } else { RISE } - SLAB;
        for (k, at) in LAMPS.into_iter().chain(LAMPS.map(|at| at * -1.0)).enumerate() {
            let at = middle + at.at_height(high - 7.0);
            d.block(at, vec3(12.0, 5.0, 1.4), LAMPLIGHT).no_shadow().shine(1.0).tag("taghouse", 2);
            d.block(at + vec3(0.0, 0.0, 1.4), vec3(13.0, 6.0, 1.4), paint).no_shadow().tag("taghouse", 3);
            d.block(at + vec3(0.0, 0.0, 4.6), vec3(0.6, 0.6, 5.0), paint::SLATE).no_shadow().tag("taghouse", 3);
            // Those of the floor one is on, and going up or down they come and go.
            let near = 1.0 - ((eye.z - foot - 22.0).abs() - 26.0).max(0.0) / 16.0;
            if near > 0.0 {
                d.lamp(at - vec3(0.0, 0.0, 8.0), 92.0, LAMPLIGHT).strength(0.55 * near * is_in).tag("light", 1000 + id + k as u32);
            }
        }
        id += 8;
    }
}
