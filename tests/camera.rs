//! What a player sees from: that no move throws the view about, that it is where the runner is
//! all the same, and that it is never in a wall.

use engine::prelude::*;
use parkour::camera::{Eye, behind, clear, head};
use parkour::figure::Joints;
use parkour::gait::Gait;
use parkour::geom::Solids;
use parkour::runner::{Mode, Place, Runner, Want};
use parkour::town::town;
use parkour::{Start, Tuning, World};

#[allow(dead_code)]
mod explore;
mod yard;
use yard::{EAST, Yard};

/// One step of a run: the runner, their eye, and the head of the figure that is drawn.
struct Seen {
    runner: Runner,
    eye: Vec3,
    figure: Vec3,
}

fn film(yard: &Yard, tuning: &Tuning, from: Vec3, steps: u32, mut wants: impl FnMut(&Runner, u32) -> Want) -> Vec<Seen> {
    let place = Place { solids: &yard.solids, ledges: &yard.ledges, wet: |_| false };
    let mut runner = Runner::new(from, 0.0);
    let mut gait = Gait::new(&runner, place);
    let mut eye = None;
    (0..steps)
        .map(|step| {
            let want = wants(&runner, step);
            yard.step(&mut runner, want);
            gait.step(&runner, place);
            let now = Eye::step(eye, &runner, place, tuning);
            eye = Some(now);
            let joints = Joints::of(&gait.shown, &gait.frame(&runner));
            Seen { runner: runner.clone(), eye: now.at, figure: joints.neck + joints.crown * 1.6 }
        })
        .collect()
}

/// A low thing over the way east, its near face at x = 0.
fn low(high: f32, deep: f32) -> Yard {
    Yard::of(&[(vec2(deep / 2.0, 0.0), vec3(deep, 200.0, high))])
}

fn runs(sprint: bool) -> Want {
    Want { go: EAST, sprint, ..Want::default() }
}

/// The ground and a bar whose top is 24 up over x = 0.
fn bar() -> Yard {
    let mut solids = Solids::new();
    solids.add_block(vec3(0.0, 0.0, -5.0), vec3(900.0, 900.0, 10.0), 0.0);
    solids.add_block(vec3(0.0, 0.0, 23.3), vec3(1.4, 60.0, 1.4), 0.0);
    Yard::with(solids)
}

/// Up to that bar, some swings and off it.
fn swings(tuning: &Tuning, sprint: bool, long: u32) -> Vec<Seen> {
    let mut on = 0;
    film(&bar(), tuning, vec3(-60.0, 0.0, 0.0), long + 150, |runner, _| {
        on += u32::from(matches!(runner.mode, Mode::Swing { .. }));
        let jump = matches!(runner.mode, Mode::Ground) && (-24.0..0.0).contains(&runner.pos.x) || on == long;
        Want { jump, ..runs(sprint) }
    })
}

/// The most the speed of what is seen changes from one step to the next, up or down and level,
/// once the run is on.
fn jolts(seen: &[Vec3]) -> (f32, f32) {
    let goes: Vec<Vec3> = seen.windows(2).map(|two| (two[1] - two[0]) * 60.0).collect();
    goes.windows(2).skip(20).map(|two| two[1] - two[0]).fold((0.0, 0.0), |(up, along), jolt| (up.max(jolt.z.abs()), along.max(jolt.ground().length())))
}

fn eyes(seen: &[Seen]) -> Vec<Vec3> {
    seen.iter().map(|one| one.eye).collect()
}

fn as_it_was() -> Tuning {
    Tuning { camera_vault: 1.0, camera_swing: 1.0, camera_ease: 0.0, ..Tuning::default() }
}

