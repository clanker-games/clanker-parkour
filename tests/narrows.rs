//! The lanes to go from wall to wall in beside the garage: that they are gone through by hands
//! that kick a little early or late and turn the stick a little too much or too little, how many
//! walls that takes, and that who falls gets out and has another go.

use engine::prelude::*;
use parkour::Tuning;
use parkour::areas::{Area, By, Trick};
use parkour::runner::{Did, Mode, Moves, Runner, Want};
use parkour::town::town;

fn lanes() -> impl Iterator<Item = &'static Trick> {
    town().tricks.iter().filter(|trick| trick.area == Area::Garage && trick.by == By::Between)
}

fn lane(name: &str) -> &'static Trick {
    lanes().find(|lane| lane.name == name).unwrap_or_else(|| panic!("no lane {name}"))
}

/// The moves of one who never sprints.
fn run() -> Moves {
    let moves = Tuning::default().moves;
    Moves { sprint_speed: moves.run_speed, ..moves }
}

/// How one goes: whether they got to the end with no foot on anything between, the walls they were
/// on, and the most that feet were over where they set off.
struct Gone {
    there: bool,
    walls: u32,
    high: f32,
}

/// One go through a lane by hands: each kick comes some step of `steps` after feet are on the wall,
/// another each time, or by then when the wall is seen to end so many units on, with the stick turned
/// at the next wall by some part of `stick` as far as it is turned ahead.
fn hands(trick: &Trick, moves: &Moves, seed: u64, steps: (i32, i32), stick: (f32, f32)) -> Gone {
    let place = town().place();
    let mut rng = Rng::new(seed);
    let way = (trick.to - trick.from).ground().normalized();
    let mut runner = Runner::new(trick.from - way.at_height(0.0) * rng.range_f32(0.0, 6.0), way.angle());
    let right = way.perpendicular();
    // Whether there is a wall that way, so far ahead.
    let wall = |at: Vec3, into: Vec2, ahead: f32| {
        let chest = at + (way * ahead).at_height(8.0);
        place.solids.ray(chest, chest + (into * 20.0).at_height(0.0)).is_some()
    };
    // At either wall, or at the one there is.
    let either = [right, -right].map(|into| (24..100).step_by(6).find(|&far| wall(trick.from, into, far as f32)).unwrap_or(999));
    let mut into = if either[0] == either[1] && rng.chance(0.5) || either[0] < either[1] { right } else { -right };
    // Some steps before the edge, or on the ground some way into a lane that has a floor.
    let early = rng.range_f32(1.0, 9.0);
    let (mut on, mut wait, mut turn) = (0, rng.range_i32(steps.0, steps.1), rng.range_f32(stick.0, stick.1));
    let mut before = 6.0;
    let mut gone = Gone { there: false, walls: 0, high: 0.0 };
    let (mut air, mut did) = (false, Vec::new());
    for step in 0..900 {
        let left = (trick.to - runner.pos).ground().dot(way);
        let mut want = Want { go: way, jump: false, drop: false, sprint: true };
        match runner.mode {
            Mode::Ground if air => {
                gone.there = left < 40.0 && (runner.pos.z - trick.to.z).abs() < 1.0;
                return gone;
            }
            Mode::Ground => {
                let ahead = (runner.pos.ground() + way * early).at_height(runner.pos.z + 1.0);
                want.jump = step > 44 || place.solids.floor(ahead, 3.4).is_none();
            }
            Mode::Air => {
                air = true;
                want.jump = true;
                want.go = if left > 24.0 { (way + into * if wall(runner.pos, into, 14.0) { turn } else { turn * 0.2 }).normalized() } else { way };
            }
            Mode::Wall { out, .. } => {
                on += 1;
                into = out;
                // Let go of the button a little before it is pressed anew.
                let ends = !wall(runner.pos, -out, before);
                want.jump = on >= wait || on < 3 || ends && on > 5;
                before = if on == 1 { rng.range_f32(1.0, 12.0) } else { before };
            }
            // Hands on the edge of what it leads up to, and up.
            Mode::Hang { .. } => want.jump = !runner.held_jump,
            Mode::Way { .. } | Mode::Vault { .. } => {}
            _ => return gone,
        }
        did.clear();
        runner.step(place, moves, want, &mut did);
        gone.high = gone.high.max(runner.pos.z - trick.from.z);
        if did.contains(&Did::WallRan { up: false }) {
            gone.walls += 1;
            (on, wait, turn) = (0, rng.range_i32(steps.0, steps.1), rng.range_f32(stick.0, stick.1));
        }
    }
    gone
}

