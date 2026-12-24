//! A harbor: boxes stacked in rows with lanes between, posts out in the water one
//! jump further each, a boat at its ropes, and a crane that stands over all of it.
//! After the container yards of Istanbul and the dock posts of Hamburg.

use super::*;
use crate::shapes::{HULL, TOWER};
use std::f32::consts::FRAC_PI_2;

/// The water of the dock, in from the sea.
pub const BASIN: [Rect; 1] = [Rect::new(460.0, 420.0, 360.0, 160.0)];

/// A box of the yard: 6 by 2.5 m.
const BOX: Vec3 = vec3(48.0, 20.0, 20.0);

pub(super) fn build(b: &mut Build) {
    let paints = [paint::ORANGE, paint::BLUE, paint::TEAL, paint::BRICK, paint::GOLD, paint::WHITE];
    // The yard: rows of stacks, how many high from the west to the east.
    let rows: [(f32, [u32; 6]); 4] = [
        (-164.0, [1, 2, 3, 4, 2, 1]),
        (-128.0, [2, 1, 3, 2, 3, 2]),
        (-94.0, [1, 2, 1, 4, 2, 3]),
        (-58.0, [1, 1, 2, 3, 1, 2]),
    ];
    for (row, (y, stacks)) in rows.into_iter().enumerate() {
        for (k, high) in stacks.into_iter().enumerate() {
            let x = -156.0 + 62.0 * k as f32 + 9.0 * (row % 2) as f32;
            for level in 0..high {
                // Set down by hand, none is quite over the one below.
                let off = ((k * 7 + row * 5 + level as usize * 3) % 5) as f32 - 2.0;
                let color = paints[(k * 2 + row * 3 + level as usize) % paints.len()];
                b.block(vec3(x + off, y, BOX.z * level as f32), BOX, color);
            }
        }
    }
    // Two laid over the lanes, as bridges, and one with its doors open.
    b.turned(vec3(-60.0, -111.0, 40.0), vec3(46.0, 14.0, 14.0), FRAC_PI_2, paint::GOLD);
    b.block(vec3(-136.0, -28.0, 0.0), vec3(48.0, 1.6, 20.0), paint::BRICK);
    b.block(vec3(-136.0, -10.0, 0.0), vec3(48.0, 1.6, 20.0), paint::BRICK);
    b.block(vec3(-136.0, -19.0, 18.4), vec3(48.0, 16.4, 1.6), paint::BRICK);
    b.mark("the first boxes", Level::Easy, vec3(-85.0, -128.0, 20.0));
    b.mark("the top of the stacks", Level::Hard, vec3(41.0, -94.0, 80.0));

    // The crane over the yard and out over the water, on four legs.
    let mut crane = b.from(vec3(66.0, 0.0, 0.0), 0.0);
    let top = 118.0;
    for x in [-34.0, 34.0] {
        for y in [-36.0, 22.0] {
            crane.block(vec3(x, y, 0.0), vec3(8.0, 8.0, top), paint::ORANGE);
        }
        crane.block(vec3(x, -7.0, top - 38.0), vec3(6.0, 50.0, 6.0), paint::ORANGE);
        crane.block(vec3(x, -7.0, top), vec3(8.0, 70.0, 6.0), paint::ORANGE);
    }
    // One leg has rungs, from as low as a jump reaches.
    crane.rungs(vec3(-34.0, 26.0, 0.0), FRAC_PI_2, 7.0, (0..9).map(|k| 23.5 + 10.8 * k as f32), paint::WHITE);
    crane.block(vec3(0.0, 40.0, top + 6.0), vec3(14.0, 250.0, 6.0), paint::ORANGE);
    crane.block(vec3(0.0, -4.0, top + 6.0), vec3(76.0, 8.0, 6.0), paint::ORANGE);
    crane.block(vec3(0.0, 128.0, top - 8.0), vec3(12.0, 14.0, 14.0), paint::WHITE);
    for x in [-3.0, 3.0] {
        crane.seen(vec3(x, 128.0, 40.0), vec3(0.6, 0.6, top - 48.0), paint::ROAD);
    }
    // A box on its ropes, over the water.
    crane.block(vec3(0.0, 128.0, 20.0), BOX, paint::GOLD);
    bath(&mut crane, vec3(0.0, 154.0, top + 12.0));
    crane.mark("the end of the harbor crane", Level::Hard, vec3(0.0, 140.0, top + 12.0));

    // The boat at the quay, a jump from it, with a house and a mast.
    let mut boat = b.from(vec3(-46.0, 68.0, WATER - 3.0), 0.06);
    boat.solid("hull", Vec3::ZERO, 0.0, 1.0);
    boat.block(vec3(-24.0, 0.0, HULL.2), vec3(26.0, 18.0, 17.0), paint::WHITE);
    boat.block(vec3(-26.0, 0.0, HULL.2 + 17.0), vec3(16.0, 12.0, 11.0), paint::BLUE);
    boat.block(vec3(12.0, 0.0, HULL.2), vec3(2.6, 2.6, 58.0), paint::WOOD);
    boat.plank(vec3(12.0, -13.0, HULL.2 + 49.0), vec3(12.0, 13.0, HULL.2 + 49.0), 2.0, 2.0, paint::WOOD);
    boat.block(vec3(28.0, 0.0, HULL.2), vec3(12.0, 12.0, 7.0), paint::WOOD);
    // A float at its bow, for whoever comes off the yard.
    b.block(vec3(18.0, 57.0, -3.0), vec3(30.0, 24.0, 4.0), paint::WOOD);
    let mut boat = b.from(vec3(-46.0, 68.0, WATER - 3.0), 0.06);
    boat.mark("the boat's wheelhouse", Level::Easy, vec3(-26.0, 0.0, HULL.2 + 28.0));

    // Posts out from the quay to two rafts, each long enough to run on, and off the end of
    // each one post more: the first wants a sprint and the last all of it.
    const POST: f32 = 9.0;
    let post = |b: &mut Build, x: f32, y: f32, color: Color| {
        b.block(vec3(x, y, BED), vec3(POST, POST, 17.0), paint::WOOD);
        b.seen(vec3(x, y, 0.9), vec3(POST + 0.6, POST + 0.6, 0.3), color);
    };
    post(b, -116.0, 49.5, paint::WHITE);
    post(b, -114.0, 79.5, paint::WHITE);
    for (y, color) in [(114.0, paint::BLUE), (154.0, paint::ORANGE)] {
        b.block(vec3(-118.0, y, -3.0), vec3(42.0, 10.0, 4.0), paint::WOOD);
        for x in [-132.0, -104.0] {
            b.block(vec3(x, y, BED), vec3(4.0, 4.0, 13.0), paint::WOOD);
        }
        b.seen(vec3(-99.0, y, 0.9), vec3(2.0, 10.0, 0.3), color);
    }
    post(b, -30.5, 114.0, paint::BLUE);
    post(b, -21.5, 154.0, paint::ORANGE);
    b.mark("the fourth post", Level::Hard, vec3(-30.5, 114.0, 1.0));
    // A raft past them, to lie on, and the way back up.
    b.block(vec3(-80.0, 186.0, WATER - 1.0), vec3(40.0, 22.0, 3.0), paint::WOOD);
    for x in [-128.0, 0.0, 120.0] {
        b.block(vec3(x, 36.0, BED), vec3(12.0, 13.0, 8.0), paint::STONE);
    }

    // The sheds, with roofs like a saw, and what stands on the quay.
    let mut shed = b.from(vec3(166.0, -40.0, 0.0), 0.0);
    shed.block(vec3(0.0, 60.0, 0.0), vec3(60.0, 34.0, 21.0), paint::BRICK);
    shed.plank(vec3(0.0, 76.0, 20.0), vec3(0.0, 44.0, 36.0), 60.0, 2.0, paint::SLATE);
    shed.block(vec3(0.0, 44.0, 20.0), vec3(60.0, 2.4, 15.2), paint::BRICK);
    for (x, y) in [(-180.0, 14.0), (-150.0, 14.0), (-88.0, 20.0), (20.0, 20.0), (110.0, 20.0)] {
        b.block(vec3(x, y, 0.0), vec3(5.0, 5.0, 6.6), paint::ROAD);
    }

    // The mole and its light.
    b.block(vec3(150.0, 150.0, BED), vec3(130.0, 16.0, 22.0), paint::GRANITE);
    b.block(vec3(206.0, 86.0, BED), vec3(16.0, 116.0, 22.0), paint::GRANITE);
    let mut light = b.from(vec3(104.0, 150.0, 6.0), 0.0);
    let scale = 0.62;
    light.block(Vec3::ZERO, vec3(36.0, 36.0, 8.0), paint::GRANITE);
    light.solid("tower", vec3(0.0, 0.0, 6.0), 0.0, scale);
    for k in 0..6 {
        light.solid("ring", vec3(0.0, 0.0, 31.0 + 10.6 * k as f32), 0.0, scale);
    }
    let high = 6.0 + TOWER.2 * scale;
    light.block(vec3(0.0, 0.0, high), vec3(13.0, 13.0, 14.0), paint::GOLD);
    light.solid("cone", vec3(0.0, 0.0, high + 14.0), 0.0, 0.5);
    light.mark("under the light", Level::Hard, vec3(10.4, 0.0, high));

    // A boom over the water, and what it is swung to.
    b.rail(vec3(114.0, 73.0, BED), vec3(136.0, 73.0, BED), 21.0 - BED, paint::ORANGE);
    b.block(vec3(125.0, 124.0, BED), vec3(22.0, 16.0, 17.0), paint::WOOD);
    b.trick("the boom over the dock", By::Swing, Level::Hard, vec3(125.0, -4.0, 0.0), vec3(125.0, 124.0, 1.0));
    // A low wall on the edge of the quay, and a pontoon off it.
    b.block(vec3(66.0, 28.4, 0.0), vec3(44.0, 2.4, 8.0), paint::GRANITE);
    b.block(vec3(66.0, 112.0, WATER - 3.0), vec3(34.0, 20.0, 12.0), paint::WOOD);
    b.trick("off the quay wall", By::Off, Level::Wild, vec3(66.0, -10.0, 0.0), vec3(66.0, 112.0, 0.0));
    // A box up on blocks, its bottom to be painted.
    let mut dry = b.from(vec3(-24.0, 0.0, 0.0), 0.0);
    dry.block(vec3(0.0, 0.0, UNDER), vec3(40.0, 20.0, 20.0), paint::ORANGE);
    for (x, y) in [(-17.0, -8.0), (-17.0, 8.0), (17.0, -8.0), (17.0, 8.0)] {
        dry.block(vec3(x, y, 0.0), vec3(5.0, 4.0, UNDER), paint::WOOD);
    }
    b.trick("under the box on blocks", By::Under, Level::Easy, vec3(-72.0, 0.0, 0.0), vec3(24.0, 0.0, 0.0));
    b.flow("down the boxes and over the boat", Level::Hard, vec3(40.0, -94.0, 80.0), &[
        (Go::Leap, vec3(30.0, -58.0, 60.0)),
        (Go::Leap, vec3(-24.0, -2.0, 29.6)),
        (Go::Leap, vec3(-72.0, 65.0, 31.0)),
        (Go::Swing, vec3(12.0, 58.0, 1.0)),
        (Go::Leap, vec3(40.0, 16.0, 0.0)),
    ]);
    b.line("the second post", Level::Easy, vec3(-116.0, 49.5, 1.0), vec3(-114.0, 79.5, 1.0));
    b.line("the fourth post", Level::Hard, vec3(-134.0, 114.0, 1.0), vec3(-28.0, 114.0, 1.0));
    b.line("the last post", Level::Wild, vec3(-134.0, 154.0, 1.0), vec3(-19.0, 154.0, 1.0));
    // Two boxes on the quay, where the gangway from the flats comes down.
    b.block(vec3(-172.0, 62.0, 0.0), BOX, paint::TEAL);
    b.block(vec3(-161.0, 62.0, 20.0), BOX, paint::WHITE);
    b.mark("the boxes by the quay", Level::Easy, vec3(-164.0, 62.0, 40.0));

    // A box with a slot cut through it, and a pole over a stack of planks on the quay.
    b.slot(vec3(-60.0, -33.0, 0.0), 16.0, (10.0, 7.0, 16.0), paint::TEAL, paint::BLUE);
    b.trick("the slot on the quay", By::Dive, Level::Easy, vec3(-100.0, -33.0, 0.0), vec3(6.0, -33.0, 0.0));
    b.under_bar(vec3(104.0, -8.0, 0.0), 17.0, (7.0, 16.0), [paint::WOOD, paint::ORANGE, paint::WHITE, paint::ROAD]);
    b.trick("the pole on the quay", By::Bar, Level::Easy, vec3(72.0, -8.0, 0.0), vec3(136.0, -8.0, 0.0));
}

/// A bath with a view.
fn bath(b: &mut Build, at: Vec3) {
    b.block(at, vec3(10.0, 18.0, 6.0), paint::WHITE);
    b.seen(at + vec3(0.0, 0.0, 5.6), vec3(8.0, 16.0, 0.6), paint::WATER);
}
