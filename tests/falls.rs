//! Down on the ground and down from high up: slides, what a landing costs by how far
//! the fall was, the roll that saves one, a body gone limp, and hands that catch on
//! the way down.

use engine::prelude::*;
use parkour::fall::{HIPS, JOINTS, SHOULDERS};
use parkour::geom::Solids;
use parkour::runner::{Did, Mode, RUNNER, Runner, Want};
use parkour::slide::LOW;

mod yard;
use yard::{EAST, NORTH, SOUTH, Yard, drop_with, go, hangs, jump, stands};

const STILL: Want = Want { go: Vec2::ZERO, jump: false, drop: false, sprint: false };

fn speed(runner: &Runner) -> f32 {
    runner.vel.ground().length()
}

/// The ground and blocks by their middles.
fn blocks(list: &[(Vec3, Vec3)]) -> Yard {
    let mut solids = Solids::new();
    solids.add_block(vec3(0.0, 0.0, -5.0), vec3(900.0, 900.0, 10.0), 0.0);
    for (at, size) in list {
        solids.add_block(*at, *size, 0.0);
    }
    Yard::with(solids)
}

/// Something over the way north that begins at y = 0, `deep`, with `gap` under it.
fn over(gap: f32, deep: f32) -> Yard {
    blocks(&[(vec3(0.0, -deep / 2.0, gap + 30.0), vec3(400.0, deep, 60.0))])
}

/// In the air at `at`, facing north and going at `vel`.
fn falling(at: Vec3, vel: Vec3) -> Runner {
    let mut runner = stands(at, NORTH);
    runner.mode = Mode::Air;
    runner.off_ground = 60;
    runner.vel = vel;
    runner
}

/// Runs north from `y` until `until`, pressing nothing.
fn run_to(yard: &Yard, y: f32, until: f32) -> Runner {
    let mut runner = stands(vec3(0.0, y, 0.0), NORTH);
    while runner.pos.y > until {
        yard.step(&mut runner, go(NORTH));
    }
    runner
}

/// Steps from off a height of `high` at a run until its feet are down, with drop held
/// for `held` steps from `before` steps ahead of that. What it did, and the runner.
fn off(high: f32, before: Option<u32>, held: u32, wide: f32) -> (Vec<Did>, Runner) {
    let yard = blocks(&[]);
    let start = || falling(vec3(wide, 300.0, high), (NORTH * 50.0).at_height(0.0));
    let mut runner = start();
    let mut steps = 0;
    while !yard.step(&mut runner, go(NORTH)).iter().any(|did| matches!(did, Did::Landed { .. })) {
        steps += 1;
    }
    let mut runner = start();
    let mut did = Vec::new();
    for step in 0..=steps {
        let drops = before.is_some_and(|before| step + before >= steps && step + before < steps + held);
        did.extend(yard.step(&mut runner, if drops { drop_with(NORTH) } else { go(NORTH) }));
    }
    (did, runner)
}

// Slides.

#[test]
fn a_slide_keeps_a_run_and_loses_it_a_little_at_a_time() {
    let yard = blocks(&[]);
    let mut runner = run_to(&yard, 300.0, 200.0);
    let from = runner.pos;
    assert_eq!(yard.step(&mut runner, drop_with(NORTH)), [Did::Slid]);
    let mut last = speed(&runner);
    assert!(last > 0.98 * yard.moves.run_speed);
    while matches!(runner.mode, Mode::Slide { .. }) {
        assert!(yard.step(&mut runner, drop_with(NORTH)).is_empty());
        assert!(speed(&runner) <= last && speed(&runner) > last - 1.0, "{runner:?}");
        last = speed(&runner);
    }
    let far = (runner.pos - from).length();
    assert!((38.0..50.0).contains(&far), "it slides {far}");
    assert!(runner.mode == Mode::Ground && last > 14.0);
    // Held on after it, the button does not send it down again.
    assert!(yard.hold(&mut runner, drop_with(NORTH), 120).is_empty());
    // A tap is a short one, that costs next to nothing.
    let mut runner = run_to(&yard, 300.0, 200.0);
    yard.step(&mut runner, drop_with(NORTH));
    assert!(yard.hold(&mut runner, go(NORTH), 20).is_empty());
    assert!(runner.mode == Mode::Ground && speed(&runner) > 45.0);
}

