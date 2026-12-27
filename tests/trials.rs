//! The rules of the island's own races: that no one who runs along the ground, round what the
//! line goes over, is as fast as who runs the line, that the line itself goes by its flags and
//! keeps off the ground where that is out of bounds, and that no jump from below passes a flag.

use engine::prelude::*;
use parkour::Tuning;
use parkour::areas::{Flow, Level, is_ground};
use parkour::race::{MIDDLES, Rules, Trial, is_by, is_there, trials};
use parkour::runner::{Mode, Moves, RUNNER, Runner};
use parkour::town::town;

#[path = "explore/afoot.rs"]
mod afoot;
#[allow(dead_code)]
mod explore;

use afoot::{Climbs, fastest};

/// The line of a race from its mark, as it is run: the runner at each step, as far as the second
/// flag.
fn line(trial: &Trial, moves: &Moves) -> Vec<Runner> {
    let flow = town().flows.iter().find(|flow| flow.name == trial.name).expect("its line");
    let flown = explore::flows::fly(town(), moves, &Flow { from: trial.start.at, ..flow.clone() });
    assert_eq!(flown.ended, None, "{}", trial.title);
    let mut runner = Runner::new(trial.start.at, trial.start.heading);
    let mut been = vec![false; trial.rules.by.len()];
    let mut all = Vec::new();
    for want in flown.held {
        runner.step(town().place(), moves, want, &mut Vec::new());
        all.push(runner.clone());
        for (been, flag) in been.iter_mut().zip(&trial.rules.by) {
            *been |= is_by(runner.pos, *flag);
        }
        if been.iter().all(|been| *been) && is_there(runner.pos, trial.finish) {
            return all;
        }
    }
    panic!("{}: {been:?} of its flags gone by, and at {:?} in the end, not {:?}", trial.title, runner.pos, trial.finish);
}

#[test]
fn every_line_goes_by_its_flags_and_keeps_off_the_ground_where_it_has_to() {
    let moves = Tuning::default().moves;
    let runs = Moves { sprint_speed: moves.run_speed, ..moves.clone() };
    let mut forbid = 0;
    for trial in trials() {
        let count = trial.rules.by.len();
        assert!((1..=2.min(MIDDLES)).contains(&count), "{} has {count} middle flags", trial.title);
        // An easy one at a run too.
        for moves in [&moves, &runs].into_iter().take(1 + usize::from(trial.level == Level::Easy)) {
            let run = line(trial, moves);
            if !trial.rules.no_ground {
                continue;
            }
            // From the first step on, so that no one has to know when it begins.
            assert!(Rules::is_up(trial.start.at, 0), "{} begins on the ground", trial.title);
            let mut been = 0;
            for (step, runner) in run.iter().enumerate() {
                been |= u32::from(is_by(runner.pos, trial.rules.by[0]));
                let down = !matches!(runner.mode, Mode::Air | Mode::Hang { .. } | Mode::Swing { .. } | Mode::Way { .. } | Mode::Vault { .. } | Mode::Wall { .. });
                let over = step + 1 == run.len();
                assert!(over || !(Rules::is_up(trial.start.at, been) && down && is_ground(runner.pos)), "{} is on the ground at {:?}", trial.title, runner.pos);
            }
        }
        forbid += usize::from(trial.rules.no_ground);
    }
    // A few, and not the rule of the island.
    assert!((3..=6).contains(&forbid), "{forbid}");
}

/// The races at the garage. The line of one is itself a run on foot, up a ramp: who leaves it
/// climbs, and does not run along the ground. That of the other goes up a stair of walls, all of
/// which can be climbed: a search of every way up them takes some minutes.
const RAMP: &str = "Up the garage";
const STAIR: &str = "Wall to wall";

/// Holds a race to it that nothing along the ground takes less than a part of its line's time.
fn is_not_beaten(trial: &Trial, part: f32) {
    let moves = &Tuning::default().moves;
    let steps = line(trial, moves).len() as u32;
    let most = (steps as f32 * part) as u32;
    let way = fastest(town(), moves, (trial.start.at, &trial.rules, trial.finish), most, Some(&mut Climbs::default()));
    assert!(way.is_none(), "{}: {} steps along the ground, and {steps} by its line", trial.title, way.map_or(0, |way| way.steps));
    println!("{}: {steps} steps, and none in {most} along the ground", trial.title);
}

#[test]
fn no_one_beats_a_line_along_the_ground() {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let held: Vec<&Trial> = trials().iter().filter(|trial| ![RAMP, STAIR].contains(&trial.title)).collect();
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                while let Some(trial) = held.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                    // And a twentieth more, for one who does nothing wrong.
                    is_not_beaten(trial, 1.05);
                }
            });
        }
    });
}

#[test]
fn the_stair_of_walls_is_not_gone_up_on_foot() {
    let (trial, moves) = (trials().iter().find(|trial| trial.title == STAIR).expect("a race"), &Tuning::default().moves);
    let most = line(trial, moves).len() as u32 * 3 / 2;
    assert!(fastest(town(), moves, (trial.start.at, &trial.rules, trial.finish), most, None).is_none());
}

#[test]
#[ignore = "takes some minutes: after a change to the garage, its walls or the moves"]
fn no_climb_beats_the_line_up_the_stair_of_walls() {
    is_not_beaten(trials().iter().find(|trial| trial.title == STAIR).expect("a race"), 1.0);
}

#[test]
fn the_search_finds_what_two_flags_alone_let_by() {
    // So that finding no way along the ground says something: without its rules each of these is
    // beaten by a good part.
    let moves = &Tuning::default().moves;
    for title in ["Boxes and boat", "Building site", "Red trail"] {
        let trial = trials().iter().find(|trial| trial.title == title).expect("a race");
        let steps = line(trial, moves).len() as u32;
        let way = fastest(town(), moves, (trial.start.at, &Rules::default(), trial.finish), steps, Some(&mut Climbs::default()));
        let way = way.unwrap_or_else(|| panic!("{title}: no way along the ground"));
        println!("{title}: {} steps along the ground, and {steps} by its line", way.steps);
        assert!(way.steps * 10 < steps * 8, "{title}: {} and {steps}", way.steps);
    }
}

#[test]
fn every_flag_stands_where_one_can_stand_and_a_raised_one_is_not_passed_from_below() {
    let (solids, jump) = (&town().solids, Tuning::default().moves.jump_height);
    for trial in trials() {
        for flag in &trial.rules.by {
            assert!(solids.fits(&RUNNER.body, *flag) && solids.floor(*flag + vec3(0.0, 0.0, 1.0), 2.0).is_some(), "{}: {flag:?}", trial.title);
            if flag.z > jump + 4.0 {
                assert!(!is_by(flag.ground().at_height(jump), *flag), "{}: {flag:?}", trial.title);
            }
        }
    }
}
