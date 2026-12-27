//! The areas round the street: that what is meant to be climbed is, by presses
//! alone, that nowhere holds a runner who wants to leave, that the easy, the hard
//! and the wild lines are as hard as they say, and that nothing trips a run.

use engine::prelude::*;
use parkour::areas::{Area, By, EASY, HARD, Level, Trick, WAYS};
use parkour::runner::{Mode, Moves, Runner, Want};
use parkour::town::town;
use parkour::{Start, Tuning};

mod explore;
use explore::flows::fly;
use explore::{does, explore, explore_over, share, window};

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

/// The areas and the street in the middle of them.
fn everywhere() -> impl Iterator<Item = Area> {
    Area::ALL.into_iter().chain([Area::Street])
}

fn start_of(area: Area) -> Start {
    if area == Area::Street {
        return Start::Street;
    }
    Start::ALL.into_iter().map(|(_, start)| start).find(|start| start.area() == Some(area)).expect("each has one")
}

/// How far round its middle an area is gone over. The arm of the crane goes on over
/// the next one.
fn half(area: Area) -> Vec2 {
    match area {
        // As far as the whole of the stairs up from the underground, the one way back from there.
        Area::Street => vec2(390.0, 240.0),
        Area::Site => vec2(215.0, 236.0),
        _ => vec2(215.0, 200.0),
    }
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
    all_of_the_garage_is_climbed_and_left Garage
    all_of_the_street_is_climbed_and_left Street
}

