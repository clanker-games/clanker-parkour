//! The moves that carry a run on: over low things, along and up walls, and under
//! bars. That each does the same thing from wherever it is begun, that none is done
//! by one who did not mean it, and that they join up with one another, with jumps
//! and with ledges.

use engine::prelude::*;
use parkour::geom::Solids;
use parkour::runner::{Did, Mode, Runner, Want};

mod yard;
use yard::{EAST, NORTH, SOUTH, Yard, drop_with, go, hangs, jump, stands};

fn speed(runner: &Runner) -> f32 {
    runner.vel.ground().length()
}

/// The ground and blocks by their middles, for what does not stand on it.
fn blocks(list: &[(Vec3, Vec3)]) -> Yard {
    let mut solids = Solids::new();
    solids.add_block(vec3(0.0, 0.0, -5.0), vec3(900.0, 900.0, 10.0), 0.0);
    for (at, size) in list {
        solids.add_block(*at, *size, 0.0);
    }
    Yard::with(solids)
}

/// A long low wall over the way north, its near face at y = 0.
fn low(high: f32, thick: f32) -> Yard {
    Yard::of(&[(vec2(0.0, -thick / 2.0), vec3(400.0, thick, high))])
}

/// A wall over the way north, `high`, its face at y = 0.
fn wall(high: f32) -> Yard {
    Yard::of(&[(vec2(0.0, -50.0), vec3(700.0, 100.0, high))])
}

/// Bars over the way north, their tops 24 high.
fn bars(ys: &[f32]) -> Yard {
    let list: Vec<_> = ys.iter().map(|y| (vec3(0.0, *y, 23.3), vec3(60.0, 1.4, 1.4))).collect();
    blocks(&list)
}

/// Runs north from `y` until `until`, pressing nothing.
fn run_to(yard: &Yard, y: f32, until: f32) -> Runner {
    let mut runner = stands(vec3(0.0, y, 0.0), NORTH);
    while runner.pos.y > until {
        yard.step(&mut runner, go(NORTH));
    }
    runner
}

fn under_bar(yard: &Yard) -> Runner {
    let mut runner = run_to(yard, 60.0, 24.0);
    yard.step(&mut runner, jump(NORTH));
    for _ in 0..40 {
        if matches!(runner.mode, Mode::Swing { .. }) {
            return runner;
        }
        yard.step(&mut runner, go(NORTH));
    }
    panic!("no bar was caught: {runner:?}");
}

// Over low things.

#[test]
fn nothing_low_stops_a_run_or_slows_it() {
    for high in [4.0, 5.0, 6.0, 7.5, 9.0] {
        for thick in [1.4, 2.4, 5.0, 10.0, 60.0] {
            let yard = low(high, thick);
            for phase in 0..8 {
                for askew in [-0.8, 0.0, 0.5] {
                    let way = vec2(askew, -1.0).normalized();
                    let mut runner = stands((way * -(40.0 + phase as f32 * 0.31)).at_height(0.0), way);
                    let mut did = Vec::new();
                    for step in 0..110 {
                        did.extend(yard.step(&mut runner, go(way)));
                        let least = if step < 15 { 0.0 } else { 0.98 * yard.moves.run_speed };
                        assert!(speed(&runner) >= least, "{high} high, {thick} thick: {runner:?}");
                    }
                    assert!(matches!(did[0], Did::Vaulted), "{did:?}");
                    assert!(runner.pos.y < -25.0);
                }
            }
        }
    }
}

#[test]
fn low_walls_a_stride_apart_are_one_run_however_they_are_come_at() {
    // The next one is met in the air as often as on the ground.
    for apart in 14..34 {
        for askew in [-0.2, 0.0, 0.1] {
            let list: Vec<_> = (0..5).map(|k| (vec2(0.0, -(apart as f32) * k as f32), vec3(300.0, 2.4, 6.0 + (k % 3) as f32))).collect();
            let yard = Yard::of(&list);
            let way = vec2(askew, -1.0).normalized();
            let mut runner = stands((way * -40.0).at_height(0.0), way);
            for step in 0..240 {
                let did = yard.step(&mut runner, go(way));
                assert!(step < 15 || speed(&runner) > 0.98 * yard.moves.run_speed, "{apart} apart, {askew}: {did:?} {runner:?}");
            }
            assert!(runner.pos.y < -4.0 * apart as f32);
        }
    }
}

#[test]
fn a_press_of_jump_near_something_low_is_never_a_stumble() {
    // Wherever it is pressed, the run goes on: a jump over it, a jump on to it, or a
    // vault.
    for high in [6.0, 8.0, 10.0, 12.0] {
        let mut yard = low(high, 2.4);
        // What a press does by itself.
        yard.moves.vault_self = 0.0;
        let (mut vaults, mut jumps) = (0, 0);
        for from in 0..26 {
            let mut runner = run_to(&yard, 60.0, 3.0 + from as f32);
            let mut did = yard.step(&mut runner, jump(NORTH));
            for _ in 0..70 {
                did.extend(yard.step(&mut runner, go(NORTH)));
                assert!(speed(&runner) > 0.97 * yard.moves.run_speed, "{high} high, pressed {from} off: {did:?} {runner:?}");
            }
            assert!(runner.pos.y < -10.0);
            match did[0] {
                Did::Vaulted => vaults += 1,
                Did::Jumped => jumps += 1,
                _ => panic!("{did:?}"),
            }
        }
        assert!(vaults >= 3 && jumps >= 8, "{high}: {vaults} vaults, {jumps} jumps");
    }
}

