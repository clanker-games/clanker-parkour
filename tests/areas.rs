//! The areas round the street: that what is meant to be climbed is, by presses
//! alone, that nowhere holds a runner who wants to leave, that the easy, the hard
//! and the wild lines are as hard as they say, and that nothing trips a run.

use engine::prelude::*;
use parkour::areas::{Area, By, EASY, HARD, Level, Trick, WAYS};
use parkour::runner::{Mode, Moves, Runner, Want};
use parkour::town::town;
use parkour::{Start, Tuning};

mod explore;
use explore::{does, explore, explore_over, share};

/// The moves with a run of `part` of the full speed, and no sprint.
fn moves(part: f32) -> Moves {
    let mut moves = Tuning::default().moves;
    moves.run_speed *= part;
    moves.sprint_speed = moves.run_speed;
    moves
}

/// The moves with a sprint of `part` of its full speed.
fn sprint(part: f32) -> Moves {
    let mut moves = Tuning::default().moves;
    moves.sprint_speed *= part;
    moves.run_speed = moves.run_speed.min(moves.sprint_speed);
    moves
}

fn start_of(area: Area) -> Start {
    Start::ALL.into_iter().map(|(_, start)| start).find(|start| start.area() == Some(area)).expect("each has one")
}

/// How far round its middle an area is gone over. The arm of the crane goes on over
/// the next one.
fn half(area: Area) -> Vec2 {
    vec2(215.0, if area == Area::Site { 236.0 } else { 200.0 })
}

/// Everything in an area is reached from its start and left again: all of it at a
/// full run, and what is easy at a run that is a quarter slower.
fn all_of(area: Area) {
    all_by(area, &moves(1.0));
}

fn all_by(area: Area, moves: &Moves) {
    let half = half(area);
    let from = start_of(area).slot(0).0;
    let marks = || town().marks.iter().filter(|mark| mark.area == area);
    assert!(marks().count() >= 4);
    let found = explore(town(), moves, from, area.at(), half);
    for mark in marks() {
        assert!(found.reached(mark.at), "{area:?}: no one gets to {}", mark.name);
    }
    assert_eq!(found.stuck, [], "{area:?}: held by nothing they can let go of");
    assert_eq!(found.no_way_back(area.at(), half), [], "{area:?}: no way back to the start");
}

macro_rules! areas {
    ($($name:ident $area:ident)*) => {$(
        #[test]
        fn $name() {
            all_of(Area::$area);
        }
    )*};
}

areas! {
    all_of_the_hill_is_climbed_and_left Hill
    all_of_the_medina_is_climbed_and_left Medina
    all_of_the_roofs_are_climbed_and_left Roofs
    all_of_the_site_is_climbed_and_left Site
    all_of_the_harbor_is_climbed_and_left Harbor
    all_of_the_concrete_is_climbed_and_left Concrete
    all_of_the_park_is_climbed_and_left Park
    all_of_the_cliffs_are_climbed_and_left Cliffs
    all_of_the_wood_is_climbed_and_left Wood
    all_of_the_canyon_is_climbed_and_left Canyon
}

#[test]
#[ignore = "as long as all the areas again: cargo test --release --test areas -- --ignored"]
fn what_is_easy_is_reached_at_three_quarters_of_the_run() {
    for area in Area::ALL {
        let found = explore(town(), &moves(EASY), start_of(area).slot(0).0, area.at(), half(area));
        for mark in town().marks.iter().filter(|mark| mark.area == area && mark.level == Level::Easy) {
            assert!(found.reached(mark.at), "{area:?}: {} is not easy", mark.name);
        }
    }
}

macro_rules! sprints {
    ($($name:ident $area:ident)*) => {$(
        #[test]
        #[ignore = "twice as long as all the areas: cargo test --release --test areas -- --ignored"]
        fn $name() {
            all_by(Area::$area, &sprint(1.0));
        }
    )*};
}

// One who sprints gets to more places, and is held by none and gets back from all.
sprints! {
    a_sprint_leaves_no_one_stuck_on_the_hill Hill
    a_sprint_leaves_no_one_stuck_in_the_medina Medina
    a_sprint_leaves_no_one_stuck_on_the_roofs Roofs
    a_sprint_leaves_no_one_stuck_at_the_site Site
    a_sprint_leaves_no_one_stuck_at_the_harbor Harbor
    a_sprint_leaves_no_one_stuck_in_the_concrete Concrete
    a_sprint_leaves_no_one_stuck_in_the_park Park
    a_sprint_leaves_no_one_stuck_on_the_cliffs Cliffs
    a_sprint_leaves_no_one_stuck_in_the_wood Wood
    a_sprint_leaves_no_one_stuck_in_the_canyon Canyon
}