#[test]
fn over_something_low_the_view_goes_up_by_less_than_the_body_and_never_by_a_jerk() {
    let now = Tuning::default();
    for high in [4.0, 5.0, 6.0, 7.0, 8.0, 9.0] {
        for deep in [1.4, 2.4, 10.0] {
            for sprint in [false, true] {
                for phase in 0..6 {
                    let from = vec3(-60.0 - phase as f32 * 0.15, 0.0, 0.0);
                    let go = |tuning: &Tuning| film(&low(high, deep), tuning, from, 130, |_, _| runs(sprint));
                    let (seen, was) = (go(&now), go(&as_it_was()));
                    assert!(seen.iter().any(|one| matches!(one.runner.mode, Mode::Vault { .. })));
                    let name = format!("{high} high, {deep} deep, sprint {sprint}, {phase}");
                    let ((up, along), (up_was, _)) = (jolts(&eyes(&seen)), jolts(&eyes(&was)));
                    assert!(up < 20.0 && up < up_was * 0.5 && along < 12.0, "{name}: {up} of {up_was}, {along}");
                    let top = seen.iter().map(|one| one.eye.z).fold(0.0, f32::max) - 13.0;
                    assert!((high * 0.3..high * 0.7).contains(&top), "{name}: {top}");
                    // Over it all the same.
                    assert!(seen.iter().filter(|one| (0.0..deep).contains(&one.eye.x)).all(|one| one.eye.z > high + 4.0), "{name}");
                }
            }
        }
    }
}

#[test]
fn a_vault_is_seen_to_begin_and_end_in_the_stride_of_the_run() {
    // Each takes a step in which the runner goes nowhere.
    for (high, sprint, speed) in [(7.0, false, 50.0), (9.0, true, 68.0)] {
        for phase in 0..6 {
            let from = vec3(-60.0 - phase as f32 * 0.15, 0.0, 0.0);
            let seen = film(&low(high, 2.4), &Tuning::default(), from, 110, |_, _| runs(sprint));
            let ways = |of: fn(&Seen) -> f32| seen.windows(2).skip(45).map(|two| (of(&two[1]) - of(&two[0])) * 60.0).fold(f32::MAX, f32::min);
            let (body, eye) = (ways(|one| one.runner.pos.x), ways(|one| one.eye.x));
            assert!(body < 1.0 && eye > speed * 0.75, "{high}: {body} {eye}");
        }
    }
}

#[test]
fn on_a_bar_the_view_is_where_the_head_is_and_not_the_body_under_it() {
    let wide = |seen: &[Vec3]| seen.iter().map(|at| at.x.abs()).fold(0.0, f32::max);
    let of = |tuning: &Tuning| {
        let seen = swings(tuning, false, 300);
        let first = seen.iter().position(|one| matches!(one.runner.mode, Mode::Swing { .. })).expect("a bar") + 45;
        assert!(matches!(seen[first + 240].runner.mode, Mode::Swing { .. }));
        let far = seen[first..first + 240].iter().map(|one| (one.eye - one.figure).length()).fold(0.0, f32::max);
        (wide(&eyes(&seen[first..first + 240])), far)
    };
    let ((was, far_was), (now, far)) = (of(&as_it_was()), of(&Tuning::default()));
    assert!(was > 7.0 && now < 4.0, "{was} {now}");
    assert!(far_was > 5.0 && far < 1.6, "{far_was} {far}");
}

#[test]
fn catching_a_bar_and_letting_go_of_it_is_no_jerk() {
    for sprint in [false, true] {
        for long in 14..34 {
            let (seen, was) = (swings(&Tuning::default(), sprint, long), swings(&as_it_was(), sprint, long));
            assert!(seen.iter().any(|one| matches!(one.runner.mode, Mode::Swing { .. })));
            let ((up, along), (up_was, along_was)) = (jolts(&eyes(&seen)), jolts(&eyes(&was)));
            assert!(up < up_was * 0.6 && along < along_was * 0.85, "{sprint} {long}: {up} of {up_was}, {along} of {along_was}");
        }
    }
}

