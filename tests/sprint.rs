//! The sprint: faster than the run while its button is held on the ground, kept by every
//! move that comes after it, and the buttons it and drop begin on.

use engine::prelude::*;
use parkour::runner::{Did, Mode, Runner, Want};
use parkour::{DROP, SPRINT, Start, Tuning, World, drop_action};

mod yard;
use yard::{NORTH, Yard, go, stands};

fn fast(way: Vec2) -> Want {
    Want { sprint: true, ..go(way) }
}

fn speed(runner: &Runner) -> f32 {
    runner.vel.ground().length()
}

/// One who goes north at a full sprint, from `south` of the middle.
fn sprinting(yard: &Yard, south: f32) -> Runner {
    let mut runner = stands(vec3(0.0, south, 0.0), NORTH);
    while speed(&runner) < yard.moves.sprint_speed - 0.01 {
        yard.step(&mut runner, fast(NORTH));
    }
    runner
}

#[test]
fn sprint_held_is_faster_than_the_run_and_let_go_it_is_the_run_again() {
    let yard = Yard::of(&[]);
    let (run, sprint) = (yard.moves.run_speed, yard.moves.sprint_speed);
    assert!(sprint > run * 1.25, "a sprint is seen and felt to be one");
    let mut runner = stands(vec3(0.0, 300.0, 0.0), NORTH);
    let mut other = runner.clone();
    yard.hold(&mut runner, go(NORTH), 90);
    yard.hold(&mut other, fast(NORTH), 90);
    assert_eq!((speed(&runner), speed(&other)), (run, sprint));
    // It takes well under a second to get there, and less than one to lose it.
    let steps = (1..90).find(|_| {
        yard.step(&mut runner, fast(NORTH));
        speed(&runner) >= sprint - 0.01
    });
    assert!(steps.is_some_and(|steps| (8..40).contains(&steps)), "{steps:?}");
    let steps = (1..90).find(|_| {
        yard.step(&mut runner, go(NORTH));
        speed(&runner) <= run + 0.01
    });
    assert!(steps.is_some_and(|steps| (8..50).contains(&steps)), "{steps:?}");
    // With no way to go it is nothing.
    yard.hold(&mut runner, Want { sprint: true, ..Want::default() }, 60);
    assert_eq!(speed(&runner), 0.0);
}

#[test]
fn no_one_gathers_speed_in_the_air() {
    let yard = Yard::of(&[]);
    let mut runner = stands(vec3(0.0, 200.0, 0.0), NORTH);
    yard.hold(&mut runner, go(NORTH), 40);
    yard.step(&mut runner, Want { jump: true, ..go(NORTH) });
    while runner.mode == Mode::Air {
        yard.step(&mut runner, fast(NORTH));
        assert!(speed(&runner) < yard.moves.run_speed + 1.1, "{}", speed(&runner));
    }
}

#[test]
fn a_turn_right_round_takes_a_sprint_back_through_a_stop() {
    let yard = Yard::of(&[]);
    let mut runner = sprinting(&yard, 200.0);
    let mut least = f32::INFINITY;
    for _ in 0..90 {
        yard.step(&mut runner, fast(-NORTH));
        least = least.min(speed(&runner));
    }
    assert!(least < 4.0 && speed(&runner) == yard.moves.sprint_speed);
}

#[test]
fn a_jump_off_a_sprint_goes_as_much_further_as_it_is_faster() {
    let far = |sprint: bool| {
        let yard = Yard::of(&[]);
        let mut runner = stands(vec3(0.0, 300.0, 0.0), NORTH);
        let want = Want { sprint, ..go(NORTH) };
        yard.hold(&mut runner, want, 90);
        yard.step(&mut runner, Want { jump: true, ..want });
        let from = runner.pos.y;
        while runner.mode == Mode::Air {
            yard.step(&mut runner, want);
        }
        from - runner.pos.y
    };
    let (run, sprint) = (far(false), far(true));
    println!("from where feet leave to where they land: {run} at a run, {sprint} at a sprint");
    let moves = Tuning::default().moves;
    assert!((sprint / run - moves.sprint_speed / moves.run_speed).abs() < 0.03, "{run} and {sprint}");
}