#[test]
fn every_line_and_trick_is_made_at_a_sprint_as_well() {
    // From further back, where there is room, as one takes a run at it.
    let (town, fast) = (town(), sprint(1.0));
    let back = |from: Vec3, to: Vec3, far: f32| from - ((to - from).ground().normalized() * far).at_height(0.0);
    for line in &town.lines {
        let made = [0.0, 8.0, 16.0, 24.0].map(|far| share(town, &fast, back(line.from, line.to, far), line.to, false));
        assert!(made.iter().any(|made| *made > 0.5), "{:?}, {}: {made:?}", line.area, line.name);
    }
    for trick in &town.tricks {
        let made = [0.0, 8.0, 16.0, 24.0].map(|far| does(town, &fast, &Trick { from: back(trick.from, trick.to, far), ..*trick }));
        assert!(made.iter().any(|made| *made > 0.7), "{:?}, {}: {made:?}", trick.area, trick.name);
    }
}

#[test]
fn easy_hard_and_wild_lines_are_what_they_say() {
    let (full, hard, easy) = (moves(1.0), moves(HARD), moves(EASY));
    for area in Area::ALL {
        for level in [Level::Easy, Level::Hard, Level::Wild] {
            assert!(town().lines.iter().any(|line| line.area == area && line.level == level), "{area:?} has no {level:?} line");
        }
    }
    for line in &town().lines {
        // By a jump alone, and with jump held, which puts feet on any wall there is.
        for holds in [false, true] {
            let of = |moves| share(town(), moves, line.from, line.to, holds);
            let said = format!("{:?}, {}, holds {holds}: {} {} {}", line.area, line.name, of(&full), of(&hard), of(&easy));
            // Easy is made at an easy run, hard is not, and wild wants all there is.
            match line.level {
                Level::Easy => assert!(of(&easy) > 0.7, "{said}"),
                Level::Hard => assert!(of(&full) > 0.5 && of(&easy) < 0.35, "{said}"),
                Level::Wild => assert!(of(&full) > 0.5 && of(&hard) < 0.2 && of(&easy) == 0.0, "{said}"),
            }
        }
    }
}

#[test]
fn tricks_are_done_by_their_own_move_and_by_no_jump() {
    let (full, hard, easy) = (moves(1.0), moves(HARD), moves(EASY));
    let town = town();
    for area in Area::ALL {
        assert!(town.tricks.iter().any(|trick| trick.area == area), "{area:?} has none");
    }
    for by in [By::Vault, By::Off, By::Along, By::Up, By::Swing, By::Under, By::Dive, By::Bar] {
        assert!(town.tricks.iter().any(|trick| trick.by == by), "there is none by {by:?}");
    }
    for trick in &town.tricks {
        let of = |moves| does(town, moves, trick);
        let said = format!("{:?}, {}: {} {} {}", trick.area, trick.name, of(&full), of(&hard), of(&easy));
        match trick.level {
            Level::Easy => assert!(of(&full) > 0.7 && of(&easy) > 0.5, "{said}"),
            Level::Hard => assert!(of(&full) > 0.5 && of(&easy) < 0.35, "{said}"),
            Level::Wild => assert!(of(&full) > 0.5 && of(&hard) < 0.2 && of(&easy) == 0.0, "{said}"),
        }
        let jumped = share(town, &full, trick.from, trick.to, false);
        assert!(jumped < 0.2, "{:?}, {}: a jump alone makes it {jumped}", trick.area, trick.name);
    }
}