#[test]
#[ignore = "as long as all the areas again: cargo test --release --test areas -- --ignored"]
fn what_is_easy_is_reached_at_three_quarters_of_the_run() {
    for area in everywhere() {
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
    a_sprint_leaves_no_one_stuck_at_the_garage Garage
    a_sprint_leaves_no_one_stuck_on_the_street Street
}

/// How many steps long the time for the press has to be in a line of each kind, at the
/// least: a third of a second, an eighth, and a thirtieth.
const PRESS: [(Level, u32); 3] = [(Level::Easy, 15), (Level::Hard, 8), (Level::Wild, 2)];

fn press(level: Level) -> u32 {
    PRESS.into_iter().find(|(one, _)| *one == level).expect("each has one").1
}

#[test]
fn easy_lines_are_for_a_run_and_hard_and_wild_ones_want_a_sprint() {
    let (run, easy, fast) = (moves(1.0), moves(EASY), sprint(1.0));
    let town = town();
    for area in everywhere() {
        for level in [Level::Easy, Level::Hard, Level::Wild] {
            let lines = town.lines.iter().any(|line| line.area == area && line.level == level);
            let tricks = town.tricks.iter().any(|trick| trick.area == area && trick.level == level);
            assert!(lines || tricks, "{area:?} has nothing {level:?}");
        }
    }
    for line in &town.lines {
        let of = |moves, holds| window(town, moves, line.from, line.to, holds);
        let (slowly, runs, sprints) = (of(&easy, false), of(&run, false), of(&fast, false));
        let said = format!("{:?}, {}: {slowly} steps to press in at three quarters of a run, {runs} at a run, {sprints} at a sprint", line.area, line.name);
        assert!(sprints >= press(line.level), "{said}");
        match line.level {
            Level::Easy => assert!(slowly >= press(Level::Easy) && share(town, &easy, line.from, line.to, false) > 0.7, "{said}"),
            // With jump held too, which puts feet on any wall there is.
            Level::Hard => assert!(runs.max(of(&run, true)) == 0 && sprints < 20, "{said}"),
            Level::Wild => assert!(runs.max(of(&run, true)) == 0 && sprints.max(of(&fast, true)) < press(Level::Hard), "{said}"),
        }
    }
}

#[test]
fn tricks_are_done_by_their_own_move_and_by_no_jump_at_a_sprint_either() {
    let (slow, run, most, fast) = (moves(HARD), moves(1.0), sprint(HARD), sprint(1.0));
    let town = town();
    for area in everywhere() {
        // Each place has a spot to dive, one to go under a bar, and one more at the least.
        let has = |by: By| town.tricks.iter().any(|trick| trick.area == area && trick.by == by);
        assert!(has(By::Dive) && has(By::Bar), "{area:?} has no spot for one of them");
        assert!(town.tricks.iter().filter(|trick| trick.area == area).count() > 2, "{area:?} has too few");
    }
    for by in [By::Vault, By::Off, By::Along, By::Between, By::Up, By::Swing, By::Under, By::Dive, By::Bar] {
        assert!(town.tricks.iter().any(|trick| trick.by == by), "there is none by {by:?}");
    }
    for trick in &town.tricks {
        let of = |moves| does(town, moves, trick);
        let said = format!("{:?}, {}: {} at nine tenths of a run, {} at a run, {} at nine tenths of a sprint, {} at a sprint", trick.area, trick.name, of(&slow), of(&run), of(&most), of(&fast));
        assert!(of(&fast) > 0.5, "{said}");
        match trick.level {
            Level::Easy => assert!(of(&run) > 0.7 && of(&slow) > 0.5, "{said}"),
            Level::Hard => assert!(of(&run) == 0.0, "{said}"),
            Level::Wild => assert!(of(&run) == 0.0 && of(&most) < 0.2, "{said}"),
        }
        if trick.by == By::Between {
            // One wall and a kick off it is not enough.
            let along = Trick { by: By::Along, ..*trick };
            assert!(does(town, &fast, &along) == 0.0, "{:?}, {}: one wall makes it", trick.area, trick.name);
            // In a lane with a floor anyone runs through, and who does it has no foot on that.
            let half = (trick.from + trick.to) * 0.5;
            if town.solids.floor(half + vec3(0.0, 0.0, 2.0), 3.0).is_some() {
                continue;
            }
        }
        let jumped = window(town, &fast, trick.from, trick.to, false).max(window(town, &run, trick.from, trick.to, false));
        assert!(jumped == 0, "{:?}, {}: a jump alone makes it, {jumped} steps to press in", trick.area, trick.name);
    }
}

#[test]
fn flows_go_on_at_a_sprint_from_end_to_end() {
    let (run, fast) = (moves(1.0), sprint(1.0));
    let town = town();
    for area in everywhere() {
        assert!(town.flows.iter().any(|flow| flow.area == area), "{area:?} has none");
    }
    for flow in &town.flows {
        let flown = fly(town, &fast, flow);
        let far: f32 = (flow.legs.iter()).fold((0.0, flow.from), |(far, from), leg| (far + (leg.1 - from).ground().length(), leg.1)).0;
        let speed = far / (flown.steps as f32 / 60.0);
        let said = format!("{:?}, {}: {flown:?}, {speed:.0} units a second", flow.area, flow.name, flown = (flown.ended, flown.steps, flown.climbs, &flown.windows));
        assert!(flown.ended.is_none(), "{said}");
        // Hands stop one who is short of a top once at the most, or twice where it is wild,
        // and no one waits.
        assert!(flown.climbs <= 1 + u32::from(flow.level == Level::Wild) && speed > run.run_speed * 0.75, "{said}");
        let least = flown.windows.iter().flatten().min().copied().unwrap_or(99);
        assert!(least >= press(flow.level), "{said}");
        let runs = fly(town, &run, flow);
        match flow.level {
            Level::Easy => assert!(runs.ended.is_none(), "{said}, and at a run {:?}", runs.ended),
            Level::Hard | Level::Wild => assert!(runs.ended.is_some(), "{said}, and at a run as well, {} steps", runs.steps),
        }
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
        for j in -153..90 {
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
            let apart = (0..seat).map(|other| (start_of(area).slot(other).0 - at).length()).fold(f32::INFINITY, f32::min);
            assert!(apart > 6.0, "{area:?}, seat {seat}: {apart} from another");
        }
    }
}