#[test]
fn a_press_just_after_running_into_a_high_one_still_goes_over() {
    let yard = low(12.0, 2.4);
    for late in 1..10 {
        let mut runner = run_to(&yard, 60.0, 2.6);
        yard.hold(&mut runner, go(NORTH), late);
        assert!(speed(&runner) < 5.0, "with no press it stops: {runner:?}");
        let did = yard.step(&mut runner, jump(NORTH));
        assert!(matches!(did[..], [Did::Vaulted]), "pressed {late} late: {did:?}");
        yard.hold(&mut runner, go(NORTH), 40);
        assert!(speed(&runner) > 0.98 * yard.moves.run_speed && runner.pos.y < -10.0);
    }
}

#[test]
fn no_one_goes_over_the_edge_of_a_roof_without_a_press() {
    // A low wall round a roof, and the street far under it.
    let yard = blocks(&[
        (vec3(0.0, 50.0, 30.0), vec3(200.0, 100.0, 60.0)),
        (vec3(0.0, 0.8, 62.5), vec3(200.0, 1.6, 5.0)),
    ]);
    let mut runner = stands(vec3(0.0, 40.0, 60.0), NORTH);
    let did = yard.hold(&mut runner, go(NORTH), 90);
    assert!(did.is_empty() && runner.pos.z == 60.0, "{did:?} {runner:?}");
    let mut runner = stands(vec3(0.0, 40.0, 60.0), NORTH);
    yard.hold(&mut runner, go(NORTH), 44);
    let mut did = yard.step(&mut runner, jump(NORTH));
    did.extend(yard.hold(&mut runner, go(NORTH), 30));
    assert!(runner.pos.y < -10.0, "one who presses goes: {did:?}");
}

#[test]
fn what_is_not_a_run_at_it_is_no_vault() {
    let yard = low(8.0, 2.4);
    // From standing before it, a jump is a jump, on to its top.
    let mut runner = stands(vec3(0.0, 3.0, 0.0), NORTH);
    let did = yard.hold(&mut runner, jump(NORTH), 60);
    assert!(!did.iter().any(|did| matches!(did, Did::Vaulted)), "{did:?}");
    // Along it, with drop held, and with nothing to press at all.
    let mut runner = stands(vec3(-60.0, 3.0, 0.0), EAST);
    assert!(yard.hold(&mut runner, go(EAST), 120).is_empty());
    let mut runner = run_to(&yard, 60.0, 12.0);
    assert_eq!(yard.hold(&mut runner, drop_with(NORTH), 60), [Did::Slid]);
    let mut only = low(8.0, 2.4);
    only.moves.vault_self = 0.0;
    let mut runner = run_to(&only, 60.0, 12.0);
    assert!(only.hold(&mut runner, go(NORTH), 60).is_empty());
}

#[test]
fn a_press_on_top_of_a_vault_is_a_jump_off_it() {
    let yard = low(9.0, 2.4);
    let mut highest: f32 = 0.0;
    for wait in 0..30 {
        let mut runner = run_to(&yard, 60.0, 8.0);
        yard.hold(&mut runner, go(NORTH), wait);
        let mut did = yard.step(&mut runner, jump(NORTH));
        for _ in 0..60 {
            did.extend(yard.step(&mut runner, go(NORTH)));
            highest = highest.max(runner.pos.z);
        }
        assert!(speed(&runner) > 0.97 * yard.moves.run_speed, "{wait}: {did:?}");
    }
    assert!(highest > 17.0, "off the top: {highest}");
}

// On walls.

#[test]
fn held_jump_runs_up_a_wall_to_the_same_height_from_anywhere_and_a_tap_does_not() {
    let (yard, over) = (wall(35.0), wall(37.0));
    for from in 0..32 {
        let at = 6.0 + from as f32 * 0.8;
        let held = |yard: &Yard| {
            let mut runner = run_to(yard, 70.0, at);
            let mut did = yard.hold(&mut runner, jump(NORTH), 60);
            did.extend(yard.hold(&mut runner, go(NORTH), 60));
            (did, runner)
        };
        let (did, runner) = held(&yard);
        assert!(matches!(did[..], [Did::Jumped, Did::WallRan { up: true }, Did::Caught { .. }, Did::Climbed { .. }]), "from {at}: {did:?}");
        assert_eq!(runner.pos.z, 35.0);
        let (did, _) = held(&over);
        assert!(matches!(did[..], [Did::Jumped, Did::WallRan { up: true }, Did::Landed { .. }]), "from {at}: {did:?}");
        let mut runner = run_to(&yard, 70.0, at);
        let mut did = yard.hold(&mut runner, jump(NORTH), 7);
        did.extend(yard.hold(&mut runner, go(NORTH), 80));
        assert!(matches!(did[..], [Did::Jumped, Did::Landed { .. }]), "a tap from {at}: {did:?}");
    }
    // It takes a run.
    let mut runner = stands(vec3(0.0, 4.0, 0.0), NORTH);
    let did = yard.hold(&mut runner, jump(NORTH), 60);
    assert!(matches!(did[..], [Did::Jumped, Did::Landed { .. }]), "{did:?}");
}