/// How many of a hundred goes get there, and the walls it took, the least and the most.
fn of_hundred(trick: &Trick, moves: &Moves, steps: (i32, i32), stick: (f32, f32)) -> (u32, u32, u32) {
    let goes: Vec<Gone> = (0..100).map(|seed| hands(trick, moves, seed, steps, stick)).collect();
    let there = || goes.iter().filter(|gone| gone.there);
    let walls = || there().map(|gone| gone.walls);
    (there().count() as u32, walls().min().unwrap_or(0), walls().max().unwrap_or(0))
}

#[test]
fn hands_that_are_early_or_late_get_through_the_lanes() {
    for (pace, moves) in [("at a run", run()), ("at a sprint", Tuning::default().moves)] {
        for trick in lanes().filter(|trick| trick.name != "the panels in the sea") {
            // As the owner kicked: 15 to 20 steps on each wall. Then anywhere from a tap to nearly all
            // that a wall holds, with the stick hardly turned or all of it.
            let good = of_hundred(trick, &moves, (12, 24), (0.5, 1.0));
            let any = of_hundred(trick, &moves, (6, 36), (0.35, 1.4));
            println!("{pace}, {}: {good:?} of 100, and {any:?} with any kick", trick.name);
            assert!(good.0 >= 97 && any.0 >= 90 && good.1 >= 3, "{pace}, {}: {good:?}, {any:?}", trick.name);
        }
    }
}

#[test]
fn a_kick_gets_no_one_over_a_wall_or_past_a_landing() {
    // What the walls' height and what is behind a landing go by.
    let moves = Tuning::default().moves;
    let high = lanes().flat_map(|trick| (0..60).map(move |seed| (trick, seed))).map(|(trick, seed)| hands(trick, &moves, seed, (6, 36), (0.35, 1.4)).high);
    let high = high.fold(0.0, f32::max);
    println!("feet get {high:.1} over where they set off");
    assert!((22.0..28.0).contains(&high), "{high}");
}

#[test]
fn the_panels_want_a_sprint_and_a_light_hand() {
    let trick = lane("the panels in the sea");
    let sprint = Tuning::default().moves;
    let light = |moves: &Moves| of_hundred(trick, moves, (9, 13), (0.2, 0.5)).0;
    let (well, any) = (light(&sprint), of_hundred(trick, &sprint, (6, 36), (0.35, 1.4)).0);
    println!("{well} of 100 with a light hand, and {any} with any kick");
    assert!(light(&run()) == 0 && well > 40 && any < 10, "{well}, {any}");
}

#[test]
fn who_falls_off_a_wall_is_back_where_they_set_off_in_seconds() {
    let place = town().place();
    let moves = Tuning::default().moves;
    // The long lane has a floor, and there is no more to it than to turn round.
    for trick in lanes().filter(|trick| trick.name != "the long lane") {
        let way = (trick.to - trick.from).ground().normalized();
        let mut longest = 0;
        for share in 2..=8 {
            let at = trick.from + (trick.to - trick.from) * (share as f32 / 10.0);
            let floor = place.solids.floor(at.ground().at_height(trick.from.z + 1.0), 40.0).expect("something under it").at;
            if floor.z > trick.from.z - 1.0 {
                continue;
            }
            let mut runner = Runner::new(floor, way.angle());
            let mut steps = 0;
            while (runner.pos.z - trick.from.z).abs() > 1.0 || runner.mode != Mode::Ground {
                let back = (trick.from - runner.pos).ground().normalized();
                // A press at the wall under where they set off, and one more for hands on its edge.
                let near = place.solids.ray(runner.pos + vec3(0.0, 0.0, 8.0), runner.pos + (back * 9.0).at_height(8.0)).is_some();
                let hangs = matches!(runner.mode, Mode::Hang { .. });
                let want = Want { go: back, jump: (near || hangs) && steps % 12 < 4, drop: false, sprint: true };
                runner.step(place, &moves, want, &mut Vec::new());
                steps += 1;
                assert!(steps < 480, "{}: still at {:?} from {floor:?}", trick.name, runner.pos);
            }
            longest = longest.max(steps);
        }
        println!("{}: back in {:.1} s at the most", trick.name, longest as f32 / 60.0);
        assert!(longest > 0, "{}: nowhere to fall", trick.name);
    }
}