#[test]
fn a_slide_goes_under_what_a_run_does_not() {
    for gap in [8.4, 9.0, 10.0, 12.0, 14.0] {
        for deep in [2.0, 8.0, 24.0] {
            let yard = over(gap, deep);
            let mut runner = run_to(&yard, 90.0, 30.0);
            yard.hold(&mut runner, go(NORTH), 90);
            assert!(runner.pos.y > 0.0, "{gap}: a run goes under");
            // Pressed from anywhere in the last 20 units and held until it is through.
            for from in [4, 8, 12, 16, 20] {
                for askew in [-0.4, 0.0, 0.2] {
                    let way = vec2(askew, -1.0).normalized();
                    let mut runner = stands((way * -90.0).at_height(0.0), way);
                    while runner.pos.y > from as f32 {
                        yard.step(&mut runner, go(way));
                    }
                    let mut did = Vec::new();
                    while runner.pos.y > -deep - 3.0 {
                        did.extend(yard.step(&mut runner, drop_with(way)));
                        assert!(speed(&runner) > 13.0, "{gap}, {deep} deep, from {from}: {runner:?}");
                    }
                    assert_eq!(did, [Did::Slid]);
                    yard.hold(&mut runner, go(way), 30);
                    assert!(runner.mode == Mode::Ground && speed(&runner) > 0.9 * yard.moves.run_speed);
                }
            }
        }
    }
}

#[test]
fn under_something_low_one_stays_down_whatever_is_held_and_gets_out() {
    // Longer than any slide.
    let yard = over(9.0, 120.0);
    for (want, least) in [(go(NORTH), 100.0), (STILL, 100.0), (jump(NORTH), 100.0), (drop_with(NORTH), 100.0)] {
        let mut runner = run_to(&yard, 90.0, 8.0);
        yard.hold(&mut runner, drop_with(NORTH), 14);
        for _ in 0..700 {
            yard.step(&mut runner, want);
            let under = runner.pos.y < 2.0 && runner.pos.y > -122.0;
            assert!(!under || matches!(runner.mode, Mode::Slide { .. }), "{want:?}: {runner:?}");
            assert!(yard.solids.fits(&LOW, runner.pos), "{runner:?}");
        }
        assert!(runner.pos.y < -least, "{want:?} is still under it: {runner:?}");
    }
    // And back out the way it came, from where there is no way on.
    let yard = blocks(&[(vec3(0.0, -30.0, 39.0), vec3(400.0, 60.0, 60.0)), (vec3(0.0, -50.0, 10.0), vec3(400.0, 20.0, 20.0))]);
    for want in [go(SOUTH), STILL] {
        let mut runner = run_to(&yard, 90.0, 8.0);
        yard.hold(&mut runner, drop_with(NORTH), 120);
        assert!(runner.pos.y < -30.0);
        for _ in 0..900 {
            yard.step(&mut runner, want);
            if runner.mode == Mode::Ground {
                break;
            }
        }
        assert!(runner.mode == Mode::Ground && runner.pos.y > 0.0, "{want:?}: {runner:?}");
    }
}

