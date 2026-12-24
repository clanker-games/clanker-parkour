//! A building site: floors with no walls yet, a face of scaffold, pipes and sand
//! lying about, a pit with a plank over it, and a crane whose arm goes out over the
//! roofs next door.

use super::*;
use crate::shapes::PIPE;

/// The pit dug for the next house, and how deep it is.
pub const PIT: Rect = Rect::new(452.0, 78.0, 104.0, 80.0);
pub const DEEP: f32 = -14.0;

const FLOOR: f32 = 24.0;
const JIB: f32 = 178.0;

pub(super) fn build(b: &mut Build) {
    // The house so far: posts, and floors with bays left open.
    let mut frame = b.from(vec3(0.0, -74.0, 0.0), 0.0);
    let (xs, ys) = ([-66.0, -22.0, 22.0, 66.0], [-40.0, 0.0, 40.0]);
    let open: [&[(usize, usize)]; 4] = [&[(1, 1)], &[(2, 0), (0, 1)], &[(1, 0), (1, 1)], &[(0, 0), (2, 0), (2, 1)]];
    for (level, open) in open.into_iter().enumerate() {
        let z = FLOOR * (level + 1) as f32;
        for i in 0..3 {
            for j in 0..2 {
                if open.contains(&(i, j)) {
                    continue;
                }
                let middle = vec2((xs[i] + xs[i + 1]) / 2.0, (ys[j] + ys[j + 1]) / 2.0);
                frame.block(middle.at_height(z - 3.0), vec3(44.0, 40.0, 3.0), paint::STONE);
            }
        }
        for x in xs {
            for y in ys {
                // Beams tie the posts where no floor is yet.
                if level < 3 || y < 40.0 {
                    frame.block(vec3(x, y, z - FLOOR), vec3(4.4, 4.4, FLOOR - 3.0), paint::STONE);
                }
            }
        }
        for y in ys {
            frame.block(vec3(0.0, y, z - 3.4), vec3(136.0, 4.0, 3.3), paint::STONE);
        }
        for x in xs {
            frame.block(vec3(x, 0.0, z - 3.5), vec3(4.0, 84.0, 3.3), paint::STONE);
        }
    }
    // Rods where the next posts will be.
    for x in xs {
        frame.seen(vec3(x, -40.0, 96.0), vec3(1.6, 1.6, 9.0), paint::RED_ROCK);
    }
    frame.mark("the first floor", Level::Easy, vec3(-44.0, -20.0, FLOOR));
    frame.mark("the top floor", Level::Easy, vec3(0.0, -20.0, FLOOR * 4.0));
    piano(&mut frame, vec3(-48.0, 26.0, FLOOR * 4.0));

    // Scaffold along its front, its boards a jump apart, and a ramp up to the first.
    let mut scaffold = b.from(vec3(0.0, -22.0, 0.0), 0.0);
    for x in [-70.0, -42.0, -14.0, 14.0, 42.0, 70.0] {
        for y in [-4.0, 6.0] {
            scaffold.block(vec3(x, y, 0.0), vec3(1.2, 1.2, 100.0), paint::BLUE);
        }
    }
    for level in 0..4 {
        let z = 18.0 + 23.0 * level as f32;
        // A bay is left out of each, to go up through.
        let gap = [2, 0, 3, 1][level];
        for bay in 0..5 {
            if bay != gap {
                scaffold.block(vec3(-56.0 + 28.0 * bay as f32, 1.0, z - 1.2), vec3(28.0, 9.0, 1.2), paint::WOOD);
            }
        }
        scaffold.plank(vec3(-70.0, 6.0, z + 9.0), vec3(70.0, 6.0, z + 9.0), 1.2, 1.2, paint::BLUE);
    }
    scaffold.plank(vec3(-112.0, 1.0, -0.6), vec3(-69.0, 1.0, 18.0), 9.0, 1.4, paint::WOOD);

    // The crane: a mast with rungs all the way, and an arm to run out on.
    let mut crane = b.from(vec3(152.0, -72.0, 0.0), 0.0);
    crane.block(Vec3::ZERO, vec3(26.0, 26.0, 8.0), paint::STONE);
    let top = 162.0;
    for (x, y) in [(-7.0, -7.0), (7.0, -7.0), (-7.0, 7.0), (7.0, 7.0)] {
        crane.block(vec3(x, y, 8.0), vec3(1.8, 1.8, top - 8.0), paint::GOLD);
    }
    let mut z = 31.0;
    while z < top - 5.0 {
        for side in [-1.0, 1.0] {
            crane.block(vec3(0.0, side * 7.0, z - 1.6), vec3(16.0, 2.0, 1.6), paint::GOLD);
            crane.block(vec3(side * 7.0, 0.0, z - 1.6), vec3(2.0, 12.0, 1.6), paint::GOLD);
        }
        z += 11.0;
    }
    // Behind the rungs of the side one comes from there is a plate, so that they are a ladder
    // and no bars to swing through.
    crane.block(vec3(-5.2, 0.0, 27.0), vec3(1.2, 12.0, top - 27.0), paint::SLATE);
    crane.block(vec3(0.0, 0.0, top), vec3(18.0, 18.0, 2.1), paint::SLATE);
    // North, over the roofs, and its weights the other way.
    crane.block(vec3(0.0, -JIB / 2.0, top + 0.4), vec3(7.0, JIB, 2.0), paint::GOLD);
    crane.block(vec3(0.0, 34.0, top + 0.4), vec3(9.0, 52.0, 2.0), paint::GOLD);
    crane.block(vec3(0.0, 50.0, top - 16.0), vec3(12.0, 14.0, 16.4), paint::STONE);
    crane.block(vec3(13.0, 0.0, top - 12.0), vec3(10.0, 12.0, 13.0), paint::WHITE);
    crane.block(vec3(0.0, 0.0, top + 2.4), vec3(4.0, 4.0, 26.0), paint::GOLD);
    for end in [vec3(0.0, -JIB * 0.8, top + 2.4), vec3(0.0, 56.0, top + 2.4)] {
        crane.plank(vec3(0.0, 0.0, top + 28.0), end, 0.7, 0.7, paint::ROAD).hard = false;
    }
    // What it was lifting when everyone went home: a floor to sit on, over the drop.
    crane.seen(vec3(0.0, -JIB + 26.0, 132.0), vec3(0.7, 0.7, top - 132.0), paint::ROAD);
    crane.block(vec3(0.0, -JIB + 26.0, 130.0), vec3(26.0, 14.0, 2.0), paint::WOOD);
    crane.chair(vec3(0.0, -JIB + 7.0, top + 2.4), -std::f32::consts::FRAC_PI_2, paint::BRICK);
    crane.mark("the crane's cab", Level::Hard, vec3(13.0, 0.0, top + 1.0));
    crane.mark("the chair on the crane's arm", Level::Hard, vec3(0.0, -JIB + 20.0, top + 2.4));

    // Pipes in a heap, and two alone.
    let (long, thick) = PIPE;
    let mut heap = b.from(vec3(79.0, 118.0, 0.0), 0.2);
    let across = thick * 1.86;
    for (k, z) in [(-1.0, 0.0), (0.0, 0.0), (1.0, 0.0), (-0.5, 1.0), (0.5, 1.0), (0.0, 2.0)] {
        heap.solid("pipe", vec3(0.0, k * across, z * thick * 1.6), 0.0, 1.0);
    }
    heap.mark("the heap of pipes", Level::Easy, vec3(long * 0.3, 0.0, thick * 3.2 + thick * 1.84));
    b.solid("pipe", vec3(24.0, 96.0, 0.0), 1.2, 1.3);
    for (x, y, scale) in [(46.0, 142.0, 1.0), (72.0, 152.0, 0.8), (-160.0, -120.0, 1.1)] {
        b.solid("heap", vec3(x, y, -0.4), x, scale);
    }
    // The site's huts, one on another, with a stair of pallets.
    for (x, y, z, color) in [(166.0, 60.0, 0.0, paint::WHITE), (162.0, 62.0, 20.0, paint::BLUE), (166.0, 111.5, 0.0, paint::TEAL)] {
        b.block(vec3(x, y, z), vec3(22.0, 50.0 - z, 20.0), color);
    }
    b.block(vec3(146.0, 76.0, 0.0), vec3(12.0, 12.0, 9.0), paint::WOOD);
    b.mark("the huts", Level::Easy, vec3(162.0, 62.0, 40.0));

    // Over the pit: a plank, a girder with a gap, and a ramp out.
    let pit = |x: f32, y: f32| vec2(PIT.x + x, PIT.y + y) - Area::Site.at();
    b.plank(pit(30.0, -6.0).at_height(1.0), pit(30.0, 86.0).at_height(1.0), 5.0, 1.4, paint::WOOD);
    b.block(pit(62.0, 12.0).at_height(DEEP), vec3(7.0, 7.0, 16.0), paint::STONE);
    b.block(pit(66.0, 40.0).at_height(DEEP), vec3(7.0, 7.0, 16.0), paint::STONE);
    b.block(pit(62.0, 64.0).at_height(DEEP), vec3(7.0, 7.0, 16.0), paint::STONE);
    b.plank(pit(104.5, 14.0).at_height(0.2), pit(74.0, 14.0).at_height(DEEP - 0.4), 16.0, 2.0, paint::SAND);
    // A digger, its arm a way up to its roof.
    let mut digger = b.from(vec3(-164.0, 128.0, 0.0), -0.3);
    for y in [-9.0, 9.0] {
        digger.block(vec3(0.0, y, 0.0), vec3(32.0, 6.0, 7.0), paint::ROAD);
    }
    digger.block(vec3(-2.0, 0.0, 6.0), vec3(28.0, 18.0, 11.0), paint::GOLD);
    digger.block(vec3(4.0, -4.0, 17.0), vec3(12.0, 10.0, 11.0), paint::GLASS);
    digger.plank(vec3(10.0, 5.0, 16.0), vec3(36.0, 5.0, 34.0), 4.0, 4.0, paint::GOLD);
    digger.plank(vec3(34.0, 5.0, 34.0), vec3(46.0, 5.0, 25.0), 3.4, 3.4, paint::GOLD);
    // Blocks of brick on pallets, for a line of low jumps by the gate.
    for (k, (x, y)) in [(-150.0, 40.0), (-128.0, 46.0), (-104.0, 40.0), (-84.0, 50.0)].into_iter().enumerate() {
        b.turned(vec3(x, y, 0.0), vec3(12.0, 9.0, 8.0 + 3.0 * (k % 3) as f32), 0.2 * k as f32, paint::BRICK);
    }

    // Boards and pipes laid up on trestles by the fence, and a way under them.
    b.gate(vec3(60.0, -160.0, 0.0), vec3(24.0, 32.0, 5.0), paint::WOOD, paint::GOLD);
    b.block(vec3(60.0, -166.0, 14.6), vec3(22.0, 14.0, 7.0), paint::BAMBOO);
    b.trick("under the boards", By::Under, Level::Easy, vec3(20.0, -160.0, 0.0), vec3(94.0, -160.0, 0.0));
    // Sheet piles across the pit, and two scaffold poles over it.
    b.block(vec3(-101.0, 98.0, DEEP), vec3(3.0, 100.0, 44.0), paint::RED_ROCK);
    b.trick("the sheet piles", By::Along, Level::Easy, vec3(-94.0, 164.0, 0.0), vec3(-94.0, 46.0, 0.0));
    for y in [84.0, 112.0] {
        b.rail(vec3(-76.0, y, DEEP), vec3(-54.0, y, DEEP), 21.0 - DEEP, paint::BLUE);
    }
    b.trick("the poles over the pit", By::Swing, Level::Easy, vec3(-65.0, 164.0, 0.0), vec3(-65.0, 46.0, 0.0));
    b.line("the brick pallets", Level::Easy, vec3(-150.0, 40.0, 8.0), vec3(-128.0, 46.0, 11.0));
    b.line("the hut to the pipes", Level::Hard, vec3(172.0, 112.0, 20.0), vec3(96.0, 122.0, 30.0));
    b.line("the top floor to the crane", Level::Wild, vec3(20.0, -74.0, 96.0), vec3(152.0, -74.0, 91.0));
    // From the gate over the bricks, up the ramp and along the boards, off their end to a
    // stack of pallets, and round by the huts to the harbor.
    b.block(vec3(140.0, -14.0, 0.0), vec3(16.0, 26.0, 11.0), paint::BAMBOO);
    b.flow("through the site to the harbor", Level::Hard, vec3(-190.0, -21.0, 0.0), &[
        (Go::Run, vec3(-60.0, -21.0, 18.0)),
        (Go::Leap, vec3(24.0, -21.0, 18.0)),
        (Go::Leap, vec3(140.0, -20.0, 11.0)),
        (Go::Leap, vec3(166.0, 41.0, 20.0)),
        (Go::Run, vec3(175.2, 82.0, 20.0)),
        (Go::Run, vec3(170.0, 126.0, 20.0)),
        (Go::Leap, vec3(166.0, 154.0, 20.0)),
        (Go::Leap, vec3(160.0, 206.0, 20.0)),
    ]);
    // A box from the harbor, half way back there.
    b.block(vec3(158.0, 151.0, 0.0), vec3(48.0, 20.0, 20.0), paint::GOLD);

    // A gap in a hoarding, and a scaffold pole over a row of bricks.
    b.slot(vec3(-12.0, -132.0, 0.0), 17.0, (11.0, 7.0, 15.0), paint::BLUE, paint::WOOD);
    b.trick("the gap in the hoarding", By::Dive, Level::Easy, vec3(-52.0, -132.0, 0.0), vec3(54.0, -132.0, 0.0));
    b.under_bar(vec3(34.0, 40.0, 0.0), 17.0, (8.0, 17.0), [paint::BRICK, paint::BLUE, paint::GOLD, paint::BLUE]);
    b.trick("the pole over the bricks", By::Bar, Level::Easy, vec3(2.0, 40.0, 0.0), vec3(66.0, 40.0, 0.0));
}

/// Someone got it up there.
fn piano(b: &mut Build, at: Vec3) {
    b.block(at, vec3(16.0, 6.0, 12.0), paint::ROAD);
    b.seen(at + vec3(0.0, 4.0, 7.0), vec3(14.0, 3.0, 1.0), paint::WHITE);
    b.block(at + vec3(0.0, 10.0, 0.0), vec3(8.0, 4.0, 6.0), paint::BRICK);
}