/// Runs at the wall to the north askew, and holds jump from `at` units off it.
fn askew(yard: &Yard, x: f32, at: f32) -> (Runner, Vec2) {
    let way = vec2(0.85, -0.53).normalized();
    let mut runner = stands(vec3(x, 0.0, 0.0) - (way * 60.0).at_height(0.0), way);
    while runner.pos.y > at {
        yard.step(&mut runner, go(way));
    }
    (runner, way)
}

#[test]
fn askew_it_runs_along_and_keeps_its_speed() {
    let yard = wall(80.0);
    let mut lengths = Vec::new();
    for from in 0..12 {
        let (mut runner, way) = askew(&yard, -200.0, 5.0 + from as f32);
        let mut did = Vec::new();
        let (mut began, mut ended) = (None, runner.pos);
        for _ in 0..140 {
            did.extend(yard.step(&mut runner, jump(way)));
            if matches!(runner.mode, Mode::Wall { .. }) {
                began.get_or_insert(runner.pos);
                ended = runner.pos;
                assert!(speed(&runner) > 0.97 * yard.moves.run_speed, "{runner:?}");
                assert!(runner.pos.y < 2.7);
            }
            if runner.mode == Mode::Ground && began.is_some() {
                break;
            }
        }
        assert!(matches!(did[..], [Did::Jumped, Did::WallRan { up: false }, Did::Landed { .. }]), "{did:?}");
        lengths.push((ended - began.unwrap()).ground().length());
    }
    // Some six meters, and less for one who jumps from far off and comes low.
    assert!(lengths.iter().all(|long| (15.0..=51.0).contains(long)), "{lengths:?}");
    assert!(lengths[..7].iter().all(|long| *long > 44.0), "{lengths:?}");
    // A tap goes along no wall.
    let (mut runner, way) = askew(&yard, -200.0, 8.0);
    let mut did = yard.hold(&mut runner, jump(way), 7);
    did.extend(yard.hold(&mut runner, go(way), 60));
    assert!(matches!(did[..], [Did::Jumped, Did::Landed { .. }]), "{did:?}");
}

#[test]
fn the_same_wall_is_not_run_on_twice() {
    let yard = wall(200.0);
    let (mut runner, way) = askew(&yard, -200.0, 8.0);
    let mut did = Vec::new();
    for step in 0..400 {
        // Every press there is, always back at it.
        did.extend(yard.step(&mut runner, Want { go: way, jump: step % 24 < 20, drop: false, sprint: false }));
        if runner.mode == Mode::Ground && step > 20 {
            break;
        }
    }
    assert_eq!(did.iter().filter(|did| matches!(did, Did::WallRan { .. })).count(), 1, "{did:?}");
}

/// Two high walls that face each other over a lane.
fn lane(wide: f32) -> Yard {
    blocks(&[
        (vec3(0.0, -wide / 2.0 - 20.0, 100.0), vec3(880.0, 40.0, 200.0)),
        (vec3(0.0, wide / 2.0 + 20.0, 100.0), vec3(880.0, 40.0, 200.0)),
    ])
}

#[test]
fn a_lane_is_run_from_wall_to_wall_and_is_no_way_up() {
    for wide in [14.0, 19.0, 24.0] {
        let yard = lane(wide);
        let mut runner = stands(vec3(-400.0, 0.0, 0.0), EAST);
        yard.hold(&mut runner, go(EAST), 20);
        let (mut did, mut highest, mut side) = (Vec::new(), 0.0_f32, -1.0);
        for step in 0..900 {
            let on = matches!(runner.mode, Mode::Wall { .. });
            if let Mode::Wall { out, .. } = runner.mode {
                side = out.y;
            }
            // Off each wall soon after feet are on it, with the stick at the next.
            let press = !(on && step % 12 == 0);
            did.extend(yard.step(&mut runner, Want { go: vec2(0.85, side * 0.5).normalized(), jump: press, drop: false, sprint: false }));
            highest = highest.max(runner.pos.z);
            if runner.pos.x > 380.0 {
                break;
            }
        }
        let kicks = did.iter().filter(|did| **did == Did::Kicked).count();
        assert!(kicks >= 5, "{wide} wide: {did:?}");
        assert!(highest < yard.moves.wall_most + 1.0, "{wide} wide: {highest} up");
    }
}