#[test]
fn a_slide_joins_up_with_a_jump_a_vault_an_edge_and_a_ledge() {
    // A jump out of it, as high as any, and as fast as it slides.
    let yard = blocks(&[]);
    for wait in [0, 1, 4, 20] {
        let mut runner = run_to(&yard, 300.0, 200.0);
        yard.hold(&mut runner, drop_with(NORTH), wait + 1);
        let (was, mut highest) = (speed(&runner), 0.0_f32);
        let did = yard.step(&mut runner, Want { jump: true, ..drop_with(NORTH) });
        assert_eq!(did, [Did::Jumped], "{wait}");
        for _ in 0..30 {
            yard.step(&mut runner, go(NORTH));
            highest = highest.max(runner.pos.z);
        }
        assert!(highest > 9.0 && speed(&runner) >= was - 0.1);
    }
    // Over a low wall, out of a slide.
    let yard = Yard::of(&[(vec2(0.0, -1.2), vec3(400.0, 2.4, 10.0))]);
    let mut runner = run_to(&yard, 90.0, 24.0);
    yard.hold(&mut runner, drop_with(NORTH), 20);
    let did = yard.step(&mut runner, Want { jump: true, ..drop_with(NORTH) });
    assert_eq!(did, [Did::Vaulted]);
    yard.hold(&mut runner, go(NORTH), 30);
    assert!(runner.pos.y < -10.0 && speed(&runner) > 40.0);
    // Off a roof and on to the next, with hands on its edge once drop is let go.
    let yard = blocks(&[(vec3(0.0, 60.0, 30.0), vec3(200.0, 120.0, 60.0)), (vec3(0.0, -80.0, 30.0), vec3(200.0, 100.0, 60.0))]);
    let mut runner = stands(vec3(0.0, 60.0, 60.0), NORTH);
    let mut did = Vec::new();
    while runner.pos.y > 14.0 {
        did.extend(yard.step(&mut runner, go(NORTH)));
    }
    while runner.mode != Mode::Air {
        did.extend(yard.step(&mut runner, drop_with(NORTH)));
    }
    did.extend(yard.hold(&mut runner, go(NORTH), 60));
    assert!(matches!(did[..], [Did::Slid, Did::Caught { .. }, Did::Climbed { .. }]), "{did:?}");
    // Down to the ground with drop held, one who runs slides on.
    let yard = blocks(&[]);
    let mut runner = run_to(&yard, 300.0, 200.0);
    yard.step(&mut runner, jump(NORTH));
    let did = yard.hold(&mut runner, drop_with(NORTH), 60);
    assert!(matches!(did[..], [Did::Landed { .. }, Did::Slid]), "{did:?}");
}

#[test]
fn at_an_edge_drop_is_what_the_run_says() {
    let yard = blocks(&[(vec3(0.0, 0.0, 30.0), vec3(200.0, 200.0, 60.0))]);
    // Standing at it, and at a run right at it: down to hang.
    let mut runner = stands(vec3(0.0, -96.0, 60.0), NORTH);
    assert_eq!(yard.step(&mut runner, drop_with(Vec2::ZERO)), [Did::Dropped]);
    let mut runner = stands(vec3(0.0, 0.0, 60.0), NORTH);
    while runner.pos.y > -95.0 {
        yard.step(&mut runner, go(NORTH));
    }
    let did = yard.hold(&mut runner, drop_with(NORTH), 40);
    assert_eq!(did, [Did::Dropped]);
    assert!(hangs(&runner));
    // Along it: a slide, and never over it.
    let mut runner = stands(vec3(-60.0, -97.0, 60.0), EAST);
    yard.hold(&mut runner, go(EAST), 30);
    assert_eq!(yard.hold(&mut runner, drop_with(EAST), 60), [Did::Slid]);
    assert_eq!(runner.pos.z, 60.0);
}

#[test]
fn down_a_slope_a_slide_gets_faster_and_up_one_slower() {
    // A ramp of 20 degrees down to the north, 160 long.
    let mut solids = Solids::new();
    solids.add_block(vec3(0.0, 0.0, -5.0), vec3(900.0, 900.0, 10.0), 0.0);
    solids.add_turned_block(vec3(0.0, 0.0, 26.0), vec3(60.0, 160.0, 4.0), Turn3::about(vec3(1.0, 0.0, 0.0), 0.35));
    let yard = Yard::with(solids);
    let slid = |from: f32, way: Vec2| {
        let at = vec2(0.0, from).at_height(120.0);
        let floor = yard.solids.floor(at, 130.0).unwrap().at;
        let mut runner = stands(floor, way);
        yard.hold(&mut runner, go(way), 18);
        yard.step(&mut runner, drop_with(way));
        let mut most = 0.0_f32;
        let mut steps = 0;
        while matches!(runner.mode, Mode::Slide { .. }) && steps < 90 {
            yard.step(&mut runner, drop_with(way));
            most = most.max(speed(&runner));
            steps += 1;
        }
        (steps, most)
    };
    let (_, down) = slid(66.0, NORTH);
    let (steps, up) = slid(-60.0, SOUTH);
    assert!(down > 65.0 && down <= yard.moves.slide_most, "down it gets to {down}");
    assert!(steps < 40 && up <= yard.moves.run_speed, "up it goes on for {steps}");
}

