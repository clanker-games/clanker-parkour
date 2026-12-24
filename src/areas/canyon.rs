//! A river with stones over it, a gorge between beds of red rock, and ruins on top:
//! after the stepping stones people play on, the slot canyons and arches of Utah and
//! Wadi Rum, a boulder wedged over a drop in Norway, and empty stone villages.

use super::*;
use crate::shapes::{BED as THICK, BEDS, BOULDERS};

/// The river, from its pool to the sea in the west.
pub const RIVER: [Rect; 4] = [
    Rect::new(-820.0, -306.0, 250.0, 58.0),
    Rect::new(-570.0, -316.0, 90.0, 52.0),
    Rect::new(-480.0, -350.0, 66.0, 86.0),
    // Where it is widest, by the fin and the trunks.
    Rect::new(-726.0, -316.0, 112.0, 80.0),
];

/// Beds of rock on one another, each a size and a step in from the last. Gives how
/// high the top is.
fn mesa(b: &mut Build, x: f32, y: f32, first: usize, sizes: &[f32], lift: f32) -> f32 {
    let mut z = lift - 2.0;
    for (k, &size) in sizes.iter().enumerate() {
        b.solid(BEDS[(first + k) % 4], vec3(x, y, z), (first * 3 + k * 2) as f32, size);
        z += THICK * size;
    }
    z
}