#[test]
fn what_comes_after_a_sprint_has_its_speed() {
    // Over a low wall, with no press.
    let yard = Yard::of(&[(vec2(0.0, 0.0), vec3(60.0, 3.0, 8.0))]);
    let sprint = yard.moves.sprint_speed;
    let mut runner = sprinting(&yard, 80.0);
    let mut did = Vec::new();
    while runner.pos.y > -20.0 {
        did.extend(yard.step(&mut runner, fast(NORTH)));
        assert!(speed(&runner) > sprint - 1.0, "{:?} at {}", runner.mode, speed(&runner));
    }
    assert!(did.contains(&Did::Vaulted), "{did:?}");

    // Along a wall, for further than at a run.
    let yard = Yard::of(&[(vec2(-13.0, -100.0), vec3(20.0, 400.0, 60.0))]);
    let far = |fastest: bool| {
        let mut runner = stands(vec3(2.0, 60.0, 0.0), NORTH);
        let want = Want { sprint: fastest, go: vec2(-0.15, -1.0).normalized(), ..Want::default() };
        yard.hold(&mut runner, Want { go: NORTH, ..want }, 50);
        let mut on: Option<(f32, f32)> = None;
        for _ in 0..120 {
            yard.step(&mut runner, Want { jump: true, ..want });
            if matches!(runner.mode, Mode::Wall { .. }) {
                assert!(speed(&runner) > if fastest { sprint } else { 50.0 } - 2.0);
                on = Some((on.map_or(runner.pos.y, |on| on.0), runner.pos.y));
            }
        }
        on.map(|(from, to)| from - to).expect("feet were on the wall")
    };
    let (run, fastest) = (far(false), far(true));
    assert!(fastest > run * 1.2, "{run} and {fastest}");

    // Down into a slide.
    let yard = Yard::of(&[]);
    let slides = |mut runner: Runner| {
        let from = runner.pos.y;
        yard.step(&mut runner, Want { drop: true, ..fast(NORTH) });
        assert!(matches!(runner.mode, Mode::Slide { .. }) && speed(&runner) > yard.moves.run_speed - 1.0);
        while matches!(runner.mode, Mode::Slide { .. }) {
            yard.step(&mut runner, Want { drop: true, ..fast(NORTH) });
        }
        from - runner.pos.y
    };
    let mut runs = stands(vec3(0.0, 200.0, 0.0), NORTH);
    yard.hold(&mut runs, go(NORTH), 60);
    let (run, fastest) = (slides(runs), slides(sprinting(&yard, 200.0)));
    println!("a slide goes {run} from a run and {fastest} from a sprint");
    assert!(fastest > run * 1.5);

    // Out of a roll.
    let mut runner = sprinting(&yard, 200.0);
    (runner.pos.z, runner.mode) = (90.0, Mode::Air);
    let mut did = Vec::new();
    for _ in 0..140 {
        let time = runner.vel.z.abs().max(1.0);
        let press = runner.mode == Mode::Air && runner.pos.z < time * 0.15;
        did.extend(yard.step(&mut runner, Want { drop: press, ..fast(NORTH) }));
        assert!(speed(&runner) > sprint - 1.0, "{:?} at {}", runner.mode, speed(&runner));
    }
    assert!(did.contains(&Did::Rolled), "{did:?}");
}

#[test]
fn hands_catch_at_a_sprint_too() {
    // A wall 3 m high, from many distances and at angles.
    let yard = Yard::of(&[(vec2(0.0, -10.0), vec3(200.0, 20.0, 24.0))]);
    for off in 0..24 {
        for turn in [-0.6, -0.3, 0.0, 0.3, 0.6] {
            let mut runner = sprinting(&yard, 160.0 + off as f32 * 0.7);
            let way = Vec2::from_angle(NORTH.angle() + turn);
            let mut held = false;
            for _ in 0..200 {
                let near = runner.pos.y < 14.0 && runner.mode == Mode::Ground;
                let toward = if runner.pos.y < 60.0 { way } else { NORTH };
                yard.step(&mut runner, Want { jump: near, ..fast(toward) });
                held |= matches!(runner.mode, Mode::Hang { .. } | Mode::Way { .. });
            }
            assert!(held && runner.pos.z > 23.0, "off {off}, turned {turn}: {:?} at {:?}", runner.mode, runner.pos);
        }
    }
}

#[test]
fn no_one_goes_through_a_thin_wall_at_a_sprint() {
    let yard = Yard::of(&[(vec2(0.0, 0.0), vec3(200.0, 0.8, 60.0))]);
    for off in 0..20 {
        for turn in [0.0, 0.4, 0.9] {
            let mut runner = sprinting(&yard, 90.0 + off as f32 * 0.17);
            for _ in 0..90 {
                yard.step(&mut runner, fast(Vec2::from_angle(NORTH.angle() + turn)));
                assert!(runner.pos.y > 0.0);
            }
        }
    }
}

#[test]
fn shift_sprints_and_control_drops_but_not_in_a_browser() {
    let keys = |action: &Action| action.binds().collect::<Vec<_>>();
    let of = |name: &str| World::ACTIONS.iter().find(|action| action.name == name).expect("it is there");
    assert_eq!(keys(of("drop")), [Bind::Ctrl, Bind::C, Bind::PadEast]);
    assert_eq!(keys(of("sprint")), [Bind::Shift, Bind::PadRT]);
    // Ctrl and W shuts a page.
    assert_eq!(keys(&drop_action(true)), [Bind::C, Bind::PadEast]);
    // A replay has them by their place.
    assert_eq!((DROP.bit(), SPRINT.bit()), (1, 8));
}

#[test]
fn the_view_widens_with_a_sprint_and_comes_back() {
    let script = Script::parse_for::<World>("up:60 up+sprint:90 up:90").expect("a valid script");
    let mut world = World::new(1, Tuning { start: Start::Street, ..Tuning::default() });
    let mut rush = Vec::new();
    for frame in 0..script.len() {
        world.step(&script.input_at(frame), &mut Vec::new());
        rush.push(world.seat(0).expect("a player").runner.rush);
    }
    assert!(rush[59] == 0.0 && rush[149] > 0.95 && rush[239] < 0.1, "{} {} {}", rush[59], rush[149], rush[239]);
    // Never by a jerk.
    assert!(rush.windows(2).all(|pair| (pair[1] - pair[0]).abs() < 0.08));
}
