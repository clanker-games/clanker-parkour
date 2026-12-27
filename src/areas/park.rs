//! A park made for it, and a playground beside it: walls and bars set at right
//! angles round a middle, as in Gerlev, boxes a stride apart, soft ground, and what
//! children have, swings, a slide and bars, which is where many people began.

use super::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub(super) fn build(b: &mut Build) {
    // Soft ground, a color for each half.
    b.seen(vec3(-84.0, 0.0, -0.4), vec3(150.0, 170.0, 0.7), paint::TEAL);
    b.seen(vec3(92.0, 0.0, -0.4), vec3(136.0, 170.0, 0.7), paint::ORANGE);
    // The middle: a stand, and walls that go off it, no two of one height.
    let mut gym = b.from(vec3(-88.0, 0.0, 0.0), 0.0);
    gym.block(Vec3::ZERO, vec3(26.0, 26.0, 20.0), paint::STONE);
    for (x, y, long, turn, high) in [
        (30.0, 6.0, 26.0, 0.0, 12.0), (48.0, -8.0, 30.0, 0.0, 20.0), (-32.0, -4.0, 34.0, 0.0, 26.0),
        (-54.0, 8.0, 28.0, 0.0, 34.0), (4.0, 34.0, 34.0, FRAC_PI_2, 16.0), (-10.0, 56.0, 40.0, FRAC_PI_2, 24.0),
        (8.0, -34.0, 30.0, FRAC_PI_2, 24.0), (-20.0, -56.0, 44.0, FRAC_PI_2, 32.0), (40.0, 40.0, 24.0, 0.0, 9.0),
        (30.0, -56.0, 24.0, 0.0, 14.0),
    ] {
        gym.turned(vec3(x, y, 0.0), vec3(3.0, long, high), turn, paint::STONE);
    }
    // Bars from wall to wall, and a pair on posts over the soft ground.
    gym.rail(vec3(-32.0, 30.0, 0.0), vec3(-32.0, 62.0, 0.0), 24.0, paint::GOLD);
    gym.rail(vec3(-54.0, 30.0, 0.0), vec3(-54.0, 62.0, 0.0), 30.0, paint::GOLD);
    gym.rail(vec3(20.0, -76.0, 0.0), vec3(52.0, -76.0, 0.0), 24.0, paint::GOLD);
    gym.plank(vec3(-20.0, -56.0, 32.0), vec3(8.0, -34.0, 24.0), 1.6, 1.6, paint::GOLD);
    gym.plank(vec3(-54.0, -6.0, 34.0), vec3(-32.0, -21.0, 26.0), 1.6, 1.6, paint::GOLD);
    gym.mark("the stand in the middle", Level::Easy, vec3(0.0, 0.0, 20.0));
    gym.mark("the highest wall of the park", Level::Hard, vec3(-54.0, 8.0, 34.0));

    // Boxes of ply, in a line that opens as it goes: a step, a jump, and at the end a
    // sprint along the longest.
    let mut x = 16.0;
    for (k, (gap, long, high)) in [(0.0, 10.0, 7.0), (10.0, 10.0, 7.0), (14.0, 10.0, 10.0), (22.0, 22.0, 13.0), (59.0, 14.0, 13.0)].into_iter().enumerate() {
        x += gap;
        b.block(vec3(x + long / 2.0, -70.0 + (k % 2) as f32 * 3.0, 0.0), vec3(long, 14.0, high), paint::BAMBOO);
        x += long;
    }

    // The playground. A tower with a slide down it and a net of bars up it.
    let mut play = b.from(vec3(118.0, 26.0, 0.0), 0.0);
    play.block(vec3(0.0, 0.0, 22.6), vec3(24.0, 24.0, 1.6), paint::WOOD);
    for (x, y) in [(-11.0, -11.0), (11.0, -11.0), (-11.0, 11.0), (11.0, 11.0)] {
        play.block(vec3(x, y, 0.0), vec3(1.8, 1.8, 48.0), paint::WOOD);
    }
    play.solid("cone", vec3(0.0, 0.0, 48.0), PI / 12.0, 0.86);
    play.plank(vec3(-12.0, 0.0, 24.0), vec3(-54.0, 0.0, -0.8), 9.0, 1.4, paint::GOLD);
    for y in [-11.6, 11.6] {
        play.plank(vec3(-10.0, y, 33.0), vec3(10.0, y, 33.0), 1.4, 1.4, paint::BLUE);
        play.plank(vec3(-10.0, y, 43.0), vec3(10.0, y, 43.0), 1.4, 1.4, paint::BLUE);
    }
    play.block(vec3(18.0, 0.0, 0.0), vec3(8.0, 10.0, 11.0), paint::ORANGE);
    play.mark("the roof over the slide", Level::Hard, vec3(0.0, 0.0, 61.0));
    // Bars in a row overhead, to go along one after another.
    for k in 0..7 {
        let y = 24.0 + 9.0 * k as f32;
        play.plank(vec3(-9.0, y, 24.0), vec3(9.0, y, 24.0), 1.4, 1.4, paint::BLUE);
    }
    for x in [-9.6, 9.6] {
        play.plank(vec3(x, 22.0, 24.0), vec3(x, 80.0, 24.0), 1.4, 1.4, paint::BLUE);
        for y in [24.0, 78.0] {
            play.block(vec3(x, y, 0.0), vec3(1.6, 1.6, 23.0), paint::BLUE);
        }
    }
    // Swings, still, and a log that tips no more.
    play.rail(vec3(-80.0, 40.0, 0.0), vec3(-80.0, 78.0, 0.0), 26.0, paint::ORANGE);
    for y in [52.0, 66.0] {
        play.block(vec3(-80.0, y, 7.0), vec3(3.0, 7.0, 1.2), paint::WOOD);
        for side in [-3.0, 3.0] {
            play.seen(vec3(-80.0, y + side, 8.0), vec3(0.4, 0.4, 17.0), paint::ROAD);
        }
    }
    play.plank(vec3(-62.0, 34.0, -0.6), vec3(-62.0, 72.0, 11.0), 4.0, 1.6, paint::GOLD);
    play.block(vec3(-62.0, 53.0, 0.0), vec3(3.0, 3.0, 3.0), paint::BLUE);

    // Posts to step over, in a ring that climbs.
    let mut ring = b.from(vec3(4.0, 112.0, 0.0), 0.0);
    for k in 0..11 {
        let at = Vec2::from_angle(TAU * k as f32 / 12.0) * 33.0;
        let high = 6.0 + 2.2 * k as f32;
        ring.turned(at.at_height(0.0), vec3(6.0, 6.0, high), k as f32 * 0.5, [paint::WOOD, paint::BAMBOO][k % 2]);
    }
    ring.mark("the last post of the ring", Level::Easy, (Vec2::from_angle(TAU * 10.0 / 12.0) * 33.0).at_height(28.0));
    horse(&mut ring, Vec3::ZERO);

    // Trees with benches round them, by the walls and by the sea.
    for (x, y, open) in [(-10.0, -96.0, 1), (-140.0, 128.0, 2), (128.0, 142.0, 3)] {
        b.ring_of_benches(vec3(x, y, 0.0), 17.0, 7, open, paint::WOOD);
        b.tree(vec3(x, y, 0.0), 0.62, &[(21.5, x, 0.12), (31.0, x + 2.6, 0.2)], 0.75);
    }
    // A low wall all along the sea, broken twice.
    for (from, to) in [(-196.0, -110.0), (-84.0, 40.0), (74.0, 200.0)] {
        b.block(vec3((from + to) / 2.0, 178.0, 0.0), vec3(to - from, 3.0, 7.0), paint::GRANITE);
    }

    // The long one, at the height of a table: how far is on the ground between.
    for (x, wide) in [(-135.0, 42.0), (-33.0, 20.0)] {
        b.block(vec3(x, 156.0, 0.0), vec3(wide, 14.0, 20.0), paint::BAMBOO);
    }
    for k in 0..8 {
        b.seen(vec3(-108.0 + 8.0 * k as f32, 156.0, -0.2), vec3(1.4, 14.0, 0.5), paint::WHITE);
    }
    // Low walls in a row, to go over in one run.
    for (k, high) in [6.0, 8.0, 9.0, 7.0].into_iter().enumerate() {
        b.block(vec3(-148.0 + 25.0 * k as f32, -116.0, 0.0), vec3([2.4, 2.4, 1.6, 6.0][k], 24.0, high), paint::STONE);
    }
    b.trick("the row of low walls", By::Vault, Level::Easy, vec3(-168.0, -116.0, 0.0), vec3(-50.0, -116.0, 0.0));
    // Gates in a row with a gap under each, a slide apart.
    for (k, color) in [paint::GOLD, paint::TEAL, paint::ORANGE].into_iter().enumerate() {
        b.gate(vec3(-58.0 - 36.0 * k as f32, -152.0, 0.0), vec3([3.0, 3.0, 9.0][k], 30.0, 16.0), color, paint::STONE);
    }
    b.trick("the three gates", By::Under, Level::Easy, vec3(-24.0, -152.0, 0.0), vec3(-150.0, -152.0, 0.0));
    // Two walls with a slot in each, too low for a jump and too high for a slide: head first,
    // and a roll between them.
    for (x, sill, gap, color) in [(62.0, 10.0, 8.0, paint::GOLD), (160.0, 11.0, 7.0, paint::TEAL)] {
        b.slot(vec3(x, -152.0, 0.0), 32.0, (sill, gap, 14.0), color, paint::STONE);
    }
    b.trick("the two letter boxes", By::Dive, Level::Easy, vec3(24.0, -152.0, 0.0), vec3(194.0, -152.0, 0.0));
    // Frames with a bar over a low wall, to go under it feet first: a board over the bar
    // leaves no way over.
    for (k, (x, sill, color)) in [(62.0, 6.0, paint::ORANGE), (112.0, 7.0, paint::TEAL), (162.0, 8.0, paint::GOLD)].into_iter().enumerate() {
        b.under_bar(vec3(x, -91.0, 0.0), 20.0, (sill, 15.6 + k as f32), [paint::STONE, paint::BLUE, color, paint::WOOD]);
    }
    b.trick("the three frames", By::Bar, Level::Easy, vec3(30.0, -91.0, 0.0), vec3(196.0, -91.0, 0.0));
    // Three bars from box to box.
    for y in [-66.0, 66.0] {
        b.block(vec3(8.0, y, 0.0), vec3(16.0, 24.0, 12.0), paint::BAMBOO);
    }
    for y in [-32.0, 0.0, 32.0] {
        b.rail(vec3(-4.0, y, 0.0), vec3(20.0, y, 0.0), 33.0, paint::GOLD);
    }
    b.trick("the three bars", By::Swing, Level::Easy, vec3(8.0, -70.0, 12.0), vec3(8.0, 62.0, 12.0));
    // A painted wall between two stands.
    b.block(vec3(98.0, -124.0, 0.0), vec3(150.0, 4.0, 44.0), paint::TEAL);
    for x in [25.0, 167.0] {
        b.block(vec3(x, -113.0, 0.0), vec3(30.0, 18.0, 10.0), paint::STONE);
    }
    b.seen(vec3(98.0, -121.9, 14.0), vec3(90.0, 0.4, 2.0), paint::GOLD);
    b.trick("the painted wall", By::Along, Level::Hard, vec3(18.0, -115.0, 10.0), vec3(162.0, -115.0, 10.0));
    b.line("the third box", Level::Easy, vec3(40.0, -67.0, 7.0), vec3(65.0, -70.0, 10.0));
    b.line("the fifth box", Level::Hard, vec3(94.0, -67.0, 13.0), vec3(184.0, -70.0, 13.0));
    b.line("the long one", Level::Wild, vec3(-148.0, 156.0, 20.0), vec3(-32.0, 156.0, 20.0));
    // A race with no ground begins off it. The name is from when it began below, and stays: saves have it.
    b.flow("over the low walls and out along the boxes", Level::Hard, vec3(8.0, 70.0, 12.0), &[
        (Go::Swing, vec3(8.0, -66.0, 12.0)),
        (Go::Leap, vec3(41.0, -70.0, 7.0)),
        (Go::Leap, vec3(65.0, -69.0, 10.0)),
        (Go::Leap, vec3(103.0, -68.0, 13.0)),
        (Go::Leap, vec3(182.0, -69.0, 13.0)),
    ]);
}

/// A horse on a spring, in the middle of the ring, to balance on.
fn horse(b: &mut Build, at: Vec3) {
    b.seen(at, vec3(3.0, 3.0, 5.0), paint::ROAD);
    b.block(at + vec3(0.0, 0.0, 5.0), vec3(13.0, 4.0, 5.0), paint::BRICK);
    b.block(at + vec3(6.0, 0.0, 9.0), vec3(3.4, 3.0, 6.0), paint::BRICK);
}
