//! Whether a time is of the game as it is now, `src/older.rs`: that a change to any move or to
//! what stands by a run is noticed, and nothing else is.

use std::collections::BTreeMap;

use engine::prelude::*;
use parkour::Tuning;
use parkour::geom::Solids;
use parkour::older::{Ground, proof, tries};
use parkour::runner::{Moves, Runner};
use parkour::track::Track;

#[test]
fn the_runs_that_tell_how_a_body_moves_go_through_every_move_but_the_crawl() {
    let mut seen = BTreeMap::new();
    tries(&Tuning::default().moves, |runner| {
        let name = format!("{:?}", runner.mode);
        *seen.entry(name.split([' ', '{']).next().unwrap().to_string()).or_insert(0) += 1;
    });
    for name in ["Ground", "Air", "Hang", "Way", "Vault", "Wall", "Swing", "Slide", "Roll", "Down", "Rise", "Dive", "Under"] {
        assert!(seen.contains_key(name), "none {name}: {seen:?}");
    }
}

#[test]
fn a_number_of_the_moves_that_changes_is_noticed() {
    let usual = Tuning::default().moves;
    assert_eq!(proof(&usual), proof(&usual.clone()));
    let table = serde_json::to_value(&usual).unwrap();
    let mut unnoticed = Vec::new();
    for (name, value) in table.as_object().unwrap() {
        let Some(number) = value.as_f64() else { continue };
        let mut other = table.clone();
        other[name] = if value.is_u64() { (number as u64 + 3).into() } else { (number * 1.1).into() };
        let moves: Moves = serde_json::from_value(other).unwrap();
        if proof(&moves) == proof(&usual) {
            unnoticed.push(name.clone());
        }
    }
    assert!(unnoticed.is_empty(), "{unnoticed:?}");
}

/// A wide ground with a wall by the way and one far from it, `aside` south of where it was.
fn yard(aside: f32, far: f32) -> Solids {
    let mut solids = Solids::new();
    solids.add_block(vec3(0.0, 0.0, -5.0), vec3(900.0, 900.0, 10.0), 0.0);
    solids.add_block(vec3(50.0, 20.0 + aside, 10.0), vec3(20.0, 10.0, 20.0), 0.0);
    solids.add_block(vec3(50.0, 300.0 + far, 10.0), vec3(20.0, 10.0, 20.0), 0.0);
    solids.finish();
    solids
}

#[test]
fn what_stands_by_a_run_is_its_ground_and_what_is_far_off_is_not() {
    let moves = Tuning::default().moves;
    let mut track = Track::default();
    for step in 0..=120 {
        track.add(step, &Runner::new(vec3(step as f32, 0.0, 0.0), 0.0), step == 120);
    }
    let ground = Ground::of(&track, &yard(0.0, 0.0), &moves);
    assert!(ground.is_as_it_was(&yard(0.0, 0.0), &moves));
    assert!(ground.is_as_it_was(&yard(0.0, 9.0), &moves), "a wall far off");
    assert!(!ground.is_as_it_was(&yard(0.5, 0.0), &moves), "a wall by the way");
    // Kept and read again it is the same.
    let kept: Ground = serde_json::from_str(&serde_json::to_string(&ground).unwrap()).unwrap();
    assert_eq!(kept, ground);
}

/// A run of a hundred units to the east from `from`.
fn run(from: Vec3) -> Track {
    let mut track = Track::default();
    for step in 0..=100 {
        track.add(step, &Runner::new(from + vec3(step as f32, 0.0, 0.0), 0.0), step == 100);
    }
    track
}

/// A ground of some blocks, each from one place to another, with its top at 0, and a floor under it
/// with a box on it at `x`.
fn floors(ground: &[(Vec2, Vec2)], x: f32) -> Solids {
    let mut solids = Solids::new();
    for (low, high) in ground {
        let size = *high - *low;
        solids.add_block(((*low + *high) * 0.5).at_height(-5.0), size.at_height(10.0), 0.0);
    }
    solids.add_block(vec3(0.0, 0.0, -105.0), vec3(900.0, 900.0, 10.0), 0.0);
    solids.add_block(vec3(x, 20.0, -90.0), vec3(20.0, 10.0, 20.0), 0.0);
    solids.finish();
    solids
}

#[test]
fn a_time_on_the_island_is_no_older_for_what_is_dug_under_it() {
    let moves = Tuning::default().moves;
    let whole = floors(&[(vec2(-450.0, -450.0), vec2(450.0, 450.0))], 50.0);
    // The same ground in four pieces round a hole far from the run, and in the last with one in it.
    let hole = |low: Vec2, high: Vec2| [(vec2(-450.0, -450.0), vec2(450.0, low.y)), (vec2(-450.0, high.y), vec2(450.0, 450.0)), (vec2(-450.0, low.y), vec2(low.x, high.y)), (vec2(high.x, low.y), vec2(450.0, high.y))];
    let far = floors(&hole(vec2(20.0, 203.0), vec2(61.0, 290.0)), 50.0);
    let by = floors(&hole(vec2(20.0, 20.0), vec2(61.0, 90.0)), 50.0);
    let moved = floors(&[(vec2(-450.0, -450.0), vec2(450.0, 450.0))], 51.0);
    let (over, under) = (run(vec3(0.0, 0.0, 0.0)), run(vec3(0.0, 0.0, -100.0)));
    let on = |track: &Track| Ground::of(track, &whole, &moves);
    assert!(on(&over).is_as_it_was(&far, &moves), "a hole far off");
    assert!(!on(&over).is_as_it_was(&by, &moves), "a hole by the way");
    assert!(on(&over).is_as_it_was(&moved, &moves), "a box under it");
    assert!(on(&under).is_as_it_was(&by, &moves), "a hole over it");
    assert!(!on(&under).is_as_it_was(&moved, &moves), "a box by the way down there");
    // Who goes from the one to the other is held to both.
    let mut both = run(vec3(0.0, 0.0, 0.0));
    both.add(101, &Runner::new(vec3(100.0, 0.0, -100.0), 0.0), true);
    assert!(!on(&both).is_as_it_was(&moved, &moves) && !on(&both).is_as_it_was(&by, &moves));
    let kept: Ground = serde_json::from_str(&serde_json::to_string(&on(&both)).unwrap()).unwrap();
    assert_eq!(kept, on(&both));
}