// Landings.

#[test]
fn a_landing_costs_by_how_far_the_fall_was() {
    let moves = Yard::of(&[]).moves;
    let (safe, roll) = (moves.fall_safe, moves.fall_roll);
    for high in [4.0, 20.0, 40.0, safe - 3.0] {
        let (did, runner) = off(high, None, 0, 0.0);
        assert!(matches!(did[..], [Did::Landed { .. }]), "{high}: {did:?}");
        assert!(runner.mode == Mode::Ground && speed(&runner) > 49.0);
    }
    for high in [safe + 3.0, 80.0, roll - 4.0, roll + 3.0, 200.0] {
        let (did, runner) = off(high, None, 0, 0.0);
        assert!(matches!(did[..], [Did::Landed { .. }, Did::Fell]), "{high}: {did:?}");
        assert!(matches!(runner.mode, Mode::Down { .. }));
    }
    // A press in time is a roll, up to where nothing helps.
    for high in [safe + 3.0, 80.0, roll - 4.0] {
        for before in 0..moves.roll_early {
            for held in [1, 4, 30] {
                let (did, runner) = off(high, Some(before), held, 0.0);
                assert!(matches!(did[..], [Did::Landed { .. }, Did::Rolled]), "{high}, {before} before: {did:?}");
                assert!(speed(&runner) > 49.0);
            }
        }
        // Not one that came too early, or a button held all the way.
        for before in [moves.roll_early + 1, 30, 50] {
            let (did, _) = off(high, Some(before), 200, 0.0);
            assert!(did.contains(&Did::Fell), "{high}, {before} before: {did:?}");
        }
    }
    let (did, _) = off(roll + 4.0, Some(6), 4, 0.0);
    assert!(did.contains(&Did::Fell), "{did:?}");
    // From a jump's height the press is a slide, held, and nothing, let go.
    assert!(matches!(off(10.0, Some(6), 30, 0.0).0[..], [Did::Landed { .. }, Did::Slid]));
    assert!(matches!(off(10.0, Some(6), 2, 0.0).0[..], [Did::Landed { .. }]));
}

/// Flat on the air is what one is seen to be only where no press helps: never on the way to such a
/// fall, and never in one that ends well.
#[test]
fn one_is_seen_to_be_lost_only_once_no_roll_saves_it() {
    let yard = blocks(&[]);
    let moves = &yard.moves;
    let mut seen = 0;
    for high in (20..400).step_by(3) {
        for press in [None, Some(3), Some(8), Some(14)] {
            for dives in [false, true] {
                let mut runner = falling(vec3(0.0, 300.0, high as f32), (NORTH * 50.0).at_height(0.0));
                let (mut lost, mut before) = (false, 0.0_f32);
                let mut did = Vec::new();
                for step in 0..400 {
                    let soon = -runner.vel.z * DT * press.map_or(-1.0, |press: i32| press as f32);
                    let want = Want { go: NORTH, jump: false, drop: runner.pos.z < soon, sprint: dives && step > 12 };
                    did = yard.step(&mut runner, want);
                    if did.iter().any(|did| matches!(did, Did::Landed { .. } | Did::Fell)) {
                        break;
                    }
                    let down = -runner.vel.z;
                    let fell = down * down / (2.0 * moves.gravity);
                    assert_eq!(runner.lost, fell > moves.fall_roll, "off {high}, step {step}: it has fallen as from {fell}");
                    assert!(runner.lost || !lost, "off {high}: lost, and then not");
                    (lost, before) = (runner.lost, fell);
                }
                assert!(before > 0.0 && !runner.lost, "off {high}: still lost on the ground");
                if lost {
                    seen += 1;
                    assert!(did.contains(&Did::Fell), "off {high}, a press {press:?} before: lost, and {did:?}");
                }
            }
        }
    }
    assert!(seen > 300, "{seen}");
}