#[test]
fn off_a_wall_it_goes_away_from_it_and_a_late_press_still_does() {
    let yard = wall(60.0);
    for late in 0..6 {
        let mut runner = run_to(&yard, 70.0, 12.0);
        while !matches!(runner.mode, Mode::Wall { .. }) {
            yard.step(&mut runner, jump(NORTH));
        }
        while matches!(runner.mode, Mode::Wall { .. }) {
            yard.step(&mut runner, go(NORTH));
        }
        yard.hold(&mut runner, go(NORTH), late);
        assert_eq!(yard.step(&mut runner, jump(SOUTH)), [Did::Kicked], "{late} late");
        assert!(runner.vel.y > 40.0 && runner.vel.z > 20.0, "{runner:?}");
    }
}

#[test]
fn a_run_along_a_wall_ends_with_hands_on_what_is_there() {
    // A shelf past where feet can go on, on the same wall.
    let yard = blocks(&[
        (vec3(0.0, -20.0, 60.0), vec3(700.0, 40.0, 120.0)),
        (vec3(-180.0, 0.8, 23.4), vec3(30.0, 1.6, 1.2)),
    ]);
    let mut caught = 0;
    for from in 0..12 {
        let (mut runner, way) = askew(&yard, -215.0 + from as f32 * 2.0, 8.0);
        let mut did = yard.hold(&mut runner, jump(way), 25);
        did.extend(yard.hold(&mut runner, go(EAST), 70));
        caught += u32::from(hangs(&runner));
    }
    assert!(caught >= 6, "{caught} of 12");
    // Turned at the wall as it goes under a ledge, hands take it.
    let yard = wall(24.0);
    let (mut runner, way) = askew(&yard, -100.0, 8.0);
    yard.hold(&mut runner, jump(way), 24);
    assert!(matches!(runner.mode, Mode::Wall { .. }), "{runner:?}");
    let did = yard.hold(&mut runner, go(NORTH), 3);
    assert!(matches!(did[..], [Did::Caught { .. } | Did::Climbed { .. }]), "{did:?}");
}

#[test]
fn drop_and_a_stick_away_let_go_of_a_wall() {
    let yard = wall(80.0);
    for want in [drop_with(EAST), go(SOUTH), Want::default()] {
        let (mut runner, way) = askew(&yard, -100.0, 8.0);
        yard.hold(&mut runner, jump(way), 24);
        assert!(matches!(runner.mode, Mode::Wall { .. }));
        yard.hold(&mut runner, want, 2);
        assert_eq!(runner.mode, Mode::Air);
    }
}

// Under bars.

#[test]
fn a_bar_is_what_is_thin_and_free_and_nothing_else() {
    let found = |list: &[(Vec3, Vec3)]| blocks(list).ledges.bars().len();
    // A rail on posts, a pipe high up, a beam.
    assert_eq!(found(&[
        (vec3(0.0, 0.0, 23.3), vec3(40.0, 1.4, 1.4)),
        (vec3(-19.0, 0.0, 11.0), vec3(1.2, 1.2, 22.0)),
        (vec3(19.0, 0.0, 11.0), vec3(1.2, 1.2, 22.0)),
    ]), 1);
    assert_eq!(found(&[(vec3(0.0, 0.0, 80.0), vec3(2.6, 40.0, 2.6))]), 1);
    // A thin wall, a bar too low to hang from, one on a wall, one under another, and
    // a plank.
    assert_eq!(found(&[(vec3(0.0, 0.0, 12.0), vec3(40.0, 1.4, 24.0))]), 0);
    assert_eq!(found(&[(vec3(0.0, 0.0, 9.3), vec3(40.0, 1.4, 1.4))]), 0);
    assert_eq!(found(&[(vec3(0.0, 0.8, 23.3), vec3(40.0, 1.6, 1.4)), (vec3(0.0, -10.0, 30.0), vec3(60.0, 20.0, 60.0))]), 0);
    assert_eq!(found(&[(vec3(0.0, 0.0, 23.3), vec3(40.0, 1.4, 1.4)), (vec3(0.0, 0.0, 12.0), vec3(40.0, 1.4, 1.4))]), 0);
    assert_eq!(found(&[(vec3(0.0, 0.0, 23.3), vec3(40.0, 8.0, 1.4))]), 0);
    // Turned any way it is the same.
    for k in 0..12 {
        let mut solids = Solids::new();
        solids.add_block(vec3(0.0, 0.0, -5.0), vec3(900.0, 900.0, 10.0), 0.0);
        solids.add_block(vec3(3.0, 5.0, 25.0), vec3(30.0, 1.4, 1.4), k as f32 * 0.55);
        let yard = Yard::with(solids);
        assert_eq!(yard.ledges.bars().len(), 1);
        assert!(yard.ledges.bars()[0].length > 28.0);
    }
}

