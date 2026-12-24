//! Tall houses close together, after the roofs of Hong Kong and Tokyo: gaps of three
//! to five meters a long way up, coolers and pipes on the walls, stairs outside, and
//! a face of bamboo scaffold to go up by.

use super::*;
use std::f32::consts::{FRAC_PI_2, PI};

/// A tower: its middle, its size and its height.
type Tall = (f32, f32, f32, f32, f32);

/// The front row first, each row higher than the one before it.
const TOWERS: [Tall; 9] = [
    (-128.0, 118.0, 92.0, 84.0, 72.0),
    (-8.0, 122.0, 100.0, 78.0, 84.0),
    (120.0, 116.0, 104.0, 86.0, 72.0),
    (-130.0, 4.0, 88.0, 92.0, 96.0),
    (-6.0, 8.0, 96.0, 96.0, 96.0),
    (122.0, 2.0, 92.0, 90.0, 108.0),
    (-135.0, -116.0, 78.0, 88.0, 120.0),
    (0.0, -112.0, 84.0, 92.0, 132.0),
    (137.0, -114.0, 82.0, 84.0, 150.0),
];

pub(super) fn build(b: &mut Build) {
    let paints = [paint::TEAL, paint::PLASTER, paint::BRICK, paint::WHITE, paint::SLATE, paint::PLASTER, paint::BRICK, paint::TEAL, paint::WHITE];
    for (index, &(x, y, wide, deep, high)) in TOWERS.iter().enumerate() {
        let color = paints[index];
        let mut tall = b.from(vec3(x, y, 0.0), 0.0);
        tall.block(Vec3::ZERO, vec3(wide, deep, high), color);
        // Rows of windows, and coolers under some of them, a hop apart.
        let floors = (high / 24.0) as u32;
        for floor in 0..floors {
            let z = 24.0 * floor as f32 + 9.0;
            tall.seen(vec3(0.0, 0.0, z), vec3(wide - 8.0, deep + 0.7, 8.0), paint::GLASS);
            tall.seen(vec3(0.0, 0.0, z), vec3(wide + 0.7, deep - 8.0, 8.0), paint::GLASS);
        }
        let mut rng = Rng::new(60 + index as u64);
        // A line of coolers to climb by on two sides of each, from as low as the roofs
        // beside it.
        for (side, out) in [(0, FRAC_PI_2), (1, 0.0), (2, -FRAC_PI_2), (3, PI)] {
            let off = if side % 2 == 0 { deep / 2.0 } else { wide / 2.0 };
            let along = if side % 2 == 0 { wide } else { deep };
            let mut z = 23.5;
            let line = rng.range_f32(-0.3, 0.3) * along;
            let mut k = 0;
            while z < high - 5.0 {
                let s = line + if k % 2 == 0 { 0.0 } else { 3.0 };
                let way = Vec2::from_angle(out);
                let at = way * (off + 2.2) + way.perpendicular() * s;
                tall.turned(at.at_height(z - 5.0), vec3(4.4, 9.0, 5.0), out, paint::WHITE);
                z += 11.0;
                k += 1;
            }
        }
        // On the roof: a hut over the stairs, coolers, a tank, a vent.
        let (hx, hy) = (wide * 0.22, -deep * 0.2);
        tall.block(vec3(hx, hy, high), vec3(24.0, 18.0, 19.0), color);
        tall.seen(vec3(hx, hy + 9.0, high), vec3(8.0, 0.6, 15.0), paint::ROAD);
        for k in 0..3 {
            let at = vec3(-wide * 0.34 + 13.0 * k as f32, -deep * 0.33, high);
            tall.block(at, vec3(8.0, 8.0, 7.5), paint::STONE);
        }
        match index % 3 {
            0 => {
                tall.solid("tank", vec3(-wide * 0.24, deep * 0.16, high), 0.3, 0.9);
            }
            1 => {
                tall.solid("pipe", vec3(9.0, deep * 0.2, high), 0.1, 0.8);
            }
            _ => {
                // A sign on legs, its back a frame to climb.
                for z in [10.0, 20.5, 31.0] {
                    tall.plank(vec3(-36.0, deep * 0.3, high + z), vec3(20.0, deep * 0.3, high + z), 1.6, 1.6, paint::SLATE);
                }
                for x in [-34.0, -8.0, 18.0] {
                    tall.block(vec3(x, deep * 0.3, high), vec3(1.6, 1.6, 33.0), paint::SLATE);
                }
                let sign = tall.seen(vec3(-8.0, deep * 0.3 + 1.4, high + 9.0), vec3(54.0, 0.8, 23.0), paint::ORANGE);
                sign.tag.0 = "sign";
            }
        }
        tall.seen(vec3(hx + 8.0, hy, high + 19.0), vec3(0.6, 0.6, 26.0), paint::SLATE);
        // Signs that stand out over the street, by the edge of a wall.
        let bright = [paint::GOLD, paint::ORANGE, paint::BLUE][index % 3];
        // The one behind the bamboo has none.
        if index == 1 {
            continue;
        }
        tall.block(vec3(-wide * 0.42, deep / 2.0 + 5.0, high * 0.42), vec3(1.6, 9.0, 30.0), bright);
    }
    // Pipes from house to house.
    for (a, c) in [
        (vec3(-82.0, 100.0, 66.0), vec3(-58.0, 100.0, 66.0)),
        (vec3(42.0, 140.0, 64.0), vec3(68.0, 140.0, 64.0)),
        (vec3(-86.0, 20.0, 88.0), vec3(-54.0, 20.0, 88.0)),
        (vec3(42.0, -20.0, 86.0), vec3(76.0, -20.0, 86.0)),
        (vec3(-20.0, 56.0, 78.0), vec3(-20.0, 83.0, 78.0)),
        (vec3(-98.6, -121.3, 112.6), vec3(-42.0, -121.3, 112.6)),
        (vec3(110.0, -72.0, 100.0), vec3(110.0, -43.0, 100.0)),
    ] {
        b.plank(a, c, 2.6, 2.6, paint::SLATE);
    }
    // Stairs outside the first house, back and forth up its end.
    let mut stairs = b.from(vec3(-174.0, 118.0, 0.0), FRAC_PI_2);
    for flight in 0..3 {
        let z = 24.0 * flight as f32;
        let (from, to, y) = if flight % 2 == 0 { (-24.0, 22.0, 13.0) } else { (22.0, -24.0, 5.0) };
        // Its foot goes a little into the landing, so nothing stands up there.
        stairs.plank(vec3(from, y, z - if flight == 0 { 1.0 } else { 0.4 }), vec3(to, y, z + 24.0), 7.6, 1.4, paint::ORANGE);
        let end = if flight % 2 == 0 { 28.0 } else { -30.0 };
        stairs.block(vec3(end, 9.0, z + 22.6), vec3(12.4, 16.0, 1.4), paint::SLATE);
        for y in [1.8, 16.2] {
            stairs.block(vec3(end + 5.0 * end.signum(), y, 0.0), vec3(1.2, 1.2, z + 22.6), paint::SLATE);
        }
    }
    // Bamboo over the front of the middle one: poles, and boards a hop apart.
    let mut bamboo = b.from(vec3(-8.0, 161.0, 0.0), 0.0);
    for x in [-44.0, -22.0, 0.0, 22.0, 44.0] {
        for y in [2.0, 10.0] {
            bamboo.block(vec3(x, y, 0.0), vec3(1.1, 1.1, 92.0), paint::BAMBOO);
        }
    }
    for level in 0..4 {
        let z = 22.0 + 21.0 * level as f32;
        bamboo.block(vec3(0.0, 6.0, z - 1.2), vec3(90.0, 7.0, 1.2), paint::BAMBOO);
        if level < 3 {
            bamboo.plank(vec3(-48.0, 11.2, z + 10.5), vec3(48.0, 11.2, z + 10.5), 1.2, 1.2, paint::BAMBOO);
        }
        let (a, c) = if level % 2 == 0 { (-44.0, 0.0) } else { (44.0, 0.0) };
        let brace = bamboo.plank(vec3(a, 11.6, z), vec3(c, 11.6, z + 21.0), 0.8, 0.8, paint::BAMBOO);
        brace.hard = false;
    }
    b.mark("the first roof", Level::Easy, vec3(-128.0, 130.0, 72.0));
    b.mark("the roof behind the bamboo", Level::Easy, vec3(-30.0, 118.0, 84.0));
    b.mark("the middle roof", Level::Easy, vec3(-24.0, 30.0, 96.0));
    b.mark("the back roof", Level::Hard, vec3(-20.0, -90.0, 132.0));
    b.mark("the highest roof", Level::Wild, vec3(110.0, -90.0, 150.0));
    b.chair(vec3(164.0, -80.0, 150.0), 2.4, paint::ORANGE);

    // Two landings in the lane under the first pipe, which is a bar like any other.
    for (y, long) in [(159.0, 32.0), (40.0, 32.0)] {
        b.block(vec3(-70.0, y, 45.0), vec3(23.0, long, 2.0), paint::SLATE);
    }
    b.trick("the pipe in the lane", By::Swing, Level::Hard, vec3(-70.0, 169.0, 47.0), vec3(-70.0, 47.0, 47.0));
    // The lift house of one at the back, with nothing to hold on its walls.
    b.block(vec3(-107.0, -81.0, 120.0), vec3(16.0, 16.0, 34.0), paint::PLASTER);
    b.trick("the lift house", By::Up, Level::Easy, vec3(-160.0, -81.0, 120.0), vec3(-109.0, -81.0, 154.0));
    b.flow("over the tall houses and down to the street", Level::Hard, vec3(-130.0, -102.0, 120.0), &[
        (Go::Leap, vec3(-32.0, -104.0, 132.0)),
        (Go::Run, vec3(-36.0, -76.0, 132.0)),
        (Go::Leap, vec3(-48.0, -16.0, 96.0)),
        (Go::Run, vec3(-49.0, 36.0, 96.0)),
        (Go::Leap, vec3(-51.0, 106.0, 84.0)),
        (Go::Leap, vec3(-96.0, 122.0, 72.0)),
        (Go::Roll, vec3(-124.0, 194.0, 0.0)),
    ]);
    b.line("down to the sign", Level::Easy, vec3(20.0, 130.0, 84.0), vec3(80.0, 130.0, 72.0));
    b.line("up to the highest roof", Level::Wild, vec3(8.0, -109.0, 132.0), vec3(106.0, -109.0, 150.0));
    b.line("up to the back roof", Level::Hard, vec3(-130.0, -102.0, 120.0), vec3(-33.0, -104.0, 132.0));
    b.mark("the first roof of the front row's end", Level::Easy, vec3(136.0, 124.0, 72.0));

    // A shutter half down in the back lane, and a pipe over a vent on the end roof.
    let mut lane = b.from(vec3(56.0, -96.0, 0.0), FRAC_PI_2);
    lane.slot(Vec3::ZERO, 16.0, (10.0, 7.5, 16.0), paint::TEAL, paint::SLATE);
    lane.trick("the shutter in the back lane", By::Dive, Level::Easy, vec3(-40.0, 0.0, 0.0), vec3(66.0, 0.0, 0.0));
    b.under_bar(vec3(112.0, 120.0, 72.0), 16.0, (7.0, 16.5), [paint::STONE, paint::SLATE, paint::GOLD, paint::SLATE]);
    b.trick("the pipe over the vent", By::Bar, Level::Easy, vec3(80.0, 120.0, 72.0), vec3(144.0, 120.0, 72.0));
}
