//! A wood of boulders on sand, after Fontainebleau: trails of a color from top to
//! top, played without touching the ground, fallen logs, and one wide old tree with
//! its first limb in reach of a jump, as the figs and oaks people climb have.

use super::*;
use crate::shapes::{BOULDERS, LOG};

/// A boulder: where, which, how big and how turned.
type Stone = (f32, f32, usize, f32, f32);

/// Tops of up to 2 m with gaps of 1 to 2 m, in a ring that ends where it began.
const YELLOW: [Stone; 8] = [
    (120.0, 56.0, 6, 1.05, 0.0),
    (86.0, 86.0, 4, 0.85, 1.0),
    (43.0, 98.0, 1, 0.9, 2.0),
    (0.0, 84.0, 3, 0.85, 0.5),
    (-32.0, 50.0, 0, 0.8, 3.0),
    (-18.0, 4.0, 4, 1.1, 4.0),
    (30.0, -10.0, 1, 0.9, 5.0),
    (76.0, 20.0, 6, 1.25, 2.4),
];
/// Higher, and a run at each.
const BLUE: [Stone; 5] = [
    (-58.0, 110.0, 0, 1.15, 0.7),
    (-120.0, 124.0, 2, 1.0, 1.9),
    (-190.0, 70.0, 5, 1.1, 0.2),
    (-160.0, 18.0, 3, 1.35, 4.4),
    (-102.0, 2.0, 1, 1.4, 2.8),
];
/// Five meters up, with the far edge caught by the hands or not at all.
const RED: [Stone; 4] = [
    (-52.0, -66.0, 2, 1.45, 1.2),
    (-164.3, -62.0, 5, 1.6, 0.4),
    (-112.0, -146.0, 0, 1.75, 2.2),
    (-23.5, -144.0, 3, 1.9, 5.1),
];