#[test]
fn a_running_jump_at_a_bar_takes_hold_of_it_and_swings_through() {
    let yard = bars(&[0.0]);
    let mut caught = Vec::new();
    for from in 4..44 {
        let mut runner = run_to(&yard, 90.0, from as f32);
        let mut did = yard.step(&mut runner, jump(NORTH));
        let mut furthest: f32 = 0.0;
        for _ in 0..70 {
            did.extend(yard.step(&mut runner, go(NORTH)));
            if let Mode::Swing { angle, .. } = runner.mode {
                furthest = furthest.max(angle);
            }
        }
        if did.iter().any(|did| matches!(did, Did::Swung { .. })) {
            assert!(furthest > 0.9, "from {from}: swung {furthest}");
            caught.push(from);
        }
    }
    // From anywhere in some three meters.
    assert!(caught.len() >= 22, "{caught:?}");
    assert!(caught.windows(2).all(|two| two[1] == two[0] + 1), "with no hole in it: {caught:?}");
}

#[test]
fn letting_go_with_the_stick_ahead_never_throws_them_back() {
    let yard = bars(&[0.0]);
    let start = under_bar(&yard);
    let (mut flew, mut far) = (0, 0.0_f32);
    for wait in 0..150 {
        let mut runner = start.clone();
        yard.hold(&mut runner, go(NORTH), wait);
        let mut did = yard.step(&mut runner, jump(NORTH));
        for _ in 0..90 {
            did.extend(yard.step(&mut runner, go(NORTH)));
            assert!(runner.mode != Mode::Air || runner.vel.y <= 0.0, "pressed at {wait}: {runner:?}");
            if runner.mode == Mode::Ground {
                break;
            }
        }
        if did.contains(&Did::Flew) {
            flew += 1;
            far = far.min(runner.pos.y);
        }
    }
    // Some wait too long for the swing to come round, and those hang on.
    assert!(flew >= 105, "{flew} of 150");
    assert!(far < -40.0, "{far}");
}

#[test]
fn a_swing_is_quick_and_leaves_as_fast_as_the_body_is_seen_to_go() {
    let yard = bars(&[0.0]);
    let mut runner = under_bar(&yard);
    let mut lowest = Vec::new();
    for step in 0..600 {
        let Mode::Swing { angle: before, speed, .. } = runner.mode else { panic!("{runner:?}") };
        let from = runner.pos;
        yard.step(&mut runner, go(if speed < 0.0 { SOUTH } else { NORTH }));
        let Mode::Swing { angle, speed, .. } = runner.mode else { panic!("{runner:?}") };
        // On the arc and no faster or slower than the speed a leap off it is made from.
        let seen = (runner.pos - from).length() / DT;
        assert!((seen - speed.abs()).abs() < 1.5, "at {angle} it is seen to go at {seen}, and has {speed}");
        if before < 0.0 && angle >= 0.0 {
            lowest.push(step);
        }
    }
    // There and back in a second and a half, as high as it gets.
    let took: Vec<i32> = lowest.windows(2).map(|two| two[1] - two[0]).collect();
    assert!(took.len() >= 5 && took.iter().all(|steps| (80..=95).contains(steps)), "{took:?}");
}

#[test]
fn a_swing_is_built_from_nothing_and_dies_down_and_never_goes_over() {
    let yard = bars(&[0.0]);
    let mut runner = stands(vec3(0.0, 0.0, 0.0), NORTH);
    yard.hold(&mut runner, jump(Vec2::ZERO), 2);
    yard.hold(&mut runner, Want::default(), 200);
    assert!(matches!(runner.mode, Mode::Swing { angle: 0.0, speed: 0.0, .. }), "{runner:?}");
    let still = runner.clone();
    yard.hold(&mut runner, Want::default(), 200);
    assert_eq!(runner, still, "it hangs quite still");
    // It never stays out, whatever is held.
    let mut runner = under_bar(&yard);
    let mut passes = 0;
    for _ in 0..600 {
        let Mode::Swing { angle: before, .. } = runner.mode else { panic!("{runner:?}") };
        yard.step(&mut runner, go(NORTH));
        passes += u32::from(matches!(runner.mode, Mode::Swing { angle, .. } if angle * before < 0.0));
    }
    assert!(passes >= 9, "through the lowest {passes} times in ten seconds");
    // The stick held one way builds it, and held with the swing builds it sooner.
    let took = |with: bool| {
        let mut runner = still.clone();
        let mut most: f32 = 0.0;
        for step in 0..1200 {
            let Mode::Swing { angle, speed, .. } = runner.mode else { panic!("{runner:?}") };
            most = most.max(angle.abs());
            assert!(angle.abs() < 1.45);
            if most > 1.1 {
                return step;
            }
            yard.step(&mut runner, go(if with && speed < 0.0 { SOUTH } else { NORTH }));
        }
        panic!("it only got to {most}");
    };
    let (with, one) = (took(true), took(false));
    assert!(with < one && with < 320, "{with} and {one} steps");
}