#[test]
fn hands_that_catch_something_and_water_below_are_no_lost_fall() {
    // Lost, and past a wall with an edge to hold.
    let yard = blocks(&[(vec3(0.0, -20.0, 60.0), vec3(200.0, 40.0, 120.0))]);
    let mut runner = falling(vec3(0.0, 5.0, 320.0), vec3(0.0, 0.0, -150.0));
    let (mut lost, mut held) = (false, false);
    for _ in 0..200 {
        // At the wall only once its top is overhead, and else they come down on it.
        let want = if runner.pos.z < 112.0 { go(NORTH) } else { STILL };
        yard.step(&mut runner, want);
        lost |= runner.lost;
        if matches!(runner.mode, Mode::Hang { .. }) {
            held = true;
            assert!(!runner.lost);
            break;
        }
    }
    assert!(lost && held, "lost {lost}, held {held}");
    // Over water it is no such fall, however far, and over a raft on it it is.
    let mut solids = Solids::new();
    solids.add_block(vec3(0.0, 0.0, -21.0), vec3(1200.0, 900.0, 10.0), 0.0);
    solids.add_block(vec3(500.0, 0.0, -4.0), vec3(40.0, 40.0, 8.0), 0.0);
    let yard = Yard::with(solids);
    for (x, falls) in [(450.0, false), (500.0, true), (300.0, true)] {
        let mut runner = falling(vec3(x, 0.0, 250.0), Vec3::ZERO);
        let lost = (0..200).filter(|_| {
            yard.step(&mut runner, STILL);
            runner.lost
        });
        assert_eq!(lost.count() > 0, falls, "at {x}");
    }
}

#[test]
fn water_is_soft_from_any_height() {
    // In the yard it is water past x = 400, and its bed is as deep as the sea's.
    let mut solids = Solids::new();
    solids.add_block(vec3(0.0, 0.0, -21.0), vec3(1200.0, 900.0, 10.0), 0.0);
    let yard = Yard::with(solids);
    for (x, falls) in [(450.0, false), (300.0, true)] {
        let mut runner = falling(vec3(x, 0.0, 250.0), Vec3::ZERO);
        let did = yard.hold(&mut runner, STILL, 200);
        assert_eq!(did.contains(&Did::Fell), falls, "at {x}: {did:?}");
    }
}

#[test]
fn a_roll_goes_on_with_the_speed_and_into_what_comes_next() {
    let yard = blocks(&[]);
    let rolling = |vel: Vec3| {
        let mut runner = falling(vec3(0.0, 300.0, 80.0), vel);
        while runner.mode == Mode::Air {
            let soon = runner.pos.z < 20.0;
            yard.step(&mut runner, if soon { drop_with(NORTH) } else { go(NORTH) });
        }
        assert!(matches!(runner.mode, Mode::Roll { .. }), "{runner:?}");
        runner
    };
    let mut runner = rolling((NORTH * 50.0).at_height(0.0));
    let from = runner.pos;
    for _ in 0..=yard.moves.roll_steps {
        assert!(speed(&runner) > 49.0);
        yard.step(&mut runner, go(NORTH));
    }
    assert!(runner.mode == Mode::Ground && from.y - runner.pos.y > 18.0);
    // A press of jump as it ends is a jump out of it.
    let mut runner = rolling((NORTH * 50.0).at_height(0.0));
    yard.hold(&mut runner, go(NORTH), yard.moves.roll_steps - 4);
    let did = yard.hold(&mut runner, jump(NORTH), 8);
    assert_eq!(did, [Did::Jumped]);
}

#[test]
fn no_one_who_holds_nothing_is_rolled_off_a_roof() {
    let yard = blocks(&[(vec3(0.0, 0.0, 30.0), vec3(40.0, 40.0, 60.0))]);
    for k in 0..24 {
        for x in [-16.0, 0.0, 12.0, 18.0] {
            let mut runner = falling(vec3(x, -x * 0.6, 150.0), Vec3::ZERO);
            runner.heading = k as f32 * 0.26;
            let mut did = Vec::new();
            for _ in 0..160 {
                let soon = runner.mode == Mode::Air && runner.pos.z < 78.0;
                did.extend(yard.step(&mut runner, Want { drop: soon, ..STILL }));
            }
            assert!(did.contains(&Did::Rolled), "{did:?}");
            assert_eq!(runner.pos.z, 60.0, "{runner:?}");
        }
    }
}

