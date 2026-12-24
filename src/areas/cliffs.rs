//! Sea cliffs: a causeway of six-sided columns down into the water, stacks to leap
//! to with the sea under them, a flat rock to lie on, and ledges to jump in from at
//! several heights with a way out beside them.

use super::*;
use crate::shapes::{BED as THICK, BOULDERS, COLUMN, PALE};

/// Where the sea comes in.
pub const COAST: [Rect; 2] = [Rect::new(-820.0, 440.0, 330.0, 140.0), Rect::new(-490.0, 480.0, 80.0, 100.0)];

/// A stack out of the sea, by how big its beds are.
fn stack(b: &mut Build, x: f32, y: f32, first: usize, sizes: &[f32]) -> Vec3 {
    let mut z = BED - 1.0;
    for (k, &size) in sizes.iter().enumerate() {
        b.solid(PALE[(first + k) % 4], vec3(x, y, z), (first + k * 2) as f32, size);
        z += THICK * size;
    }
    vec3(x, y, z)
}

pub(super) fn build(b: &mut Build) {
    // The headland, up from the grass in steps and straight down to the sea.
    let mut z = -2.0;
    b.solid(PALE[3], vec3(-120.0, 10.0, -26.0), 0.5, 1.8);
    for (k, (x, y, size)) in [(-120.0, 10.0, 1.8), (-124.0, 14.0, 1.55), (-128.0, 18.0, 1.3)].into_iter().enumerate() {
        b.solid(PALE[k], vec3(x, y, z), k as f32 * 1.9, size);
        z += THICK * size;
    }
    let head = vec3(-128.0, 18.0, z);
    b.solid(BOULDERS[6].0, vec3(-42.0, -20.0, 0.0), 0.0, 1.0);
    b.solid(BOULDERS[4].0, vec3(-60.0, -52.0, 0.0), 1.0, 0.9);
    b.mark("the headland", Level::Easy, head);

    // The stacks: a leap, a longer one, and one that is caught by the hands.
    let near = stack(b, -112.0, 122.0, 1, &[0.95, 0.85, 0.75, 0.66, 0.54]);
    let next = stack(b, -2.0, 134.0, 2, &[0.8, 0.72, 0.66, 0.6]);
    let far = stack(b, -223.5, 165.0, 0, &[0.7, 0.66, 0.6, 0.55, 0.48, 0.42]);
    b.mark("the near stack", Level::Hard, near);
    b.mark("the low stack", Level::Hard, next);
    b.mark("the far stack", Level::Wild, far);
    b.chair(far + vec3(-4.0, 0.0, 0.0), 1.2, paint::TEAL);

    // The causeway: columns packed as they cool, high by the land and down under
    // the sea. A row steps by less than a foot is lifted, so one runs down it.
    let (wide, deep) = (COLUMN.0 * 1.732 + 0.06, COLUMN.0 * 1.5 + 0.05);
    let mut rng = Rng::new(41);
    for row in 0..13 {
        for k in 0..9 {
            let x = 16.0 + wide * (k as f32 + 0.5 * (row % 2) as f32);
            let y = 24.0 + deep * row as f32;
            // Steps of 2.8, and in the middle a crest that is climbed in jumps.
            let crest = (4 - (k - 4_i32).abs()) * if row < 5 { 3 } else { 2 };
            let steps = 5 + crest - row + rng.range_i32(0, 1);
            let top = (steps as f32 * 2.8).max(BED + 5.6);
            b.solid("column", vec3(x, y, top - COLUMN.1), std::f32::consts::FRAC_PI_6, 1.0);
        }
    }
    b.mark("the crest of the causeway", Level::Easy, vec3(16.0 + wide * 4.0, 24.0, 47.6));

    // A flat rock to lie on, with towels, and three heights to jump in from.
    b.solid(PALE[2], vec3(156.0, 60.0, -8.0), 0.6, 0.95);
    for (k, color) in [paint::ORANGE, paint::BLUE, paint::WHITE].into_iter().enumerate() {
        b.seen(vec3(140.0 + 13.0 * k as f32, 44.0, -8.0 + THICK * 0.95), vec3(6.0, 15.0, 0.4), color);
    }
    b.block(vec3(176.0, 82.4, BED), vec3(18.0, 16.0, 40.0), paint::SLATE);
    b.block(vec3(180.0, 68.0, BED), vec3(18.0, 16.0, 58.0), paint::SLATE);
    b.block(vec3(184.0, 54.0, BED), vec3(18.0, 16.0, 76.0), paint::SLATE);
    b.mark("the high dive", Level::Hard, vec3(184.0, 54.0, 60.0));

    // Bushes and rocks on the way down from the wood.
    for (k, (x, y)) in [(150.0, -130.0), (-20.0, -150.0), (-170.0, -130.0), (110.0, -60.0)].into_iter().enumerate() {
        b.leaves(vec3(x, y, 5.0), k as f32, 0.8, k);
        b.solid(BOULDERS[k + 3].0, vec3(x + 24.0, y + 10.0, 0.0), k as f32, 0.8);
    }

    // A fin of rock from the low stack to one more.
    b.block(vec3(84.0, 146.0, BED), vec3(130.0, 6.0, 78.0), paint::SLATE);
    let last = stack(b, 153.0, 136.0, 3, &[0.8, 0.72, 0.66, 0.6]);
    b.trick("the fin", By::Along, Level::Hard, next + vec3(-12.0, 0.0, 0.0), last);
    b.line("off the headland", Level::Easy, head + vec3(4.0, 20.0, 0.0), near);
    b.line("to the low stack", Level::Hard, near, next);
    b.line("to the far stack", Level::Wild, near, far);
    b.flow("along the sea", Level::Hard, head + vec3(6.0, -40.0, 0.0), &[
        (Go::Leap, near + vec3(-8.0, -6.0, 0.0)),
        (Go::Leap, next),
        (Go::Along, last),
        (Go::Leap, vec3(176.0, 82.0, 24.0)),
    ]);

    // A slab with an eye in it, and driftwood over a stone.
    b.slot(vec3(-54.0, -80.0, 0.0), 16.0, (10.0, 8.0, 18.0), paint::GRANITE, paint::GRANITE);
    b.trick("the eye in the slab", By::Dive, Level::Easy, vec3(-94.0, -80.0, 0.0), vec3(12.0, -80.0, 0.0));
    b.under_bar(vec3(36.0, -114.0, 0.0), 16.0, (6.0, 16.0), [paint::GRANITE, paint::WOOD, paint::WOOD, paint::WOOD]);
    b.trick("the driftwood", By::Bar, Level::Easy, vec3(4.0, -114.0, 0.0), vec3(68.0, -114.0, 0.0));
    // Two flat rocks with a slab on the edge of the far one: over the gap and through it.
    b.block(vec3(-85.0, -156.0, 0.0), vec3(54.0, 24.0, 10.0), paint::GRANITE);
    b.block(vec3(22.0, -156.0, 0.0), vec3(70.0, 24.0, 10.0), paint::GRANITE);
    b.slot(vec3(-10.5, -156.0, 10.0), 17.0, (5.0, 9.0, 16.0), paint::GRANITE, paint::GRANITE);
    b.trick("over the gap and through the slab", By::Dive, Level::Hard, vec3(-104.0, -156.0, 10.0), vec3(48.0, -156.0, 10.0));
}
