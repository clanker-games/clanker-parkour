//! Concrete made for sitting and walking and used for everything else: low walls at
//! a stride's distance, steps, rails down a slope, a wall that leans, a sculpture to
//! climb, and flats with decks along them. After the estates and the South Bank of
//! London, the low walls and rails of Madrid, the leaning sea wall of Brighton, and
//! the towns south of Paris where it began.

use super::*;
use std::f32::consts::{FRAC_PI_2, PI};

pub(super) fn build(b: &mut Build) {
    // The terraces: two steps of three quarters of a meter, and walls to vault set
    // from two to three meters apart, some a little askew.
    b.block(vec3(-104.0, -72.0, 0.0), vec3(112.0, 104.0, 6.0), paint::CONCRETE);
    b.block(vec3(-114.0, -84.0, 6.0), vec3(92.0, 80.0, 6.0), paint::CONCRETE);
    let walls = [
        (-146.0, -60.0, 30.0, 0.0, 8.0), (-128.0, -60.0, 26.0, 0.0, 8.0), (-107.0, -62.0, 28.0, 0.12, 8.0),
        (-84.0, -60.0, 30.0, 0.0, 12.0), (-140.0, -104.0, 30.0, FRAC_PI_2, 8.0), (-104.0, -106.0, 28.0, FRAC_PI_2 + 0.1, 8.0),
        (-86.0, -96.0, 20.0, 0.0, 16.0),
    ];
    for (x, y, long, turn, high) in walls {
        b.turned(vec3(x, y, 12.0), vec3(2.4, long, high), turn, paint::CONCRETE);
    }
    for (x, y, long, turn) in [(-62.0, -96.0, 34.0, 0.0), (-62.0, -52.0, 26.0, 0.1), (-104.0, -34.0, 40.0, FRAC_PI_2)] {
        b.turned(vec3(x, y, 6.0), vec3(2.4, long, 8.0), turn, paint::CONCRETE);
    }
    b.mark("the low walls", Level::Easy, vec3(-128.0, -60.0, 20.0));

    // Blocks a foot wide on top and all of another height: a maze to go over.
    let mut rng = Rng::new(77);
    let mut maze = b.from(vec3(-108.0, 20.0, 0.0), 0.0);
    for i in 0..5 {
        for j in 0..3 {
            let at = vec2(-46.0 + 23.0 * i as f32, 23.0 * j as f32) + vec2(rng.range_f32(-2.0, 2.0), rng.range_f32(-2.0, 2.0));
            let high = [8.0, 11.0, 14.0, 17.0, 20.0][rng.index(5)];
            maze.turned(at.at_height(0.0), vec3(8.0, 8.0, high), rng.range_f32(-0.15, 0.15), paint::CONCRETE);
        }
    }

    // A slope with six rails down it, each half a meter under the last.
    let mut slope = b.from(vec3(20.0, -112.0, 0.0), 0.0);
    slope.block(vec3(-22.0, 0.0, 0.0), vec3(24.0, 46.0, 24.0), paint::CONCRETE);
    slope.plank(vec3(-10.4, 0.0, 24.0), vec3(74.0, 0.0, -1.0), 46.0, 6.0, paint::CONCRETE);
    for k in 0..6 {
        let x = 2.0 + 13.0 * k as f32;
        let foot = 24.0 - (x + 10.4) * 25.0 / 84.4;
        slope.rail(vec3(x, -20.0, foot - 0.6), vec3(x, 20.0, foot - 0.6), 9.0, paint::ORANGE);
    }
    slope.stairs(vec3(-22.0, 69.0, 0.0), -FRAC_PI_2, 20.0, 24.0, paint::CONCRETE);
    slope.mark("the top of the rails", Level::Easy, vec3(-22.0, 0.0, 24.0));

    // The wall that leans: up it at a run on the low side, and over the high side
    // with a hand from the step.
    let lean = 80.0_f32.to_radians();
    for (x, long, high) in [(94.0, 40.0, 32.0), (134.0, 40.0, 35.0)] {
        let wall = b.put(Form::Block { size: vec3(high / trig::sin(lean), long, 5.0) }, vec3(x, -90.0, high / 2.0 - 1.0), FRAC_PI_2, paint::CONCRETE);
        wall.tilt = lean;
    }
    b.block(vec3(134.0, -108.0, 0.0), vec3(40.0, 30.0, 12.0), paint::CONCRETE);
    b.block(vec3(150.0, -70.0, 0.0), vec3(8.0, 8.0, 11.0), paint::CONCRETE);

    // The sail: slabs on edge that swing out and back as they go up, with holes to
    // go through and shelves to rest on.
    let mut sail = b.from(vec3(-10.0, 16.0, 0.0), 0.45);
    let shape = [(0.0, 54.0), (3.0, 50.0), (7.0, 50.0), (10.0, 46.0), (11.0, 44.0), (9.0, 40.0), (5.0, 36.0), (0.0, 32.0), (-6.0, 26.0), (-17.0, 28.0)];
    for (k, (x, wide)) in shape.into_iter().enumerate() {
        let z = if k == 0 { 0.0 } else { 23.0 + 11.0 * (k - 1) as f32 };
        let high = if k == 0 { 23.0 } else { 11.0 };
        let y = if k % 2 == 0 { 1.6 } else { -1.6 };
        let color = if k % 2 == 0 { paint::WHITE } else { paint::PLASTER };
        if k == 3 || k == 6 {
            // A hole through it, wide enough to sit in: two posts and what is over
            // them.
            for side in [-1.0, 1.0] {
                sail.block(vec3(x + side * (wide / 2.0 - 5.0), y, z), vec3(10.0, 11.0, high), color);
            }
        } else {
            sail.block(vec3(x, y, z), vec3(wide, 11.0, high), color);
        }
    }
    sail.mark("the tip of the sail", Level::Hard, vec3(-13.0, -1.6, 23.0 + 11.0 * 9.0));

    // Flats: two houses with decks along them, and bridges between over the square.
    for (y, face) in [(150.0, -1.0), (51.0, 1.0)] {
        let long = if face < 0.0 { 250.0 } else { 116.0 };
        let mut flats = b.from(vec3(if face < 0.0 { 34.0 } else { 114.0 }, y, 0.0), 0.0);
        flats.block(Vec3::ZERO, vec3(long, 28.0, 98.0), paint::CONCRETE);
        for level in 1..4 {
            let z = 24.0 * level as f32;
            let out = face * 20.0;
            flats.block(vec3(0.0, out, z - 2.6), vec3(long, 12.0, 2.6), paint::CONCRETE);
            flats.block(vec3(0.0, out + face * 5.0, z), vec3(long, 2.0, 7.0), paint::CONCRETE);
            // Doors, each deck its own color.
            let color = [paint::TEAL, paint::ORANGE, paint::BLUE][level - 1];
            let doors = (long / 28.0) as i32;
            for k in 0..doors {
                let x = (k as f32 + 0.5 - doors as f32 / 2.0) * 28.0;
                flats.seen(vec3(x, face * 14.0, z), vec3(8.0, 0.8, 15.0), color);
                flats.seen(vec3(x + 11.0, face * 14.0, z + 6.0), vec3(8.0, 0.8, 7.0), paint::GLASS);
                // The back has windows alone, and a painted panel under each.
                flats.seen(vec3(x, face * -14.0, z + 6.0), vec3(12.0, 0.8, 8.0), paint::GLASS);
                flats.seen(vec3(x, face * -14.0, z), vec3(12.0, 0.8, 6.0), color);
            }
        }
        flats.rungs(vec3(long * 0.3, face * 14.0, 0.0), face * FRAC_PI_2, 12.0, [88.0], paint::CONCRETE);
    }
    for (x, z) in [(64.0, 48.0), (118.0, 72.0)] {
        b.block(vec3(x, 101.0, z - 2.5), vec3(13.0, 48.0, 2.4), paint::CONCRETE);
    }
    // The stair tower at the end of the long one, back and forth.
    let mut tower = b.from(vec3(-110.0, 128.0, 0.0), 0.0);
    for flight in 0..3 {
        let z = 24.0 * flight as f32;
        let y = if flight % 2 == 0 { 2.0 } else { -8.0 };
        let (from, to) = if flight % 2 == 0 { (-46.0, 0.0) } else { (0.0, -46.0) };
        tower.plank(vec3(from, y, z - if flight == 0 { 1.0 } else { 0.4 }), vec3(to, y, z + 24.0), 9.6, 1.6, paint::CONCRETE);
        if flight == 1 {
            tower.block(vec3(-52.0, -3.0, z + 21.4), vec3(13.0, 20.0, 2.6), paint::CONCRETE);
            tower.block(vec3(-57.0, -3.0, 0.0), vec3(3.0, 20.0, z + 21.4), paint::CONCRETE);
        } else {
            tower.block(vec3(5.0, -3.0, z + 21.4), vec3(12.0, 20.0, 2.6), paint::CONCRETE);
        }
    }
    b.mark("the first deck", Level::Easy, vec3(20.0, 131.0, 24.0));
    b.mark("the roof of the flats", Level::Easy, vec3(40.0, 150.0, 98.0));
    b.mark("the other roof", Level::Hard, vec3(114.0, 51.0, 98.0));

    // Seats round a tree, facing the walls.
    b.ring_of_benches(vec3(-26.0, 92.0, 0.0), 18.0, 8, 2, paint::CONCRETE);
    b.tree(vec3(-26.0, 92.0, 0.0), 0.6, &[(22.0, PI, 0.1)], 0.7);
    // Someone's shopping trolley, on its own post.
    b.block(vec3(150.0, -20.0, 0.0), vec3(10.0, 10.0, 26.0), paint::CONCRETE);
    b.block(vec3(150.0, -20.0, 28.0), vec3(8.0, 5.0, 5.0), paint::SLATE);
    b.seen(vec3(150.0, -20.0, 26.0), vec3(6.0, 4.0, 2.0), paint::ROAD);

    b.trick("the low walls in one run", By::Vault, Level::Easy, vec3(-158.0, -66.0, 12.0), vec3(-96.0, -66.0, 12.0));
    b.trick("down the rails", By::Vault, Level::Easy, vec3(-8.0, -112.0, 24.0), vec3(94.0, -112.0, 0.0));
    b.trick("the leaning wall, low side", By::Up, Level::Easy, vec3(94.0, -50.0, 0.0), vec3(94.0, -92.0, 31.0));
    b.trick("the leaning wall, high side", By::Up, Level::Easy, vec3(126.0, -50.0, 0.0), vec3(126.0, -92.0, 35.0));
    // An undercroft: a slab on two walls, with light at the other end.
    b.gate(vec3(56.0, -20.0, 0.0), vec3(34.0, 34.0, 14.4), paint::CONCRETE, paint::CONCRETE);
    b.seen(vec3(56.0, -20.0, 23.8), vec3(26.0, 26.0, 0.4), paint::ORANGE);
    b.trick("the undercroft", By::Under, Level::Easy, vec3(10.0, -20.0, 0.0), vec3(96.0, -20.0, 0.0));
    // Two blocks under the back wall of the flats.
    for (x, wide) in [(58.0, 36.0), (166.0, 20.0)] {
        b.block(vec3(x, 28.0, 0.0), vec3(wide, 20.0, 10.0), paint::CONCRETE);
    }
    b.trick("the back of the flats", By::Along, Level::Easy, vec3(44.0, 32.0, 10.0), vec3(166.0, 32.0, 10.0));
    b.line("wall to wall", Level::Easy, vec3(-146.0, -60.0, 20.0), vec3(-128.0, -60.0, 20.0));
    b.line("off the sail to the flats", Level::Hard, vec3(-34.0, 2.6, 122.0), vec3(70.0, 53.0, 98.0));
    b.line("roof to roof over the decks", Level::Wild, vec3(90.0, 160.0, 98.0), vec3(90.0, 50.0, 98.0));
    // From roof to roof, off the end of the flats with a roll on to the harbor's boxes, and
    // over the raft to the post past it.
    b.flow("off the flats and out to sea", Level::Wild, vec3(112.0, 161.0, 98.0), &[
        (Go::Leap, vec3(114.0, 52.0, 98.0)),
        (Go::Run, vec3(146.0, 50.0, 98.0)),
        (Go::Roll, vec3(238.0, 67.0, 40.0)),
        (Go::Leap, vec3(280.0, 119.0, 1.0)),
        (Go::Leap, vec3(376.0, 119.0, 1.0)),
    ]);
    // A gangway from the end of a deck to the harbor.
    b.plank(vec3(168.0, 71.0, 48.2), vec3(222.0, 70.0, 40.4), 5.0, 1.6, paint::WOOD);

    // A slot in a wall by itself, and a rail over a low one.
    let mut wall = b.from(vec3(-184.0, -74.0, 0.0), FRAC_PI_2);
    wall.slot(Vec3::ZERO, 17.0, (12.0, 6.5, 16.0), paint::CONCRETE, paint::CONCRETE);
    wall.trick("the slot in the wall", By::Dive, Level::Easy, vec3(-40.0, 0.0, 0.0), vec3(66.0, 0.0, 0.0));
    b.under_bar(vec3(144.0, 0.0, 0.0), 17.0, (8.0, 16.5), [paint::CONCRETE, paint::ORANGE, paint::CONCRETE, paint::CONCRETE]);
    b.trick("the rail over the low wall", By::Bar, Level::Easy, vec3(112.0, 0.0, 0.0), vec3(176.0, 0.0, 0.0));
    // The same over a gap: from block to block, and under the rail on the far one.
    b.block(vec3(66.0, -160.0, 0.0), vec3(52.0, 24.0, 10.0), paint::CONCRETE);
    b.block(vec3(164.0, -160.0, 0.0), vec3(48.0, 24.0, 10.0), paint::CONCRETE);
    b.under_bar(vec3(142.0, -160.0, 10.0), 18.0, (4.0, 15.0), [paint::CONCRETE, paint::ORANGE, paint::CONCRETE, paint::CONCRETE]);
    b.trick("over the gap and under the rail", By::Bar, Level::Hard, vec3(48.0, -160.0, 10.0), vec3(180.0, -160.0, 10.0));
}
