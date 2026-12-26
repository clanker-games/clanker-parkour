//! What is asked of the solids is answered as though every triangle were gone through: the
//! grid and its strips only leave out what a question cannot meet.

use engine::prelude::*;
use parkour::geom::{Body, RayHit, Solids, WALKABLE, cross, unit};
use parkour::runner::RUNNER;
use parkour::town::town;

fn within(rng: &mut Rng, low: Vec3, high: Vec3) -> Vec3 {
    vec3(rng.range_f32(low.x, high.x), rng.range_f32(low.y, high.y), rng.range_f32(low.z, high.z))
}

/// A crowd of boxes, a few hundred triangles in a cell and far over one another, each in
/// the solids of all and in ones of its own.
fn crowd(rng: &mut Rng) -> (Solids, Vec<Solids>) {
    let (mut all, mut each) = (Solids::new(), Vec::new());
    for _ in 0..160 {
        let at = within(rng, vec3(-30.0, -30.0, -50.0), vec3(30.0, 30.0, 90.0));
        let size = within(rng, vec3(0.5, 0.5, 0.5), vec3(14.0, 14.0, 14.0));
        let turn = rng.range_f32(0.0, 6.0);
        let mut own = Solids::new();
        own.add_block(at, size, turn);
        own.finish();
        all.add_block(at, size, turn);
        each.push(own);
    }
    all.finish();
    (all, each)
}

/// The first of all the triangles that the line meets, by a plane and three sides, which is
/// another way than the one the solids go by.
fn first_met(solids: &Solids, from: Vec3, to: Vec3, floors: bool) -> Option<f32> {
    let way = to - from;
    let met = solids.tris().iter().filter(|tri| !floors || tri.normal.z >= WALKABLE).filter_map(|tri| {
        let normal = unit(cross(tri.at[1] - tri.at[0], tri.at[2] - tri.at[0]));
        let share = (tri.at[0] - from).dot(normal) / way.dot(normal);
        let at = from + way * share;
        let side = |k: usize| cross(tri.at[(k + 1) % 3] - tri.at[k], at - tri.at[k]).dot(normal);
        ((0.0..=1.0).contains(&share) && (0..3).all(|k| side(k) >= 0.0)).then_some(share)
    });
    met.reduce(f32::min)
}

/// The two ways round off apart, so a line that only just meets something may do so by one.
fn agree(said: Option<RayHit>, met: Option<f32>) -> bool {
    match (said, met) {
        (Some(hit), Some(share)) => (hit.share - share).abs() < 1e-3,
        (None, None) => true,
        _ => false,
    }
}

#[test]
fn a_ray_meets_the_first_of_all_the_triangles() {
    let mut rng = Rng::new(7);
    let (all, _) = crowd(&mut rng);
    let (mut met, mut apart, mut asked) = (0, 0, 0);
    for (solids, low, high, count) in [
        (&all, vec3(-45.0, -45.0, -60.0), vec3(45.0, 45.0, 100.0), 6000),
        (&town().solids, vec3(-800.0, -900.0, -10.0), vec3(800.0, 560.0, 120.0), 1500),
    ] {
        for _ in 0..count {
            let from = within(&mut rng, low, high);
            // As long as a runner's looks are, and up or down as well.
            let reach = rng.range_f32(1.0, 40.0);
            let to = from + within(&mut rng, vec3(-reach, -reach, -reach), vec3(reach, reach, reach));
            let down = rng.range_f32(1.0, 60.0);
            let answers = [
                (solids.ray(from, to), first_met(solids, from, to, false)),
                (solids.floor(from, down), first_met(solids, from, from - vec3(0.0, 0.0, down), true)),
            ];
            for (said, share) in answers {
                asked += 1;
                met += u32::from(share.is_some());
                apart += u32::from(!agree(said, share));
            }
        }
    }
    assert!(met > 2000 && met < asked - 1000, "{met} of {asked} met something, which says little");
    assert!(apart <= 2, "{apart} of {asked} are not what going through all of them gives");
}

#[test]
fn a_body_meets_in_a_crowd_what_it_meets_of_each_alone() {
    let mut rng = Rng::new(8);
    let bodies = [RUNNER.body, Body { radius: 0.8, height: 1.6, lift: 0.0 }];
    let (mut free, mut pushed, mut inside) = (0, 0, 0);
    for _ in 0..4 {
        let (all, each) = crowd(&mut rng);
        for _ in 0..1500 {
            let feet = within(&mut rng, vec3(-45.0, -45.0, -65.0), vec3(45.0, 45.0, 100.0));
            for body in &bodies {
                let fits = all.fits(body, feet);
                assert_eq!(fits, each.iter().all(|one| one.fits(body, feet)), "at {feet:?}");
                free += u32::from(fits);
                let deepest = each.iter().filter_map(|one| one.push(body, feet)).map(|push| push.depth).reduce(f32::max);
                assert_eq!(all.push(body, feet).map(|push| push.depth), deepest, "at {feet:?}");
                pushed += u32::from(deepest.is_some());
            }
            let within_one = each.iter().any(|one| one.inside(feet));
            assert_eq!(all.inside(feet), within_one, "at {feet:?}");
            inside += u32::from(within_one);
        }
    }
    assert!(free > 1000 && pushed > 1000 && inside > 200, "{free} free, {pushed} pushed, {inside} inside, which says little");
}