#[test]
fn the_foot_of_the_leaning_wall_holds_no_one() {
    // One who lands there would have the body in the wall, were they not put beside it.
    let trick = town().tricks.iter().find(|trick| trick.name == "the leaning wall, high side").expect("it is there");
    let (moves, way) = (moves(1.0), (trick.to - trick.from).ground().normalized());
    for wait in 0..30 {
        let mut runner = Runner::new(trick.from, way.angle());
        let (mut did, mut air, mut longest) = (Vec::new(), 0, 0);
        for step in 0..160 {
            // A tap, which is a jump at the wall and no run up it.
            let want = Want { go: way, jump: (wait..wait + 3).contains(&step), drop: false, sprint: false };
            runner.step(town().place(), &moves, want, &mut did);
            air = if runner.mode == Mode::Air { air + 1 } else { 0 };
            longest = longest.max(air);
        }
        assert!(longest < 48, "a jump at step {wait} is in the air for {longest}: {did:?}");
    }
}

#[test]
fn the_ways_over_between_areas_never_touch_the_ground() {
    let mark = |name: &str| town().marks.iter().find(|mark| mark.name == name).unwrap_or_else(|| panic!("no mark {name}")).at;
    for way in WAYS {
        let (from, to) = (mark(way.from), mark(way.to));
        let middle = (from.ground() + to.ground()) * 0.5;
        let floor = town().solids.floor(from + vec3(0.0, 0.0, 2.0), 6.0).expect("a mark is on something").at;
        let found = explore_over(town(), &moves(1.0), floor, middle, vec2(230.0, 230.0), 15.0, Some(to));
        assert!(found.reached(to), "{}: {} places, and not to {}", way.name, found.places.len(), way.to);
    }
}

#[test]
fn a_run_over_the_open_ground_of_the_island_is_never_tripped() {
    // What is too high to step on and too low to see is the worst thing in a game
    // of running: wherever feet go on the ground, what stands there is under the
    // step or well over it.
    let solids = &town().solids;
    let mut low = Vec::new();
    for i in -130..130 {
        for j in -90..90 {
            let at = vec2(i as f32 * 6.3, j as f32 * 6.3);
            // The street has its own, and the causeway goes up in steps of a foot.
            let causeway = at.x < -400.0 && at.y > 400.0;
            if causeway || (at.x.abs() < 380.0 && at.y.abs() < 210.0) || solids.ray(at.at_height(300.0), at.at_height(3.3)).is_none() {
                continue;
            }
            let Some(hit) = solids.ray(at.at_height(5.9), at.at_height(0.4)) else {
                continue;
            };
            // Flat on top, and nothing to walk up it by.
            if hit.normal.z > 0.95 && hit.at.z > 3.3 {
                let sides = [vec2(7.0, 0.0), vec2(-7.0, 0.0), vec2(0.0, 7.0), vec2(0.0, -7.0)];
                let ramp = sides.into_iter().any(|off| {
                    solids.floor((at + off).at_height(hit.at.z + 3.0), 6.0).is_some_and(|f| f.at.z > 0.5 && (f.at.z - hit.at.z).abs() > 0.2)
                });
                if !ramp {
                    low.push(hit.at);
                }
            }
        }
    }
    assert_eq!(low, [], "too high to step on and too low to jump");
}

#[test]
fn one_who_falls_between_rocks_comes_out_by_themselves() {
    // Down onto every part of the wood and the gorge, and with nothing pressed.
    let place = town().place();
    let moves = moves(1.0);
    for area in [Area::Wood, Area::Canyon, Area::Cliffs] {
        for i in -24..=24 {
            for j in -24..=24 {
                let at = area.at() + vec2(i as f32, j as f32) * 7.7;
                let mut runner = Runner::new(at.at_height(130.0), 0.0);
                runner.mode = Mode::Air;
                let mut did = Vec::new();
                // Such a fall is a hard one: down, and up again.
                for _ in 0..900 {
                    runner.step(place, &moves, Want { drop: true, ..Want::default() }, &mut did);
                    if runner.mode == Mode::Ground || runner.pos.z < -60.0 {
                        break;
                    }
                }
                assert!(runner.mode == Mode::Ground || runner.pos.z < -60.0, "{area:?}: held at {:?}", runner.pos);
            }
        }
    }
}

#[test]
fn everyone_starts_on_the_ground_of_the_area_they_ask_for() {
    for area in Area::ALL {
        for seat in 0..parkour::SEATS {
            let (at, _) = start_of(area).slot(seat);
            assert!(town().solids.fits(&parkour::runner::RUNNER.body, at), "{area:?}, seat {seat}: no room at {at:?}");
            assert_eq!(Area::of(at.ground()), Some(area));
        }
    }
}