/// Where an eye wants to be that looks `heading`, `tilt` down, at a head from behind.
fn wanted(head: Vec3, heading: f32, tilt: f32) -> Vec3 {
    let tuning = Tuning::default();
    let (sin, cos) = trig::sin_cos(tilt);
    let looks = (Vec2::from_angle(heading) * cos).at_height(-sin);
    head - looks * tuning.camera_back + vec3(0.0, 0.0, tuning.camera_up)
}

#[test]
fn a_bar_is_never_what_brings_the_view_from_behind_up_to_ones_neck() {
    let yard = bar();
    let place = Place { solids: &yard.solids, ledges: &yard.ledges, wet: |_| false };
    let mut met = 0;
    for long in [20, 300] {
        for one in swings(&Tuning::default(), false, long) {
            for (heading, tilt) in [(0.0, 0.15), (0.0, 0.5), (0.0, -0.1), (0.7, 0.15), (3.0, 0.3)] {
                let wanted = wanted(one.eye, heading, tilt);
                met += u32::from(yard.solids.ray(one.eye, wanted).is_some());
                assert!(behind(place, one.eye, wanted) > 0.85, "{:?}", one.eye);
            }
        }
    }
    // Which it was, with every swing.
    assert!(met > 100, "{met}");
    // A wall is, and so is one behind a bar.
    let (head, wanted) = (vec3(30.0, 0.0, 20.0), vec3(-10.0, 0.0, 26.0));
    assert!(behind(place, head, wanted) == 1.0);
    let mut solids = Solids::new();
    solids.add_block(vec3(0.0, 0.0, -5.0), vec3(900.0, 900.0, 10.0), 0.0);
    solids.add_block(vec3(20.0, 0.0, 21.8), vec3(1.4, 60.0, 1.4), 0.0);
    solids.add_block(vec3(0.0, 0.0, 30.0), vec3(4.0, 200.0, 60.0), 0.0);
    let yard = Yard::with(solids);
    let place = Place { solids: &yard.solids, ledges: &yard.ledges, wet: |_| false };
    let share = behind(place, head, wanted);
    assert!((0.55..0.7).contains(&share), "{share}");
}

#[test]
fn along_the_lines_of_the_island_the_view_is_never_in_something() {
    let (tuning, town) = (Tuning::default(), town());
    let mut steps = 0;
    for flow in town.flows.iter().filter(|flow| flow.legs.len() < 9) {
        let held = explore::flows::fly(town, &tuning.moves, flow).held;
        let (mut heading, mut eye) = ((flow.legs[0].1 - flow.from).ground().angle(), None);
        let mut runner = Runner::new(flow.from, heading);
        for want in held {
            runner.step(town.place(), &tuning.moves, want, &mut Vec::new());
            if want.go != Vec2::ZERO {
                heading += parkour::runner::wrapped(want.go.angle() - heading).clamp(-0.08, 0.08);
            }
            let now = Eye::step(eye, &runner, town.place(), &tuning);
            eye = Some(now);
            let at = clear(&town.solids, head(&runner), now.at);
            let back = wanted(at, heading, 0.15);
            let from = parkour::geom::lerp(at, back, behind(town.place(), at, back));
            assert!(!town.solids.inside(at) && !town.solids.inside(from), "{}: {at:?} {from:?}", flow.name);
            steps += 1;
        }
    }
    assert!(steps > 3000, "{steps}");
}