#[test]
fn of_two_things_alike_the_first_is_met() {
    let mut rng = Rng::new(11);
    let boxes: Vec<_> = (0..90).map(|_| (within(&mut rng, vec3(-20.0, -20.0, 0.0), vec3(20.0, 20.0, 60.0)), rng.range_f32(0.0, 6.0))).collect();
    let mut twice = Solids::new();
    for (at, turn) in boxes.iter().chain(&boxes) {
        twice.add_block(*at, vec3(7.0, 5.0, 6.0), *turn);
    }
    twice.finish();
    let mut met = 0;
    for _ in 0..4000 {
        let from = within(&mut rng, vec3(-25.0, -25.0, -5.0), vec3(25.0, 25.0, 65.0));
        let to = from + within(&mut rng, vec3(-15.0, -15.0, -15.0), vec3(15.0, 15.0, 15.0));
        for hit in [twice.ray(from, to), twice.floor(from, 20.0)].into_iter().flatten() {
            assert!((hit.piece as usize) < boxes.len(), "the second of two alike, from {from:?} to {to:?}");
            met += 1;
        }
    }
    assert!(met > 1000, "{met} met, which says little");
}

#[test]
fn a_body_that_is_nowhere_fits_nowhere() {
    let mut low_and_high = Solids::new();
    low_and_high.add_block(vec3(4.0, 4.0, 2.0), vec3(3.0, 3.0, 4.0), 0.0);
    low_and_high.add_block(vec3(12.0, 12.0, 105.0), vec3(3.0, 3.0, 10.0), 0.0);
    low_and_high.finish();
    for at in [vec2(4.0, 4.0), vec2(12.0, 12.0)] {
        assert!(!low_and_high.fits(&RUNNER.body, at.at_height(f32::NAN)), "at {at:?}");
    }
    assert!(!low_and_high.fits(&RUNNER.body, vec3(f32::NAN, 4.0, 0.0)));
    assert!(Solids::new().fits(&RUNNER.body, Vec3::ZERO));
}

#[test]
fn what_is_over_a_place_is_each_triangle_there_once() {
    let solids = &town().solids;
    let mut rng = Rng::new(9);
    for _ in 0..400 {
        let low = vec2(rng.range_f32(-800.0, 800.0), rng.range_f32(-900.0, 560.0));
        let high = low + vec2(rng.range_f32(0.0, 50.0), rng.range_f32(0.0, 50.0));
        let bits = |at: [Vec3; 3]| at.map(|v| [v.x.to_bits(), v.y.to_bits(), v.z.to_bits()]);
        let mut said = Vec::new();
        solids.over(low, high, |at| said.push(bits(at)));
        let meets = |at: &[Vec3; 3]| {
            let (x, y) = (at.map(|v| v.x), at.map(|v| v.y));
            let over = |v: [f32; 3], low: f32, high: f32| v.iter().any(|v| *v >= low) && v.iter().any(|v| *v <= high);
            over(x, low.x, high.x) && over(y, low.y, high.y)
        };
        let mut all: Vec<_> = solids.tris().iter().filter(|tri| meets(&tri.at)).map(|tri| bits(tri.at)).collect();
        said.sort_unstable();
        all.sort_unstable();
        assert!(said == all, "{} said and {} there, from {low:?} to {high:?}", said.len(), all.len());
    }
}

#[test]
fn the_ledges_near_a_place_are_in_order_and_none_is_left_out() {
    let ledges = &town().ledges;
    let mut rng = Rng::new(10);
    let mut found = 0;
    for _ in 0..2000 {
        let p = vec2(rng.range_f32(-800.0, 800.0), rng.range_f32(-900.0, 560.0));
        let reach = rng.range_f32(1.0, 30.0);
        let near = ledges.near(p, reach);
        assert!(near.is_sorted_by(|a, b| a < b), "{near:?}");
        for (id, ledge) in ledges.iter() {
            if (ledge.at(ledge.nearest(p)).ground() - p).length() < reach - 0.01 {
                assert!(near.binary_search(&id).is_ok(), "{id} is by {p:?} and is not said to be");
                found += 1;
            }
        }
    }
    assert!(found > 1000, "{found} found, which says little");
}