#[test]
fn one_who_hangs_still_goes_up_on_the_bar_or_along_it_and_drop_lets_go() {
    let yard = bars(&[0.0]);
    let mut runner = stands(vec3(0.0, 0.0, 0.0), NORTH);
    yard.hold(&mut runner, jump(Vec2::ZERO), 2);
    yard.hold(&mut runner, Want::default(), 120);
    let still = runner.clone();
    let did = yard.hold(&mut runner, go(EAST), 60);
    assert!(did.is_empty() && (runner.pos.x - 20.0).abs() < 1.0, "{runner:?}");
    yard.hold(&mut runner, go(EAST), 200);
    assert!(matches!(runner.mode, Mode::Swing { .. }) && runner.pos.x < 30.0, "it stops at the end");
    let mut runner = still.clone();
    let mut did = yard.step(&mut runner, jump(Vec2::ZERO));
    did.extend(yard.hold(&mut runner, Want::default(), 40));
    assert!(matches!(did[..], [Did::Climbed { .. }]), "{did:?}");
    assert_eq!((runner.mode, runner.pos.z), (Mode::Ground, 24.0));
    // And down again to under it.
    let mut did = yard.step(&mut runner, drop_with(Vec2::ZERO));
    did.extend(yard.hold(&mut runner, Want::default(), 60));
    assert!(matches!(runner.mode, Mode::Swing { .. }), "{did:?} {runner:?}");
    let mut did = yard.step(&mut runner, drop_with(Vec2::ZERO));
    did.extend(yard.hold(&mut runner, Want::default(), 60));
    assert!(matches!(did[..], [Did::Dropped, Did::Landed { .. }]), "{did:?}");
}

// Joined up.

#[test]
fn a_row_of_bars_is_crossed_without_a_foot_on_the_ground() {
    for apart in [16.0, 24.0, 30.0] {
        let ys: Vec<f32> = (0..5).map(|k| -apart * k as f32).collect();
        let yard = bars(&ys);
        let mut runner = under_bar(&yard);
        let mut did = Vec::new();
        for _ in 0..900 {
            // Let go on the way up, a little after the lowest.
            let press = matches!(runner.mode, Mode::Swing { angle, speed, .. } if angle > 0.55 && speed > 0.0);
            did.extend(yard.step(&mut runner, Want { go: NORTH, jump: press, drop: false, sprint: false }));
            if runner.mode == Mode::Ground {
                break;
            }
        }
        let swung = did.iter().filter(|did| matches!(did, Did::Swung { .. })).count();
        assert!(swung >= 3, "{apart} apart: {did:?}");
        assert!(runner.pos.y < ys[4], "{apart} apart, got to {}", runner.pos.y);
    }
}

#[test]
fn hands_hold_the_next_bar_of_a_row_however_late_they_let_go() {
    for apart in [16.0, 20.0, 24.0, 28.0, 32.0, 36.0] {
        let yard = bars(&[0.0, -apart]);
        for out in [0.65, 0.8, 0.95, 1.1] {
            let mut runner = under_bar(&yard);
            let mut did = Vec::new();
            for _ in 0..200 {
                let press = !did.contains(&Did::Flew) && matches!(runner.mode, Mode::Swing { angle, speed, .. } if angle > out && speed > 0.0);
                did.extend(yard.step(&mut runner, Want { go: NORTH, jump: press, drop: false, sprint: false }));
                if did.len() > 1 {
                    break;
                }
            }
            // On top of it they would stand still.
            assert!(matches!(did[..], [Did::Flew, Did::Swung { .. }]), "{apart} apart, let go at {out}: {did:?}");
        }
    }
}

#[test]
fn a_vault_a_jump_off_it_a_wall_and_a_ledge_are_one_run() {
    // A low wall, and past it one of 35 to go up.
    let yard = blocks(&[
        (vec3(0.0, 40.0, 4.0), vec3(200.0, 2.4, 8.0)),
        (vec3(0.0, -30.0, 17.5), vec3(200.0, 60.0, 35.0)),
    ]);
    let mut runner = stands(vec3(0.0, 90.0, 0.0), NORTH);
    let mut did = Vec::new();
    for _ in 0..400 {
        let near = runner.pos.y < 14.0 && runner.pos.z < 30.0;
        let holds = near && !matches!(runner.mode, Mode::Hang { .. });
        did.extend(yard.step(&mut runner, Want { go: NORTH, jump: holds, drop: false, sprint: false }));
        if runner.mode == Mode::Ground && runner.pos.z == 35.0 {
            break;
        }
    }
    let kinds: Vec<&str> = (did.iter())
        .map(|did| match did {
            Did::Vaulted => "vault",
            Did::Jumped => "jump",
            Did::WallRan { up: true } => "up",
            Did::Caught { .. } => "hands",
            Did::Climbed { .. } => "over",
            Did::Landed { .. } => "feet",
            _ => "?",
        })
        .collect();
    assert_eq!(kinds, ["vault", "feet", "jump", "up", "hands", "over"]);
    assert_eq!(runner.pos.z, 35.0);
}

