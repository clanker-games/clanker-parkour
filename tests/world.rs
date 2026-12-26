//! The game as the engine runs it: its assets, its frames, and that a run is the
//! same from any frame.

use std::path::Path;

use engine::assets::check_folder;
use engine::parts::check_gpu;
use engine::prelude::*;
use engine::seen;
use parkour::runner::Mode;
use parkour::{Event, Start, Tuning, View, Welcome, World};

/// Up a facade, along, round to a sill, back down and off.
const CLIMB: &str = "up:30 up+a:4 wait:50 a wait:55 a wait:55 right:20 drop:3 wait:40 left:30 down+a:4 wait:60";

fn run(start: Start, script: &str) -> Run<World> {
    let script = Script::parse_for::<World>(script).expect("a valid script");
    Run::new(1, Tuning { start, welcome: Welcome::Never, ..Tuning::default() }, script)
}

#[test]
fn the_assets_folder_is_the_asset_list_and_it_loads() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    if let Err(problems) = check_folder(&folder, World::ASSETS) {
        panic!("assets:\n{problems}");
    }
}

#[test]
fn a_climb_is_the_same_twice_and_from_any_frame() {
    let run = run(Start::Wall, CLIMB);
    check_determinism(&run).unwrap_or_else(|error| panic!("{error:?}"));
    check_restore(&run).unwrap_or_else(|error| panic!("{error:?}"));
    let mut runner = run.runner();
    runner.run_to(run.end());
    let caught = runner.events().iter().filter(|event| matches!(event.event, Event::Caught { .. })).count();
    assert!(caught >= 3, "{:?}", runner.events());
}

/// To the computer, the second of its list, a run and a jump there, and home again.
const TRAINS: &str = "down:14 right:34 wait:6 use:2 wait:30 down:2 wait:4 a:2 wait:10 up:52 up+a:4 up:30 wait:20 home:2 wait:20";

#[test]
fn a_time_at_a_training_place_is_the_same_twice_and_from_any_frame() {
    let run = run(Start::Home, TRAINS);
    check_determinism(&run).unwrap_or_else(|error| panic!("{error:?}"));
    check_restore(&run).unwrap_or_else(|error| panic!("{error:?}"));
    let mut runner = run.runner();
    let mut drawn = 0;
    for frame in (0..=run.end()).step_by(6) {
        runner.run_to(frame);
        let mut list = DrawList::new();
        runner.state().draw(&mut list);
        check_gpu::<World>(&list).unwrap_or_else(|why| panic!("frame {frame}: {why}"));
        drawn += usize::from(runner.state().seats[0].as_ref().unwrap().run.is_some());
    }
    let events: Vec<&Event> = runner.events().iter().map(|event| &event.event).collect();
    assert!(events.contains(&&Event::WentTo { seat: 0, drill: 1 }) && events.contains(&&Event::WentHome { seat: 0 }), "{events:?}");
    assert!(drawn > 10);
}

/// The street, and a run and a jump into each area.
fn areas_too() -> Vec<(Start, &'static str)> {
    let mut runs = vec![(Start::Wall, CLIMB), (Start::Street, "up:90 ledges up:30"), (Start::Roof, "drop:2 wait:60")];
    runs.extend(Start::ALL.into_iter().filter(|(_, start)| start.area().is_some()).map(|(_, start)| (start, "up:40 up+a:4 up:36")));
    runs
}

#[test]
fn the_runner_shows_from_behind_and_every_frame_is_drawn_on_the_gpu() {
    for (start, script) in areas_too() {
        let run = run(start, script);
        let mut runner = run.runner();
        for frame in (0..=run.end()).step_by(20) {
            runner.run_to(frame);
            let mut list = DrawList::new();
            runner.state().draw(&mut list);
            if let Err(why) = check_gpu::<World>(&list) {
                panic!("frame {frame}: {why}");
            }
            let seen = seen(runner.state());
            let figure = seen.tag("runner", 0).expect("the runner is drawn");
            assert!(figure.seen > 300, "{start:?} frame {frame}: {} pixels show", figure.seen);
        }
    }
}

/// What `cargo sim` and `cargo play` hold each frame to, which `check_gpu` does not: that a block
/// has a size, for one.
#[test]
fn the_first_frames_from_every_start_pass_the_engines_own_check() {
    for (name, start) in Start::ALL {
        let run = run(start, "up:20");
        let mut runner = run.runner();
        for frame in [0, 1, run.end()] {
            runner.run_to(frame);
            check_runner(&runner).unwrap_or_else(|why| panic!("{name}, frame {frame}: {why}"));
        }
    }
}

#[test]
fn the_view_changes_nothing_but_the_picture() {
    let play = |view: View| {
        let script = Script::parse_for::<World>(CLIMB).unwrap();
        let run = Run::<World>::new(1, Tuning { start: Start::Wall, view, ..Tuning::default() }, script);
        let mut runner = run.runner();
        runner.run_to(run.end());
        runner.into_state().seats[0].clone().unwrap().runner
    };
    assert_eq!(play(View::Behind), play(View::Eyes));
}

#[test]
fn from_every_start_a_runner_stands_on_something() {
    for (_, start) in Start::ALL {
        let run = run(start, "wait:30");
        let mut runner = run.runner();
        runner.run_to(run.end());
        for seat in runner.state().seats.iter().flatten() {
            assert_eq!(seat.runner.mode, Mode::Ground, "{start:?}");
        }
    }
}

/// The eye is 40 behind a runner, where friends who follow them are: one right in front of it is
/// not drawn, and all others are.
#[test]
fn a_friend_right_behind_one_does_not_hide_what_is_ahead() {
    let mut world = World::new(1, Tuning { start: Start::Underground, ..Tuning::default() });
    let own = world.seats[0].as_ref().unwrap();
    let (feet, way) = (own.runner.pos, Vec2::from_angle(own.heading));
    let mut drawn = |ahead: f32, aside: f32| {
        for (seat, other) in world.seats.iter_mut().enumerate().skip(1) {
            let at = if seat == 1 { way * ahead + way.perpendicular() * aside } else { way * 500.0 };
            let other = other.as_mut().unwrap();
            (other.here, other.runner.pos) = (true, feet + at.at_height(0.0));
        }
        let camera = world.seats[0].as_ref().unwrap().camera(&world.tuning);
        let mut d = DrawList::new();
        world.draw_scene(&camera, 0, &mut d);
        d.end_scene();
        d.commands().len()
    };
    let (all, hidden) = (drawn(60.0, 0.0), drawn(-28.0, 0.0));
    assert!(hidden < all, "{hidden} of {all}");
    assert_eq!(drawn(-26.0, 4.0), hidden);
    for (ahead, aside) in [(-28.0, 12.0), (-28.0, -12.0), (-9.0, 0.0), (10.0, 0.0), (0.0, 9.0)] {
        assert_eq!(drawn(ahead, aside), all, "{ahead}, {aside}");
    }
}