pub(super) fn build(b: &mut Build) {
    // Two rows of mesas with the gorge between them, some two meters wide.
    let west = mesa(b, -130.0, -60.0, 0, &[1.65, 1.5, 1.25], 0.0);
    mesa(b, -130.0, -140.0, 1, &[1.62, 1.45, 1.2], 0.4);
    let east = mesa(b, 22.0, -52.0, 2, &[1.6, 1.5, 1.25], 0.2);
    let ruin = mesa(b, 30.0, -138.0, 3, &[1.7, 1.55, 1.42], 0.0);
    // Sand blown up against the west one: the easy way up.
    b.solid("heap", vec3(-176.0, 0.0, -1.0), 0.0, 1.5);
    b.solid("heap", vec3(-150.0, 12.0, -1.0), 0.4, 1.0);
    // The boulder that fell in and stuck, and one that fell through.
    b.solid(BOULDERS[4].0, vec3(-50.0, -62.0, 44.0), 0.5, 1.1);
    b.solid(BOULDERS[6].0, vec3(-48.0, -120.0, 0.0), 0.5, 1.0);
    // The arch over the river: two legs and the bed that is left.
    let leg = mesa(b, -160.0, 62.0, 1, &[0.62, 0.55, 0.5, 0.5], 0.0);
    mesa(b, -150.0, 154.0, 2, &[0.62, 0.55, 0.5, 0.5], 0.0);
    for (x, y) in [(-160.0, 62.0), (-150.0, 154.0)] {
        b.solid(BEDS[1], vec3(x, y, -12.0), 0.7, 0.75);
    }
    b.plank(vec3(-161.0, 56.0, leg + 6.0), vec3(-149.0, 162.0, leg + 6.0), 24.0, 10.0, paint::RED_ROCK);
    b.solid(BEDS[3], vec3(-155.0, 108.0, leg - 4.0), 1.0, 0.72);
    b.mark("the top of the arch", Level::Hard, vec3(-160.0, 66.0, leg + 6.0));

    // Stones over the river. The near row is a stroll, and the far one is not.
    for (k, x) in [-60.0, -58.0, -63.0, -59.0, -61.0].into_iter().enumerate() {
        let y = 65.0 + 14.0 * k as f32;
        b.turned(vec3(x, y, BED), vec3(9.0, 8.0, 13.0 + (k % 2) as f32), 0.3 * k as f32, paint::GRANITE);
    }
    b.block(vec3(-9.0, 78.0, BED), vec3(32.0, 10.0, 15.0), paint::GRANITE);
    b.solid("column", vec3(75.0, 78.0, BED - 60.0 + 15.0), 0.2, 1.0);
    b.solid("log", vec3(104.0, 80.0, 0.0), 1.25, 1.2);
    // The pool, the fall into it, and what is behind the fall.
    let brim = mesa(b, 152.0, -46.0, 1, &[1.45, 1.35, 1.2], 0.0);
    b.seen(vec3(150.0, 15.0, WATER), vec3(26.0, 1.6, brim - WATER - 0.6), paint::WATER);
    b.seen(vec3(150.0, -14.0, brim - 0.8), vec3(26.0, 58.0, 1.2), paint::WATER);
    for (x, z) in [(131.0, 0.0), (169.0, 0.0)] {
        b.block(vec3(x, 8.0, z), vec3(10.0, 12.0, brim - 10.0), paint::RED_ROCK);
    }
    duck(b, vec3(176.0, 40.0, 0.0));
    b.mark("over the waterfall", Level::Easy, vec3(152.0, -50.0, brim));
    b.mark("the far mesa", Level::Easy, vec3(-134.0, -56.0, west));

    // The ruins: rooms with no roofs, walls broken off as steps, and a gate.
    let mut r = b.from(vec3(30.0, -138.0, ruin), 0.15);
    for (a, c, high) in [
        (vec2(-36.0, -30.0), vec2(4.0, -30.0), 22.0),
        (vec2(4.0, -30.0), vec2(36.0, -30.0), 11.0),
        (vec2(-36.0, -28.0), vec2(-36.0, 4.0), 15.0),
        (vec2(0.0, -28.0), vec2(0.0, -2.0), 9.0),
        (vec2(36.0, -28.0), vec2(36.0, 8.0), 17.0),
        (vec2(12.0, 14.0), vec2(34.0, 14.0), 8.0),
    ] {
        r.wall(a.at_height(-1.0), c.at_height(-1.0), 4.0, high + 1.0, paint::PLASTER);
    }
    for x in [-26.0, -8.0] {
        r.block(vec3(x, 20.0, -1.0), vec3(6.0, 6.0, 25.0), paint::PLASTER);
    }
    r.block(vec3(-17.0, 20.0, 24.0), vec3(28.0, 7.0, 5.0), paint::PLASTER);
    r.mark("the gate in the ruins", Level::Hard, vec3(-17.0, 20.0, 29.0));
    b.mark("the ruins", Level::Easy, vec3(20.0, -120.0, ruin));
    b.mark("the east mesa", Level::Easy, vec3(24.0, -52.0, east));
    b.mark("the wedged boulder", Level::Hard, vec3(-50.0, -62.0, 44.0 + 16.0 * 1.1));

    // Stones to sit on by the water, and an old channel on arches to the hill town.
    for (x, y, which) in [(0.0, 150.0, 6), (120.0, 140.0, 4), (-60.0, 160.0, 6), (60.0, 30.0, 1)] {
        b.solid(BOULDERS[which].0, vec3(x, y, 0.0), x, 0.9);
    }
    for x in [196.0, 226.0] {
        b.block(vec3(x, -60.0, 0.0), vec3(8.0, 8.0, 41.0), paint::PLASTER);
    }
    b.block(vec3(218.0, -60.0, 41.0), vec3(66.0, 9.0, 4.0), paint::PLASTER);

    // A fin of rock over the river, and dead trunks wedged between four more.
    b.block(vec3(-35.0, 94.0, BED), vec3(6.0, 96.0, 56.0), paint::RED_ROCK);
    b.trick("the red fin", By::Along, Level::Easy, vec3(-27.0, 158.0, 0.0), vec3(-27.0, 42.0, 0.0));
    for y in [80.0, 108.0] {
        for x in [-112.0, -86.0] {
            b.block(vec3(x, y, BED), vec3(6.0, 9.0, 42.0), paint::RED_ROCK);
        }
        b.plank(vec3(-112.0, y, 21.0), vec3(-86.0, y, 21.0), 2.0, 2.0, paint::WOOD);
    }
    b.trick("the wedged trunks", By::Swing, Level::Easy, vec3(-99.0, 158.0, 0.0), vec3(-99.0, 42.0, 0.0));
    b.flow("from the ruins to the wood", Level::Hard, vec3(56.0, -112.0, ruin), &[
        (Go::Run, vec3(22.0, -48.0, east)),
        (Go::Leap, vec3(-100.0, -32.0, west)),
        (Go::Roll, vec3(-100.0, 16.0, 0.0)),
        (Go::Swing, vec3(-99.0, 148.0, 0.0)),
        (Go::Run, vec3(-99.0, 188.0, 0.0)),
    ]);
    b.line("the stones", Level::Easy, vec3(-58.0, 79.0, -2.0), vec3(-63.0, 93.0, -3.0));
    b.line("the flat stone to the column", Level::Hard, vec3(-20.0, 78.0, -1.0), vec3(77.0, 78.0, -1.0));
    b.line("over the gorge", Level::Hard, vec3(-126.0, -36.0, west), vec3(-8.0, -35.0, east));
    b.line("over its wide end", Level::Wild, vec3(-126.0, -140.0, 58.2), vec3(-8.0, -138.0, ruin));

    // A slot worn through a red wall, and an old gate over a sill.
    b.slot(vec3(-62.0, 24.0, 0.0), 16.0, (10.0, 7.5, 18.0), paint::RED_ROCK, paint::RED_ROCK);
    b.trick("the slot in the red wall", By::Dive, Level::Easy, vec3(-102.0, 24.0, 0.0), vec3(4.0, 24.0, 0.0));
    b.under_bar(vec3(152.0, -114.0, 0.0), 16.0, (7.0, 16.0), [paint::PLASTER, paint::WOOD, paint::WOOD, paint::PLASTER]);
    b.trick("the old gate", By::Bar, Level::Easy, vec3(120.0, -114.0, 0.0), vec3(184.0, -114.0, 0.0));
}

/// A duck of gold, for whoever looks behind the water.
fn duck(b: &mut Build, at: Vec3) {
    b.block(at, vec3(9.0, 6.0, 6.0), paint::GOLD);
    b.block(at + vec3(3.4, 0.0, 6.0), vec3(4.4, 4.4, 4.4), paint::GOLD);
    b.block(at + vec3(6.4, 0.0, 7.2), vec3(2.4, 2.6, 1.2), paint::ORANGE);
}