#[test]
fn hands_catch_a_ledge_at_the_fastest_fall_from_wherever_it_begins() {
    // A wall 200 high with a sill at 100.
    let yard = Yard::of(&[(vec2(0.0, -50.0), vec3(200.0, 100.0, 200.0)), (vec2(0.0, 1.0), vec3(200.0, 2.0, 100.0))]);
    for down in [40.0, 90.0, 140.0, 180.0, yard.moves.fall_most] {
        for part in 0..40 {
            for out in [4.6, 5.5, 6.5, 8.0, 8.8] {
                let at = vec3(0.0, out, 140.0 + part as f32 * 0.1);
                // Facing it, or turned to it by the stick from any way.
                for (heading, want) in [(NORTH, STILL), (SOUTH, go(NORTH)), (EAST, go(vec2(0.6, -0.8)))] {
                    let mut runner = falling(at, vec3(0.0, 0.0, -down));
                    runner.heading = heading.angle();
                    let mut did = Vec::new();
                    for _ in 0..160 {
                        did.extend(yard.step(&mut runner, want));
                    }
                    // Or on to the sill, where it is no fall to speak of.
                    let fine = did.iter().any(|did| matches!(did, Did::Caught { .. })) || runner.pos.z == 100.0;
                    assert!(fine && !did.contains(&Did::Fell), "at {down}, {out} out, from {}: {did:?}", at.z);
                }
                let mut runner = falling(at, vec3(0.0, 0.0, -down));
                let did = yard.hold(&mut runner, Want { drop: true, ..STILL }, 120);
                assert!(did.contains(&Did::Fell), "drop held catches nothing: {did:?}");
            }
        }
    }
}

// A body gone limp.

/// Something of everything: walls, steps, a slot, a roof with an edge, a ramp.
fn clutter() -> Yard {
    let mut solids = Solids::new();
    solids.add_block(vec3(0.0, 0.0, -5.0), vec3(900.0, 900.0, 10.0), 0.0);
    solids.add_block(vec3(0.0, -60.0, 30.0), vec3(160.0, 60.0, 60.0), 0.0);
    solids.add_block(vec3(0.0, -32.0, 62.5), vec3(160.0, 1.6, 5.0), 0.0);
    solids.add_block(vec3(60.0, 0.0, 10.0), vec3(12.0, 60.0, 20.0), 0.3);
    solids.add_block(vec3(74.0, 4.0, 10.0), vec3(8.0, 60.0, 20.0), 0.3);
    for k in 0..8 {
        solids.add_block(vec3(-60.0 - 5.0 * k as f32, 20.0, 1.3 * (k + 1) as f32), vec3(5.0, 40.0, 2.6 * (k + 1) as f32), 0.0);
    }
    solids.add_turned_block(vec3(0.0, 40.0, 8.0), vec3(40.0, 60.0, 2.0), Turn3::about(vec3(1.0, 0.0, 0.0), 0.5));
    solids.add_block(vec3(10.0, 0.0, 2.0), vec3(3.0, 3.0, 4.0), 0.0);
    Yard::with(solids)
}