#[test]
fn the_view_is_not_behind_one_who_runs_or_falls() {
    let now = Tuning::default();
    let flat = Yard::of(&[]);
    let seen = film(&flat, &now, Vec3::ZERO, 90, |_, _| runs(false));
    assert!((seen[89].eye - head(&seen[89].runner)).length() < 0.05);
    // It is with them in a jump, and at the fastest fall, to the step they land in.
    let seen = film(&flat, &now, Vec3::ZERO, 120, |_, step| Want { jump: step == 40, ..runs(false) });
    assert!(seen.iter().all(|one| (one.eye - head(&one.runner)).length() < 2.0));
    for high in [24.0, 48.0, 90.0, 300.0] {
        let yard = Yard::of(&[(vec2(-50.0, 0.0), vec3(100.0, 200.0, high))]);
        let seen = film(&yard, &now, vec3(-20.0, 0.0, high), 260, |_, _| runs(false));
        let lands = seen.iter().position(|one| one.runner.pos.z < 0.1).expect("the ground");
        assert!(seen[..lands].iter().all(|one| (one.eye - head(&one.runner)).length() < 2.0), "{high}");
        // It gives as knees do, and is up again.
        let least = seen[lands..].iter().map(|one| one.eye.z).fold(f32::MAX, f32::min);
        assert!(least > 0.5, "{high}: {least}");
        if high < 50.0 {
            assert!(least > 9.0, "{high}: {least}");
            let after = &seen[lands + 35];
            assert!((after.eye - head(&after.runner)).length() < 0.3, "{high}");
        }
    }
}

#[test]
fn with_all_of_it_seen_and_nothing_taken_up_the_eye_is_the_head() {
    for seen in [film(&low(9.0, 2.4), &as_it_was(), vec3(-60.0, 0.0, 0.0), 130, |_, _| runs(true)), swings(&as_it_was(), true, 60)] {
        assert!(seen.iter().all(|one| (one.eye - head(&one.runner)).length() < 0.01));
    }
}

#[test]
fn the_eye_is_never_in_a_wall_or_past_one() {
    // At a wall, along it and up it, at a sprint, by one who looks out of it.
    let yard = Yard::of(&[(vec2(100.0, 0.0), vec3(200.0, 300.0, 60.0))]);
    for askew in [0.0, 0.4, 0.9] {
        for jump in [200, 30, 40] {
            let way = vec2(1.0, askew).normalized();
            let seen = film(&yard, &Tuning::default(), vec3(-40.0, 0.0, 0.0), 160, |_, step| Want { go: way, jump: step > jump, sprint: true, drop: false });
            for one in &seen {
                let at = clear(&yard.solids, head(&one.runner), one.eye);
                assert!(at.x < -1.2 || at.z > 61.2, "{askew} {jump}: {at:?}");
            }
        }
    }
}

#[test]
fn one_who_is_put_somewhere_sees_from_there_at_once() {
    let mut world = World::new(1, Tuning { start: Start::Street, ..Tuning::default() });
    let script = Script::parse_for::<World>("up:40").expect("a valid script");
    for frame in 0..script.len() {
        world.step(&script.input_at(frame), &mut Vec::new());
    }
    let (at, heading) = Start::Park.slot(0);
    world.seats[0].as_mut().expect("a player").put(at, heading);
    for _ in 0..2 {
        world.step(&Input::NONE, &mut Vec::new());
        let seat = world.seat(0).expect("a player");
        let eye = seat.eye.expect("an eye");
        assert!((eye.at - head(&seat.runner)).length() < 0.5);
    }
    assert!(town().solids.fits(&parkour::runner::RUNNER.body, at));
}

#[test]
fn an_eye_is_sent_small_and_has_nothing_lost() {
    let (now, place) = (Tuning::default(), town().place());
    for (at, heading) in [(Start::Park.slot(0).0, 0.3), (Start::Harbor.slot(1).0, -2.0), (Start::Underground.slot(2).0, 1.4)] {
        let mut runner = Runner::new(at, heading);
        let mut eye = None;
        for step in 0..600 {
            let want = Want { go: Vec2::from_angle(heading + step as f32 * 0.01), jump: step % 50 < 20, ..runs(step % 200 < 90) };
            runner.step(place, &now.moves, want, &mut Vec::new());
            let now = Eye::step(eye, &runner, place, &now);
            let sent = serde_json::to_string(&now).unwrap();
            assert!(sent.len() <= 48 && serde_json::from_str::<Eye>(&sent).unwrap() == now, "{sent}: {now:?}");
            eye = Some(now);
        }
    }
    for wrong in ["\"!\"", "\"AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA\"", "3"] {
        assert!(serde_json::from_str::<Eye>(wrong).is_err());
    }
}
