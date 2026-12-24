//! A town stacked up a hillside: the white houses, blue domes and stairs of
//! Santorini on the right, the older stone and barrel roofs of Matera on the left.
//! Each row's roofs are near the ground of the row behind, so the whole hill is run
//! up and down over the houses as easily as by its stairs.

use super::*;
use crate::shapes::{TOWER, VAULT};

/// How much a row is over the one before it, and how deep it is.
const RISE: f32 = 15.0;
const DEEP: f32 = 60.0;
const WIDE: f32 = 170.0;
/// Where the first row begins, and the hill ends.
const FRONT: f32 = 84.0;
const BACK: f32 = -178.0;

pub(super) fn build(b: &mut Build) {
    let front = |row: usize| FRONT - DEEP * row as f32;
    for row in 0..4 {
        let z = RISE * row as f32;
        for (x, color) in [(-WIDE / 2.0, paint::PLASTER), (WIDE / 2.0, paint::CHALK)] {
            let deep = front(row) - BACK;
            b.block(vec3(x, (front(row) + BACK) / 2.0, z), vec3(WIDE, deep, RISE), color);
        }
        // Stairs up to it, one in the stone half and one in the white.
        for (x, color) in [(-101.0 + 17.0 * (row % 2) as f32, paint::STONE), (70.0 - 10.0 * (row % 2) as f32, paint::WHITE)] {
            b.stairs(vec3(x, front(row) + 27.6, z), -std::f32::consts::FRAC_PI_2, 15.0, RISE, color);
        }
    }
    // The houses, by the row they stand on: 0 is the ground before the hill.
    // Each is where, how wide, how high and what is on it.
    #[derive(Clone, Copy)]
    enum On {
        Flat,
        Dome,
        Vault,
        Stack,
    }
    const HOUSES: [&[(f32, f32, f32, On)]; 5] = [
        &[(-146.0, 40.0, 20.0, On::Vault), (-72.0, 30.0, 22.0, On::Flat), (28.0, 40.0, 20.0, On::Flat), (124.0, 44.0, 22.0, On::Dome)],
        &[(-148.0, 36.0, 24.0, On::Flat), (-46.0, 44.0, 20.0, On::Vault), (6.0, 38.0, 23.0, On::Dome), (108.0, 42.0, 20.0, On::Flat), (152.0, 30.0, 25.0, On::Stack)],
        &[(-140.0, 44.0, 20.0, On::Vault), (-52.0, 40.0, 25.0, On::Stack), (4.0, 48.0, 20.0, On::Flat), (132.0, 40.0, 22.0, On::Dome)],
        &[(-146.0, 40.0, 24.0, On::Stack), (-42.0, 46.0, 21.0, On::Vault), (18.0, 36.0, 24.0, On::Dome), (114.0, 50.0, 20.0, On::Flat)],
        &[(-128.0, 46.0, 20.0, On::Vault), (148.0, 36.0, 21.0, On::Dome)],
    ];
    for (row, houses) in HOUSES.into_iter().enumerate() {
        let (z, back) = (RISE * row as f32, if row < 4 { front(row) } else { BACK + 8.0 });
        for (k, &(x, wide, high, on)) in houses.iter().enumerate() {
            let old = x < 0.0;
            let color = if old { if k % 2 == 0 { paint::PLASTER } else { paint::STONE } } else { paint::WHITE };
            // A little way out from the row behind it, enough to walk round.
            let deep = 30.0 + 3.0 * (k % 2) as f32;
            let mut house = b.from(vec3(x, back + deep / 2.0 + if row < 4 { 0.0 } else { 4.0 }, z), 0.0);
            house.block(Vec3::ZERO, vec3(wide, deep, high), color);
            let door = if old { paint::WOOD } else { paint::BLUE };
            house.seen(vec3(-wide * 0.2, deep / 2.0, 0.0), vec3(8.0, 0.6, 14.5), door);
            house.seen(vec3(wide * 0.24, deep / 2.0, 8.0), vec3(6.0, 0.6, 6.0), paint::GLASS);
            match on {
                On::Flat => {}
                On::Dome => {
                    house.solid("dome", vec3(2.0, 0.0, high), 0.0, 0.72);
                }
                On::Vault => {
                    house.solid("vault", vec3(0.0, 0.0, high), 0.0, 1.0).scale = (wide / VAULT.0).min(deep / VAULT.1);
                }
                On::Stack => {
                    house.block(vec3(-wide * 0.14, -4.0, high), vec3(wide * 0.6, deep * 0.6, 17.0), color);
                    house.block(vec3(wide * 0.36, 7.0, high), vec3(5.0, 5.0, 10.0), paint::BRICK);
                }
            }
        }
    }
    // A pool on the third row and seats round it, looking out over the roofs.
    b.seen(vec3(98.0, front(2) + 44.0 - 60.0, RISE * 3.0 - 0.3), vec3(26.0, 16.0, 0.6), paint::WATER);
    b.seen(vec3(64.0, front(1) + 17.0, RISE + 0.0), vec3(12.0, 12.0, 0.4), paint::WATER);
    // On top: the bell wall, and a mill whose sails are arms to hang from.
    let top = RISE * 4.0;
    let mut bell = b.from(vec3(-8.0, -150.0, top), 0.0);
    for x in [-22.0, 0.0, 22.0] {
        bell.block(vec3(x, 0.0, 0.0), vec3(8.0, 8.0, 23.0), paint::WHITE);
    }
    bell.block(vec3(0.0, 0.0, 23.0), vec3(54.0, 9.0, 4.0), paint::WHITE);
    for x in [-11.0, 11.0] {
        bell.block(vec3(x, 0.0, 27.0), vec3(6.0, 6.0, 17.0), paint::WHITE);
        bell.seen(vec3(x, 0.0, 14.0), vec3(6.0, 5.0, 7.0), paint::GOLD);
    }
    bell.block(vec3(0.0, 0.0, 44.0), vec3(32.0, 8.0, 3.0), paint::WHITE);
    bell.block(vec3(-13.5, 0.0, 47.0), vec3(5.0, 5.0, 14.0), paint::BLUE);
    bell.mark("over the bells", Level::Hard, vec3(8.0, 0.0, 47.0));
    let mut mill = b.from(vec3(84.0, -146.0, top), 0.0);
    let scale = 0.55;
    mill.solid("tower", Vec3::ZERO, 0.0, scale);
    let high = TOWER.2 * scale;
    for z in [23.0, 33.0, 43.0, 54.0] {
        mill.solid("ring", vec3(0.0, 0.0, z), 0.0, scale);
    }
    mill.solid("cone", vec3(0.0, 0.0, high), 0.0, 0.62);
    for k in 0..4 {
        let (sin, cos) = trig::sin_cos(std::f32::consts::FRAC_PI_2 * k as f32 + 0.35);
        let hub = vec3(0.0, 17.0, 52.0);
        let end = hub + vec3(cos * 34.0, 0.0, sin * 34.0);
        mill.plank(hub, end, 2.0, 2.0, paint::WOOD);
        mill.plank(hub + (end - hub) * 0.35 + vec3(0.0, 1.2, 0.0), end + vec3(0.0, 1.2, 0.0), 0.6, 8.0, paint::WHITE).hard = false;
    }
    mill.block(vec3(0.0, 14.0, 50.0), vec3(3.0, 6.0, 3.0), paint::WOOD);
    mill.mark("under the mill's cap", Level::Wild, vec3(0.0, 0.0, high + 0.62 * 16.0));

    b.mark("the first white roof", Level::Easy, vec3(28.0, front(0) + 15.0, 20.0));
    b.mark("the top of the hill", Level::Easy, vec3(-60.0, -150.0, top));
    b.mark("the stone chimney house", Level::Hard, vec3(-151.6, front(3) + 11.0, RISE * 3.0 + 41.0));
    // A cat, asleep on a roof.
    let cat = vec3(140.0, front(3) + 24.0, RISE * 3.0 + 20.0);
    b.seen(cat, vec3(5.0, 3.0, 2.2), paint::ORANGE);
    b.seen(cat + vec3(2.6, 0.6, 0.4), vec3(2.2, 2.4, 2.4), paint::ORANGE);

    // What is left of a bridge to the old town: one foot of it, and bars up the wall of the
    // hill for whoever falls short.
    b.block(vec3(203.0, -46.0, 0.0), vec3(7.0, 9.0, 12.0), paint::PLASTER);
    b.block(vec3(166.0, -46.0, 45.0), vec3(8.0, 10.0, 0.6), paint::STONE);
    b.rungs(vec3(170.0, -66.0, 0.0), 0.0, 12.0, [23.5, 34.0], paint::WOOD);
    // Low white walls on the square at the top, and a tall one at the foot of the hill.
    for (k, high) in [7.0, 9.0, 6.0, 8.0].into_iter().enumerate() {
        b.block(vec3(-52.0 + 24.0 * k as f32, -112.0, top), vec3(3.0, 22.0, high), paint::WHITE);
    }
    b.trick("over the walls of the square", By::Vault, Level::Easy, vec3(-68.0, -112.0, top), vec3(40.0, -112.0, top));
    b.block(vec3(101.0, 134.0, 0.0), vec3(148.0, 4.0, 40.0), paint::WHITE);
    b.seen(vec3(101.0, 136.0, 0.0), vec3(148.0, 0.6, 7.0), paint::BLUE);
    for (x, wide) in [(23.0, 34.0), (163.0, 24.0)] {
        b.block(vec3(x, 146.0, 0.0), vec3(wide, 20.0, 10.0), paint::CHALK);
    }
    b.trick("the whitewashed wall", By::Along, Level::Hard, vec3(12.0, 142.0, 10.0), vec3(163.0, 142.0, 10.0));
    // Down over the houses: from the square up on a roof, over the whole row before it to a
    // terrace that comes out to meet one, and off its edge to the foot of the hill.
    b.block(vec3(108.0, 14.5, RISE * 2.0), vec3(38.0, 19.0, 5.0), paint::WHITE);
    b.flow("down over the white houses", Level::Hard, vec3(98.0, -150.0, top), &[
        (Go::Run, vec3(98.0, -84.0, 65.0)),
        (Go::Leap, vec3(98.0, 22.0, 35.0)),
        (Go::Run, vec3(94.0, 48.0, 35.0)),
        (Go::Run, vec3(90.0, 116.0, 0.0)),
    ]);
    b.line("to the chimney house", Level::Easy, vec3(-8.0, front(2) + 15.0, 50.0), vec3(-38.0, front(2) + 15.0, 55.0));
    b.line("over the stairs", Level::Hard, vec3(44.0, front(0) + 15.0, 20.0), vec3(-73.0, front(0) + 15.0, 22.0));
    b.line("from the bells to the mill", Level::Hard, vec3(-14.0, -150.0, top + 47.0), vec3(72.0, -148.0, top + 44.0));
    b.line("the broken bridge", Level::Wild, vec3(130.0, -46.0, 45.0), vec3(250.0, -46.0, 45.0));

    // An old wall with a window in it, and a beam over a low wall on the first terrace.
    b.slot(vec3(-116.0, 136.0, 0.0), 16.0, (10.0, 8.0, 14.0), paint::PLASTER, paint::STONE);
    b.trick("the window in the old wall", By::Dive, Level::Easy, vec3(-156.0, 136.0, 0.0), vec3(-50.0, 136.0, 0.0));
    b.under_bar(vec3(-88.0, 72.0, 15.0), 16.0, (6.0, 16.0), [paint::STONE, paint::WOOD, paint::BLUE, paint::PLASTER]);
    b.trick("the beam on the terrace", By::Bar, Level::Easy, vec3(-120.0, 72.0, 15.0), vec3(-56.0, 72.0, 15.0));
}