#[test]
fn one_who_falls_too_hard_is_soon_up_again_wherever_that_was() {
    let yard = clutter();
    let (mut falls, mut longest, mut furthest) = (0, 0, 0.0_f32);
    for i in -16..16 {
        for j in -14..14 {
            for (turn, fast) in [(0.7, 50.0), (3.9, 25.0), (0.0, 0.0)] {
                let way = Vec2::from_angle(turn + i as f32 * 1.7 + j as f32 * 0.9);
                let mut runner = falling(vec3(i as f32 * 6.1, j as f32 * 6.3, 175.0), (way * fast).at_height(-40.0));
                runner.heading = way.angle();
                let mut down: Option<(u32, Vec3)> = None;
                for step in 0..700 {
                    yard.step(&mut runner, go(if step < 60 { Vec2::ZERO } else { way }));
                    if let (Mode::Down { .. }, Some(limp)) = (runner.mode, &runner.limp) {
                        let (_, from) = *down.get_or_insert((step, runner.pos));
                        furthest = furthest.max((runner.pos - from).ground().length());
                        for (k, p) in limp.at.iter().enumerate() {
                            assert!(p.is_finite() && p.z > -0.1, "joint {k} is at {p:?}");
                        }
                        // It stays a body.
                        let back = limp.at[HIPS[0]] - limp.at[SHOULDERS[0]];
                        assert!((3.0..7.0).contains(&back.length()), "{} long: {limp:?}", back.length());
                    } else if let Some((from, _)) = down
                        && runner.mode == Mode::Ground
                    {
                        falls += 1;
                        longest = longest.max(step - from);
                        break;
                    }
                }
                assert!(down.is_none() || runner.mode == Mode::Ground, "not up: {runner:?}");
                assert!(yard.solids.fits(&RUNNER.body, runner.pos) && runner.limp.is_none() || down.is_none());
            }
        }
    }
    println!("{falls} falls, up in {longest} steps at most, {furthest} units on");
    assert!(falls > 2000 && longest < 260 && furthest < 90.0, "{falls} falls, {longest} steps, {furthest} units");
}

#[test]
fn a_fall_on_open_ground_takes_a_second() {
    let yard = blocks(&[]);
    for fast in [0.0, 20.0, 50.0] {
        for high in [60.0, 100.0, 180.0] {
            let mut runner = falling(vec3(0.0, 200.0, high), (NORTH * fast).at_height(0.0));
            while !matches!(runner.mode, Mode::Down { .. }) {
                yard.step(&mut runner, STILL);
            }
            let mut steps = 0;
            while runner.mode != Mode::Ground {
                yard.step(&mut runner, go(NORTH));
                steps += 1;
            }
            assert!((50..70).contains(&steps), "{steps} steps from {high} at {fast}");
        }
    }
}

#[test]
fn a_limp_body_folds_one_way_and_lies_flat() {
    let yard = blocks(&[]);
    let mut runner = falling(vec3(0.0, 200.0, 100.0), (NORTH * 30.0).at_height(0.0));
    while !matches!(runner.mode, Mode::Down { .. }) {
        yard.step(&mut runner, STILL);
    }
    let start = runner.limp.clone().expect("it is limp");
    let long = |at: &[Vec3; JOINTS], a: usize, b: usize| (at[a] - at[b]).length();
    let mut last = start.clone();
    while matches!(runner.mode, Mode::Down { .. }) {
        yard.step(&mut runner, STILL);
        last = runner.limp.clone().expect("it is limp");
        for (a, b) in [(5, 7), (6, 8), (3, 9), (4, 10), (9, 11), (10, 12)] {
            let (now, was) = (long(&last.at, a, b), long(&start.at, a, b));
            assert!((now - was).abs() < was * 0.35, "bone {a} to {b} is {now} long and was {was}");
        }
    }
    let highest = last.at.iter().map(|p| p.z).fold(0.0, f32::max);
    assert!(highest < 6.5, "it lies {highest} high");
}

#[test]
fn a_fall_of_0_in_the_tuning_takes_the_falls_out() {
    let mut yard = blocks(&[]);
    yard.moves.fall_safe = 0.0;
    let mut runner = falling(vec3(0.0, 0.0, 250.0), Vec3::ZERO);
    let did = yard.hold(&mut runner, STILL, 200);
    assert!(matches!(did[..], [Did::Landed { .. }]), "{did:?}");
}

#[test]
fn no_fall_past_saving_ends_well_from_any_height() {
    let yard = blocks(&[]);
    // By a tenth of a unit, since what a step ends in depends on how deep it goes.
    for tenth in 1160..4000 {
        let mut runner = falling(vec3(0.0, 300.0, tenth as f32 * 0.1), (NORTH * 50.0).at_height(0.0));
        for _ in 0..400 {
            let did = yard.step(&mut runner, go(NORTH));
            assert!(runner.pos.z > -0.01, "off {tenth} tenths: into the ground, {}", runner.pos.z);
            if !did.is_empty() {
                assert!(did.contains(&Did::Fell), "off {tenth} tenths: {did:?}");
                break;
            }
        }
        assert!(runner.mode != Mode::Air, "off {tenth} tenths: it never came down");
    }
}