#[test]
fn off_a_wall_to_a_bar_and_off_a_bar_to_a_wall() {
    // Up a wall, off it back to a bar behind.
    let yard = blocks(&[(vec3(0.0, -20.0, 40.0), vec3(200.0, 40.0, 80.0)), (vec3(0.0, 24.0, 35.3), vec3(200.0, 1.4, 1.4))]);
    let mut runner = stands(vec3(0.0, 60.0, 0.0), NORTH);
    let mut did = Vec::new();
    for _ in 0..200 {
        let want = match runner.mode {
            Mode::Ground => Want { go: NORTH, jump: runner.pos.y < 9.0, drop: false, sprint: false },
            Mode::Wall { .. } if runner.vel.z < 25.0 => jump(SOUTH),
            Mode::Wall { .. } => go(NORTH),
            _ if did.contains(&Did::Kicked) => go(SOUTH),
            _ => jump(NORTH),
        };
        did.extend(yard.step(&mut runner, want));
        if matches!(runner.mode, Mode::Swing { .. }) {
            break;
        }
    }
    assert!(matches!(did[..], [Did::Jumped, Did::WallRan { up: true }, Did::Kicked, Did::Swung { .. }]), "{did:?}");
    // Off a bar, and along a wall beside the way.
    let yard = blocks(&[(vec3(8.0, 0.0, 23.3), vec3(30.0, 1.4, 1.4)), (vec3(-20.0, -60.0, 40.0), vec3(34.0, 100.0, 80.0))]);
    let mut runner = under_bar(&yard);
    let mut did = Vec::new();
    for _ in 0..140 {
        let want = match runner.mode {
            Mode::Swing { angle, .. } => Want { go: NORTH, jump: angle > 0.5, drop: false, sprint: false },
            _ => jump(vec2(-0.45, -1.0).normalized()),
        };
        did.extend(yard.step(&mut runner, want));
        if did.len() > 1 {
            break;
        }
    }
    assert!(matches!(did[..], [Did::Flew, Did::WallRan { up: false }]), "{did:?}");
}

#[test]
fn hands_that_wait_for_a_button_take_nothing_without_it() {
    let mut yard = Yard::of(&[(vec2(0.0, -30.0), vec3(200.0, 60.0, 24.0))]);
    yard.moves.catch_held = true;
    let mut runner = stands(vec3(0.0, 5.0, 0.0), NORTH);
    let mut did = yard.hold(&mut runner, jump(NORTH), 3);
    did.extend(yard.hold(&mut runner, go(NORTH), 60));
    assert!(matches!(did[..], [Did::Jumped, Did::Landed { .. }]), "{did:?}");
    let mut runner = stands(vec3(0.0, 5.0, 0.0), NORTH);
    let did = yard.hold(&mut runner, jump(NORTH), 60);
    assert!(matches!(did[..2], [Did::Jumped, Did::Caught { .. }]), "{did:?}");
}

#[test]
fn a_body_is_never_in_anything_whatever_is_pressed() {
    // Low things, walls, a lane and bars, and four who press at random in it.
    let mut list = vec![
        (vec3(-60.0, -90.0, 30.0), vec3(100.0, 40.0, 60.0)),
        (vec3(-60.0, -40.0, 30.0), vec3(100.0, 30.0, 60.0)),
        (vec3(70.0, -60.0, 17.5), vec3(60.0, 60.0, 35.0)),
        (vec3(0.0, 90.0, 40.0), vec3(200.0, 10.0, 80.0)),
    ];
    for k in 0..6 {
        let x = -75.0 + 30.0 * k as f32;
        list.push((vec3(x, 40.0, 2.0 + k as f32), vec3(3.0 + 2.0 * k as f32, 24.0, 4.0 + 2.0 * k as f32)));
        list.push((vec3(x, 10.0, 23.3 + k as f32), vec3(1.4, 30.0, 1.4)));
    }
    let yard = blocks(&list);
    assert_eq!(yard.ledges.bars().len(), 6);
    let mut rng = Rng::new(5);
    let (mut vaults, mut walls, mut swings, mut kicks) = (0, 0, 0, 0);
    for _ in 0..60 {
        let mut runner = stands(vec3(rng.range_f32(-100.0, 100.0), rng.range_f32(55.0, 75.0), 0.0), NORTH);
        let mut want = Want::default();
        for step in 0..1500 {
            if step % 9 == 0 {
                let way = if runner.pos.ground().length() > 130.0 { -runner.pos.ground().normalized() } else { Vec2::from_angle(rng.range_f32(0.0, std::f32::consts::TAU)) };
                if rng.chance(0.25) || runner.pos.ground().length() > 130.0 {
                    want.go = way;
                }
                want.jump = rng.chance(0.55);
                want.drop = rng.chance(0.04);
            }
            for did in yard.step(&mut runner, want) {
                match did {
                    Did::Vaulted => vaults += 1,
                    Did::WallRan { .. } => walls += 1,
                    Did::Swung { .. } => swings += 1,
                    Did::Kicked => kicks += 1,
                    _ => {}
                }
            }
            if !matches!(runner.mode, Mode::Way { .. }) {
                let mut slim = *runner.body();
                slim.radius *= 0.6;
                assert!(yard.solids.fits(&slim, runner.pos), "in something at step {step}: {runner:?}");
            }
        }
    }
    assert!(vaults > 40 && walls > 60 && swings > 40 && kicks > 15, "{vaults} {walls} {swings} {kicks}");
}