pub(super) fn build(b: &mut Build) {
    // Sand, where the ground is worn by landing.
    for (x, y, w, h) in [(20.0, 45.0, 260.0, 170.0), (-120.0, 60.0, 150.0, 200.0), (-85.0, -105.0, 200.0, 140.0)] {
        b.seen(vec3(x, y, -0.4), vec3(w, h, 0.6), paint::SAND);
    }
    for (trail, color) in [(&YELLOW[..], paint::GOLD), (&BLUE[..], paint::BLUE), (&RED[..], paint::ORANGE)] {
        for &(x, y, which, scale, turn) in trail {
            let (name, high) = BOULDERS[which];
            b.solid(name, vec3(x, y, 0.0), turn, scale);
            b.dot(vec3(x, y, high * scale), color);
        }
    }
    let top = |stone: &Stone| vec3(stone.0, stone.1, BOULDERS[stone.2].1 * stone.3);
    // Steps up to the blue and the red trail, and a log up the back of the red.
    b.solid(BOULDERS[6].0, vec3(-32.0, 142.0, 0.0), 1.0, 1.0);
    b.solid(BOULDERS[4].0, vec3(-20.0, -100.0, 0.0), 0.3, 1.0);
    let mut log = |x: f32, y: f32, z: f32, turn: f32, tilt: f32, scale: f32| {
        b.solid("log", vec3(x, y, z), turn, scale).tilt = tilt;
    };
    log(34.0, -158.0, 13.0, 3.3, 0.36, 1.0);
    // A log over from the wood to the yellow ring, and one to sit on.
    log(64.0, -36.0, -1.0, 0.3, 0.0, 1.1);
    // One that came down on the first red boulder: a run up it, and off the far side.
    log(4.0, -65.0, 14.0, 3.13, 0.4, 1.1);
    log(150.0, 120.0, -1.0, 1.9, 0.0, 1.0);
    // The old tree. Its limbs go round it as stairs do.
    let limbs = [(20.5, 2.3, 0.04), (35.0, 1.1, 0.06), (49.0, -0.1, 0.08), (63.0, -1.3, 0.1), (77.0, -2.6, 0.16), (56.0, 3.0, 0.2)];
    let at = vec3(128.0, -92.0, 0.0);
    b.tree(at, 1.35, &limbs, 1.5);
    // Boards laid over two of them, to sit on and see the whole wood from.
    b.block(at + vec3(-15.0, -26.0, 78.0), vec3(26.0, 20.0, 1.6), paint::WOOD);
    b.mark("the boards in the old tree", Level::Easy, at + vec3(-15.0, -26.0, 79.6));
    // Smaller trees round the edge.
    for (k, (x, y)) in [(-180.0, 150.0), (180.0, 150.0), (60.0, 158.0), (-186.0, -160.0), (40.0, -110.0), (178.0, -40.0), (-20.0, 162.0), (-190.0, -30.0)]
        .into_iter()
        .enumerate()
    {
        let turn = k as f32 * 1.7;
        b.tree(vec3(x, y, 0.0), 0.7 + 0.06 * (k % 3) as f32, &[(21.0, turn, 0.1), (33.0, turn + 2.4, 0.2)], 0.8);
    }
    b.chair(top(&RED[2]) - vec3(0.0, 0.0, 1.5), 0.9, paint::BRICK);

    b.mark("the yellow ring", Level::Easy, top(&YELLOW[3]));
    b.mark("the last blue boulder", Level::Hard, top(&BLUE[4]));
    b.mark("the first red boulder", Level::Hard, top(&RED[0]));
    b.mark("the second red boulder", Level::Wild, top(&RED[1]));
    const _: () = assert!(LOG.0 == 90.0);

    // Trunks cut and left on the way in, and a dead branch between two trees.
    for (k, x) in [150.0, 128.0, 106.0].into_iter().enumerate() {
        b.solid("log", vec3(x, 0.0, -0.4), std::f32::consts::FRAC_PI_2 + 0.1 * k as f32, 0.8);
    }
    // One that came down over two stones, and never got to the ground.
    for (y, which) in [(-164.0, 6), (-116.0, 4)] {
        let (name, high) = BOULDERS[which];
        b.solid(name, vec3(96.0, y, 0.0), 0.8 * which as f32, 11.4 / high);
    }
    b.solid("log", vec3(96.0, -140.0, 9.8), std::f32::consts::FRAC_PI_2, 0.75);
    b.trick("under the fallen trunk", By::Under, Level::Easy, vec3(62.0, -140.0, 0.0), vec3(126.0, -140.0, 0.0));
    b.trick("over the cut trunks", By::Vault, Level::Easy, vec3(172.0, 0.0, 0.0), vec3(90.0, 0.0, 0.0));
    let round: Vec<(Go, Vec3)> = (1..=YELLOW.len()).map(|k| (Go::Leap, top(&YELLOW[k % YELLOW.len()]))).collect();
    b.flow("once round the yellow ring", Level::Easy, top(&YELLOW[0]), &round);
    // A race with no ground begins off it. The name is from when it began below, and stays: saves have it.
    // It begins a run-up back from the edge, which is what leaves time for the first leap.
    b.flow("up the trunk and round the red trail", Level::Wild, vec3(-47.0, -61.0, 39.5), &[
        (Go::Leap, vec3(-150.0, -62.0, 37.0)),
        (Go::Leap, vec3(-120.0, -131.0, 35.0)),
        (Go::Leap, vec3(-36.0, -144.0, 35.5)),
    ]);
    b.line("yellow, three to four", Level::Easy, top(&YELLOW[2]), top(&YELLOW[3]));
    b.line("blue, two to three", Level::Hard, top(&BLUE[1]), top(&BLUE[2]));
    b.line("red, one to two", Level::Wild, vec3(-43.0, -65.0, 39.0), vec3(-150.0, -62.0, 36.0));

    // Slabs that lean on one another with a slot between, and a branch over a stone.
    b.slot(vec3(-102.0, 56.0, 0.0), 14.0, (10.0, 8.0, 15.0), paint::GRANITE, paint::GRANITE);
    b.trick("between the slabs", By::Dive, Level::Easy, vec3(-142.0, 56.0, 0.0), vec3(-44.0, 56.0, 0.0));
    b.under_bar(vec3(50.0, 128.0, 0.0), 15.0, (6.5, 15.5), [paint::GRANITE, paint::WOOD, paint::BAMBOO, paint::WOOD]);
    b.trick("the branch over the stone", By::Bar, Level::Easy, vec3(18.0, 128.0, 0.0), vec3(82.0, 128.0, 0.0));
}
