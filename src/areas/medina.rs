//! An old walled town of lanes a jump wide, after Fez and Marrakech: flat roofs all
//! at about one height, courtyards that are holes to go round, cloth and beams over
//! the lanes, and a tall square tower to steer by.

use super::*;

/// The lines the lanes run on, and how far a wall stands back from them.
const ACROSS: [f32; 7] = [-172.0, -116.0, -62.0, -4.0, 52.0, 110.0, 172.0];
const DOWN: [f32; 6] = [-168.0, -108.0, -52.0, 6.0, 62.0, 120.0];

/// How high each house is, by row from the back, and 0 for open ground.
const HIGH: [[f32; 6]; 5] = [
    [40.0, 46.0, 38.0, 52.0, 0.0, 44.0],
    [46.0, 36.0, 42.0, 36.0, 46.0, 38.0],
    [36.0, 44.0, 0.0, 0.0, 38.0, 48.0],
    [44.0, 36.0, 0.0, 0.0, 44.0, 36.0],
    [34.0, 42.0, 36.0, 30.0, 36.0, 42.0],
];
/// Those with a courtyard, by column and row.
const COURTS: [(usize, usize); 3] = [(3, 0), (0, 1), (4, 2)];

pub(super) fn build(b: &mut Build) {
    let mut rng = Rng::new(17);
    let paints = [paint::PLASTER, paint::RED_ROCK, paint::PLASTER, paint::SAND, paint::BRICK];
    for (row, heights) in HIGH.iter().enumerate() {
        for (column, &high) in heights.iter().enumerate() {
            let (x0, x1) = (ACROSS[column], ACROSS[column + 1]);
            let (y0, y1) = (DOWN[row], DOWN[row + 1]);
            if high == 0.0 {
                continue;
            }
            // Lanes are 1 to 2 m wide, and no two walls quite in line.
            let mut back = || rng.range_f32(4.0, 8.5);
            // The end of the broken bridge stands out from one of them.
            let bridge = if (column, row) == (0, 2) { 20.0 } else { 0.0 };
            let (x0, x1, y0, y1) = (x0 + back() + bridge, x1 - back(), y0 + back(), y1 - back());
            let (middle, size) = (vec2((x0 + x1) / 2.0, (y0 + y1) / 2.0), vec2(x1 - x0, y1 - y0));
            let color = paints[(column * 2 + row * 3) % paints.len()];
            let mut house = b.from(middle.at_height(0.0), 0.0);
            if COURTS.contains(&(column, row)) {
                // Four wings round a yard with a tree in a pot.
                const WING: f32 = 13.0;
                for side in [-1.0, 1.0] {
                    house.block(vec3(0.0, side * (size.y - WING) / 2.0, 0.0), vec3(size.x, WING, high), color);
                    let wing = vec3(WING, size.y - WING * 2.0, high);
                    if side > 0.0 {
                        house.block(vec3((size.x - WING) / 2.0, 0.0, 0.0), wing, color);
                    } else {
                        // One wing has a way in under it.
                        house.block(vec3(-(size.x - WING) / 2.0, 0.0, 18.0), wing - vec3(0.0, 0.0, 18.0), color);
                    }
                }
                house.block(Vec3::ZERO, vec3(7.0, 7.0, 6.0), paint::TEAL);
                house.leaves(vec3(0.0, 0.0, 17.0), 0.0, 0.45, 0);
                house.rungs(vec3(0.0, (size.y - WING * 2.0) / -2.0, 0.0), std::f32::consts::FRAC_PI_2, 14.0, [23.5, 34.0, 44.5], paint::WOOD);
            } else {
                house.block(Vec3::ZERO, size.at_height(high), color);
            }
            // Doors and small high windows, to look at.
            for (at, flat) in [(vec2(0.0, size.y / 2.0), vec2(8.0, 0.5)), (vec2(size.x / 2.0, 0.0), vec2(0.5, 8.0))] {
                house.seen(at.at_height(0.0), flat.at_height(14.0), paint::TEAL);
                house.seen((at + vec2(flat.x, flat.y) * 1.4).at_height(high - 14.0), (flat * 0.6 + vec2(0.4, 0.4)).at_height(5.0), paint::GLASS);
            }
            // What is on a roof: a stair head, a rug hung out, a low wall to sit on.
            match (column + row * 2) % 4 {
                // The broken bridge comes down here.
                _ if (column, row) == (0, 2) => {}
                0 => {
                    house.block(vec3(-size.x * 0.26, -size.y * 0.24, high), vec3(13.0, 13.0, 16.0), color);
                }
                1 => house.rail(
                    vec3(-size.x * 0.3, size.y * 0.1, high), vec3(size.x * 0.3, size.y * 0.1, high), 11.0, paint::WOOD,
                ),
                2 => {
                    house.block(vec3(0.0, -size.y / 2.0 + 1.5, high), vec3(size.x * 0.7, 3.0, 6.5), color);
                }
                _ => {
                    house.seen(vec3(size.x * 0.1, 0.0, high), vec3(14.0, 9.0, 0.4), paint::ORANGE);
                }
            }
        }
    }
    // Beams over the lanes, in reach from the street and a jump from the roofs.
    for (from, to) in [
        (vec2(-68.0, 34.0), vec2(-54.0, 34.0)),
        (vec2(-68.0, 22.0), vec2(-54.0, 22.0)),
        (vec2(-10.0, -74.0), vec2(2.0, -74.0)),
        (vec2(46.0, 84.0), vec2(58.0, 84.0)),
        (vec2(-122.0, -20.0), vec2(-110.0, -20.0)),
        (vec2(104.0, -80.0), vec2(116.0, -80.0)),
        (vec2(104.0, 90.0), vec2(116.0, 90.0)),
    ] {
        b.plank(from.at_height(24.0), to.at_height(24.0), 3.0, 2.0, paint::WOOD);
    }
    // The market in the middle: stalls whose cloth is a slope up to the roofs.
    for (x, y, turn, color) in [(-46.0, 34.0, 0.0, paint::ORANGE), (36.0, -22.0, std::f32::consts::PI, paint::BLUE), (36.0, 30.0, std::f32::consts::PI, paint::GOLD)] {
        let mut stall = b.from(vec3(x, y, 0.0), turn);
        stall.plank(vec3(13.0, 0.0, 16.4), vec3(-10.0, 0.0, 24.0), 26.0, 1.0, color);
        for y in [-11.0, 11.0] {
            stall.block(vec3(11.0, y, 0.0), vec3(1.6, 1.6, 15.8), paint::WOOD);
        }
        stall.block(vec3(4.0, 0.0, 0.0), vec3(9.0, 20.0, 7.0), paint::WOOD);
    }
    b.ring_of_benches(vec3(-6.0, 18.0, 0.0), 21.0, 8, 0, paint::STONE);
    b.block(vec3(-6.0, 18.0, 0.0), vec3(9.0, 9.0, 11.0), paint::TEAL);
    b.seen(vec3(-6.0, 18.0, 11.0), vec3(7.0, 7.0, 0.4), paint::WATER);
    // Crates against the first house in, and the gate one comes in by.
    b.block(vec3(-20.0, 126.0, 0.0), vec3(11.0, 11.0, 11.0), paint::WOOD);
    b.block(vec3(-31.0, 125.0, 0.0), vec3(10.0, 10.0, 20.0), paint::WOOD);
    for side in [-1.0, 1.0] {
        let x = -4.0 + side * 43.0;
        b.block(vec3(x, 146.0, 0.0), vec3(24.0, 14.0, 44.0), paint::RED_ROCK);
        b.rungs(vec3(x, 153.0, 0.0), std::f32::consts::FRAC_PI_2, 10.0, [23.5, 34.0], paint::PLASTER);
    }
    b.block(vec3(-4.0, 146.0, 24.0), vec3(64.0, 11.0, 7.0), paint::RED_ROCK);
    b.mark("the gate's towers", Level::Easy, vec3(-46.0, 146.0, 44.0));

    // An awning on posts over the fountain, half way over the market from roof to roof.
    for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        b.block(vec3(-4.0 + 6.6 * x, 18.0 + 6.6 * y, 0.0), vec3(1.6, 1.6, 34.0), paint::WOOD);
    }
    b.block(vec3(-4.0, 18.0, 34.0), vec3(17.0, 17.0, 2.0), paint::ORANGE);
    b.flow("over the market", Level::Hard, vec3(-150.0, 34.0, 44.0), &[
        (Go::Leap, vec3(-108.0, 30.0, 36.0)),
        (Go::Leap, vec3(-7.0, 18.0, 36.0)),
        (Go::Leap, vec3(64.0, 24.0, 44.0)),
        (Go::Leap, vec3(124.0, 34.0, 36.0)),
        (Go::Leap, vec3(134.0, 78.0, 42.0)),
    ]);

    // The tower: a square one, held by the bands of tile round it.
    let mut tower = b.from(vec3(82.0, -138.0, 0.0), 0.0);
    tower.block(Vec3::ZERO, vec3(28.0, 28.0, 130.0), paint::SAND);
    let mut z = 24.0;
    while z < 128.0 {
        let color = if (z as i32) % 3 == 0 { paint::TEAL } else { paint::PLASTER };
        tower.block(vec3(0.0, 0.0, z - 1.6), vec3(31.6, 31.6, 1.6), color);
        z += 10.8;
    }
    tower.block(vec3(0.0, 0.0, 129.6), vec3(33.0, 33.0, 2.4), paint::TEAL);
    tower.block(vec3(0.0, 0.0, 132.0), vec3(13.0, 13.0, 21.0), paint::SAND);
    tower.solid("dome", vec3(0.0, 0.0, 153.0), 0.0, 0.42);
    tower.mark("the tower's walk", Level::Hard, vec3(11.0, 0.0, 132.0));
    b.mark("a roof on the market", Level::Easy, vec3(-88.0, -20.0, 44.0));
    b.mark("the far corner's roof", Level::Easy, vec3(-144.0, -132.0, 40.0));

    // The other half of the broken bridge to the hill.
    b.block(vec3(-133.0, -46.0, 36.0), vec3(30.0, 10.0, 9.0), paint::PLASTER);
    // The tanners' yard: vats of color under a wall, and a stand at each end.
    b.block(vec3(-118.0, 128.0, 0.0), vec3(124.0, 4.0, 42.0), paint::SAND);
    for (x, wide) in [(-167.0, 26.0), (-66.0, 16.0)] {
        b.block(vec3(x, 140.0, 0.0), vec3(wide, 20.0, 10.0), paint::PLASTER);
    }
    for k in 0..8 {
        let at = vec3(-135.0 + 14.0 * (k % 4) as f32, 137.0 + 14.0 * (k / 4) as f32, -0.2);
        b.seen(at, vec3(11.0, 11.0, 1.0), paint::PLASTER);
        b.seen(at, vec3(9.0, 9.0, 1.4), [paint::BRICK, paint::GOLD, paint::BLUE, paint::WHITE, paint::ORANGE][k % 5]);
    }
    b.trick("over the vats", By::Along, Level::Easy, vec3(-174.0, 136.0, 10.0), vec3(-66.0, 136.0, 10.0));
    b.trick("up the low house", By::Up, Level::Easy, vec3(-198.0, 92.0, 0.0), vec3(-158.0, 92.0, 34.0));
    b.line("the broken bridge, back", Level::Wild, vec3(-121.0, -46.0, 45.0), vec3(-230.0, -46.0, 45.0));
    b.line("over a lane", Level::Easy, vec3(-88.0, -8.0, 44.0), vec3(-88.0, 34.0, 36.0));
    b.line("between the gate's towers", Level::Hard, vec3(-56.0, 146.0, 44.0), vec3(38.0, 146.0, 44.0));
    // A plank over to the stairs on the houses next door.
    b.plank(vec3(158.0, 98.0, 42.4), vec3(213.0, 102.0, 48.0), 5.0, 1.6, paint::WOOD);
    b.mark("the far roof by the plank", Level::Easy, vec3(148.0, 98.0, 42.0));

    // A hole in the town's wall, and a loom to go under.
    let mut hole = b.from(vec3(177.0, -66.0, 0.0), std::f32::consts::FRAC_PI_2);
    hole.slot(Vec3::ZERO, 16.0, (10.0, 7.5, 16.0), paint::RED_ROCK, paint::SAND);
    hole.trick("the hole in the town wall", By::Dive, Level::Easy, vec3(-40.0, 0.0, 0.0), vec3(66.0, 0.0, 0.0));
    b.under_bar(vec3(98.0, 130.0, 0.0), 17.0, (6.5, 16.0), [paint::WOOD, paint::WOOD, paint::ORANGE, paint::TEAL]);
    b.trick("the loom", By::Bar, Level::Easy, vec3(66.0, 130.0, 0.0), vec3(130.0, 130.0, 0.0));
}