/// Stairs up to the north from y = 0, as the island has them, with room at their top.
fn stairs(count: u32) -> Yard {
    let step = |k: u32| {
        let deep = 4.6 * (count - k) as f32 + 200.0;
        (vec2(0.0, -4.6 * k as f32 - deep / 2.0), vec3(400.0, deep, 2.55 * (k + 1) as f32))
    };
    Yard::of(&(0..count).map(step).collect::<Vec<_>>())
}

#[test]
fn stairs_are_run_up_and_not_vaulted() {
    let yard = stairs(14);
    for (sprint, askew, phase) in [false, true].into_iter().flat_map(|sprint| {
        [-0.9, -0.3, 0.0, 0.1, 0.6].into_iter().flat_map(move |askew| (0..8).map(move |phase| (sprint, askew, phase)))
    }) {
        let way = vec2(askew, -1.0).normalized();
        let want = Want { sprint, ..go(way) };
        let mut runner = stands((way * -(70.0 + phase as f32 * 0.57)).at_height(0.0), way);
        let mut last = runner.clone();
        while runner.pos.y > -75.0 {
            let did = yard.step(&mut runner, want);
            assert!(did.is_empty() && runner.mode == Mode::Ground, "{askew} {phase}: {did:?} {runner:?}");
            assert!(runner.pos.y > -1.0 || speed(&runner) > 0.98 * speed(&last), "{askew} {phase}: slower on them, {runner:?}");
            // Straight on, and never a step to the side.
            let off = (runner.pos - last.pos).ground().dot(way.perpendicular());
            assert!(off.abs() < 0.01, "{askew} {phase}: {off} aside");
            last = runner.clone();
        }
        assert!((runner.pos.z - 2.55 * 14.0).abs() < 0.1, "{runner:?}");
    }
}

#[test]
fn a_jump_on_stairs_is_a_jump_and_a_wall_at_their_top_is_still_gone_over() {
    let yard = stairs(14);
    let mut stumbles = 0;
    for wait in 0..24 {
        let mut runner = stands(vec3(0.0, 40.0, 0.0), NORTH);
        yard.hold(&mut runner, go(NORTH), 52 + wait);
        let did = yard.step(&mut runner, jump(NORTH));
        assert_eq!(did, [Did::Jumped], "{wait}: {runner:?}");
        let mut slow = false;
        for step in 0..60 {
            yard.step(&mut runner, go(NORTH));
            let stops = speed(&runner) < 0.95 * yard.moves.run_speed;
            assert!(!stops || step > 12, "{wait}: into the next step, {runner:?}");
            slow |= stops;
        }
        stumbles += u32::from(slow);
    }
    // Feet that come down just short of a step run into the one after it.
    assert!(stumbles <= 1, "{stumbles} of 24 stumble as they land");
    // Two steps, and a wall on the second that no foot gets on.
    for high in [4.0, 6.0] {
        let yard = Yard::of(&[(vec2(0.0, -50.0), vec3(400.0, 100.0, 2.55)), (vec2(0.0, -52.3), vec3(400.0, 95.4, 5.1)), (vec2(0.0, -20.0), vec3(400.0, 2.0, 5.1 + high))]);
        let mut runner = stands(vec3(0.0, 40.0, 0.0), NORTH);
        let did = yard.hold(&mut runner, go(NORTH), 90);
        assert_eq!(did.iter().filter(|did| matches!(did, Did::Vaulted)).count(), 1, "{high}: {did:?}");
        assert!(runner.pos.y < -25.0);
    }
}

#[test]
fn a_box_met_at_its_very_end_is_still_gone_over() {
    // The middle of the body goes by beside it, and its side does not.
    for (high, press) in [(6.0, false), (10.0, true)] {
        let yard = Yard::of(&[(vec2(0.0, -2.0), vec3(10.0, 4.0, high))]);
        for off in [-5.9, -5.5, -5.1, 0.0, 4.9, 5.1, 5.5, 5.9] {
            let mut runner = stands(vec3(off, 40.0, 0.0), NORTH);
            let mut did = Vec::new();
            let mut pressed = !press;
            for _ in 0..90 {
                let now = !pressed && runner.pos.y < 9.0;
                pressed |= now;
                did.extend(yard.step(&mut runner, if now { jump(NORTH) } else { go(NORTH) }));
                assert!(runner.pos.y > 25.0 || speed(&runner) > 0.95 * yard.moves.run_speed, "{high} high, {off} off: {runner:?}");
            }
            assert!(did.contains(&Did::Vaulted), "{high} high, {off} off: {did:?}");
        }
    }
}
