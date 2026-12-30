//! Head first and feet first: the dive through what a jump does not fit through, the roll
//! it wants and what comes of none, the way out of any gap it ends in, and the way under a
//! bar.

use engine::prelude::*;
use parkour::dive::{DIVE, FLAT};
use parkour::geom::Solids;
use parkour::runner::{Did, Mode, RUNNER, Runner, Want};
use parkour::town::town;
use parkour::under::MID;
use parkour::{Tuning, World};

mod yard;
use yard::{EAST, NORTH, SOUTH, Yard, go, stands};

const STILL: Want = Want { go: Vec2::ZERO, jump: false, drop: false, sprint: false };

/// The ground and blocks by their middles.
fn blocks(list: &[(Vec3, Vec3)]) -> Yard {
    let mut solids = Solids::new();
    solids.add_block(vec3(0.0, 0.0, -5.0), vec3(900.0, 900.0, 10.0), 0.0);
    for (at, size) in list {
        solids.add_block(*at, *size, 0.0);
    }
    Yard::with(solids)
}

/// A wall over the way north that begins at y = 0, `deep`, with a slot in it `gap` high
/// from `sill` up.
fn slot(sill: f32, gap: f32, deep: f32) -> Yard {
    blocks(&[
        (vec3(0.0, -deep / 2.0, sill / 2.0), vec3(200.0, deep, sill)),
        (vec3(0.0, -deep / 2.0, sill + gap + 30.0), vec3(200.0, deep, 60.0)),
    ])
}

/// What one does who runs north, jumps, dives and rolls: from where, and each press by how
/// many steps after the one before.
#[derive(Clone, Copy)]
struct Goes {
    from: f32,
    jump: f32,
    dive: Option<u32>,
    roll: Option<u32>,
    sprint: bool,
}

const RUNS: Goes = Goes { from: 60.0, jump: 0.0, dive: None, roll: None, sprint: false };

/// Goes, until feet are on the ground again. What it did, where it landed, and the runner.
fn goes(yard: &Yard, by: Goes) -> (Vec<Did>, Vec3, Runner) {
    let top = yard.solids.floor(vec3(0.0, by.from, 400.0), 500.0).expect("there is ground").at;
    let mut runner = stands(top, NORTH);
    let (mut did, mut jumped, mut landed) = (Vec::new(), None, None);
    for step in 0..900_u32 {
        if jumped.is_none() && runner.pos.y <= by.jump {
            jumped = Some(step);
        }
        let since = jumped.map(|at| step - at);
        let at = |press: Option<u32>, long: u32| since.zip(press).is_some_and(|(since, press)| (press..press + long).contains(&since));
        // One who sprints lets go of it a little before the tap.
        let held = by.sprint && !since.zip(by.dive).is_some_and(|(since, dive)| since + 3 > dive);
        let want = Want {
            go: NORTH,
            jump: since.is_some_and(|since| since < 3),
            drop: at(by.dive.zip(by.roll).map(|(dive, roll)| dive + roll), 4),
            sprint: held || at(by.dive, 4),
        };
        let now = yard.step(&mut runner, want);
        if landed.is_none() && now.iter().any(|did| matches!(did, Did::Landed { .. })) {
            landed = Some(runner.pos);
        }
        did.extend(now);
        if (landed.is_some() || since.is_some_and(|since| since > 12)) && runner.mode == Mode::Ground {
            break;
        }
    }
    (did, landed.unwrap_or(runner.pos), runner)
}

fn rolled(did: &[Did]) -> bool {
    did.contains(&Did::Rolled)
}

// The dive.

#[test]
fn a_dive_is_a_fresh_press_of_sprint_in_the_air() {
    let yard = blocks(&[]);
    // Not sprint held into the jump, nor one pressed with it or right after.
    for sprint in [false, true] {
        assert!(!goes(&yard, Goes { sprint, ..RUNS }).0.contains(&Did::Dived));
    }
    for (dive, dives) in [(0, false), (3, false), (8, true), (14, true), (22, true)] {
        for sprint in [false, true] {
            let did = goes(&yard, Goes { dive: Some(dive), sprint, ..RUNS }).0;
            assert_eq!(did.contains(&Did::Dived), dives, "{dive} steps after the jump: {did:?}");
        }
    }
    // With the ground right there it is for the sprint that comes.
    let did = goes(&yard, Goes { dive: Some(34), ..RUNS }).0;
    assert!(!did.contains(&Did::Dived) && !did.contains(&Did::Fell), "{did:?}");
    // And on the ground it is a sprint.
    let mut runner = stands(vec3(0.0, 60.0, 0.0), NORTH);
    yard.hold(&mut runner, go(NORTH), 30);
    assert!(yard.hold(&mut runner, Want { sprint: true, ..go(NORTH) }, 30).is_empty());
}

#[test]
fn a_dive_gets_no_one_further_than_the_jump_it_is_made_from() {
    let yard = blocks(&[]);
    for sprint in [false, true] {
        let jump = goes(&yard, Goes { sprint, ..RUNS }).1;
        for dive in 6..34 {
            let (did, end, _) = goes(&yard, Goes { dive: Some(dive), roll: Some(8), sprint, ..RUNS });
            if did.contains(&Did::Dived) {
                assert!(end.y > jump.y - 1.0, "a dive {dive} steps in gets to {} and a jump to {}", end.y, jump.y);
            }
        }
    }
    // Over a gap to a roof as high, or higher or lower, hands and feet together do better.
    for up in [-20.0, 0.0, 8.0, 12.0] {
        for sprint in [false, true] {
            let far = |dives: bool| {
                let mut far = 0;
                for gap in 20..100 {
                    let long = 60.0 + up;
                    let yard = blocks(&[
                        (vec3(0.0, 100.0, 30.0), vec3(200.0, 200.0, 60.0)),
                        (vec3(0.0, -(gap as f32) - 100.0, long / 2.0), vec3(200.0, 200.0, long)),
                    ]);
                    let made = |dive: Option<u32>| {
                        let runner = goes(&yard, Goes { jump: 1.0, dive, roll: dive.map(|_| 12), sprint, ..RUNS }).2;
                        runner.pos.z > long - 20.0
                    };
                    if if dives { (6..40).step_by(2).any(|dive| made(Some(dive))) } else { made(None) } {
                        far = gap;
                    }
                }
                far
            };
            let (dive, jump) = (far(true), far(false));
            assert!(dive <= jump, "{up} up, sprint {sprint}: {dive} by a dive and {jump} by a jump");
        }
    }
}

/// The share of goes that get through to the far side, over where the jump is and when the
/// press is.
fn through(yard: &Yard, deep: f32, sprint: bool, dives: bool) -> f32 {
    let (mut all, mut made) = (0, 0);
    for jump in (6..34).step_by(2) {
        for dive in (6..22).step_by(2) {
            let by = Goes { jump: jump as f32, dive: dives.then_some(dive), roll: Some(16), sprint, ..RUNS };
            let (did, _, runner) = goes(yard, by);
            assert!(runner.mode == Mode::Ground, "{jump} {dive}: {runner:?} {did:?}");
            all += 1;
            made += u32::from(runner.pos.y < -deep);
        }
    }
    made as f32 / all as f32
}

#[test]
fn a_dive_goes_through_what_a_jump_does_not() {
    for deep in [2.0, 20.0] {
        for sprint in [false, true] {
            for (gap, least) in [(5.0, 0.2), (6.0, 0.6), (7.0, 0.65), (10.0, 0.6)] {
                let yard = slot(12.0, gap, deep);
                let dives = through(&yard, deep, sprint, true);
                assert!(dives > least, "a gap of {gap}, {deep} deep, sprint {sprint}: {dives}");
                assert_eq!(through(&yard, deep, sprint, false), 0.0, "a jump gets through {gap}");
            }
        }
    }
    // As wide as that is enough as well, between two posts that a body would fit between.
    let window = |wide: f32| {
        let post = |side: f32| (vec3(side * (wide / 2.0 + 20.0), -1.0, 40.0), vec3(40.0, 2.0, 80.0));
        blocks(&[post(-1.0), post(1.0), (vec3(0.0, -1.0, 6.0), vec3(200.0, 2.0, 12.0)), (vec3(0.0, -1.0, 49.0), vec3(200.0, 2.0, 60.0))])
    };
    assert!(through(&window(5.2), 2.0, false, true) > 0.5);
    // And what is less than a body is thick lets no one through.
    assert_eq!(through(&slot(12.0, 4.0, 2.0), 2.0, true, true), 0.0);
}

#[test]
fn a_dive_comes_out_of_a_gap_as_fast_as_it_went_in() {
    for deep in [2.0, 12.0, 20.0] {
        let best = (10..80).map(|roll| goes(&slot(12.0, 7.0, deep), Goes { jump: 16.0, dive: Some(10), roll: Some(roll), ..RUNS }))
            .filter(|(did, ..)| rolled(did)).map(|(.., runner)| runner.vel.length()).fold(0.0, f32::max);
        assert!(best > 0.6 * 50.0, "{deep} deep: {best}");
    }
}

#[test]
fn a_dive_wants_a_roll_and_is_a_fall_on_the_face_without() {
    let yard = blocks(&[]);
    let press = |roll: Option<u32>| goes(&yard, Goes { dive: Some(10), roll, ..RUNS }).0;
    assert!(press(None).contains(&Did::Fell));
    // Any time in the last third of a second, and not before.
    let made: Vec<u32> = (0..34).filter(|&roll| rolled(&press(Some(roll)))).collect();
    assert!(made.len() == 18 && made[17] - made[0] == 17, "{made:?}");
    // From higher up the limits of a fall are as they are: with a roll to 14 meters, and
    // past that nothing helps.
    for (high, saves) in [(24.0, true), (48.0, true), (72.0, true), (94.0, true), (120.0, false), (200.0, false)] {
        let yard = blocks(&[(vec3(0.0, 100.0, high / 2.0), vec3(400.0, 200.0, high))]);
        let of = |roll| goes(&yard, Goes { jump: 0.5, dive: Some(8), roll, ..RUNS }).0;
        assert!(of(None).contains(&Did::Fell), "{high}");
        assert_eq!((20..160).any(|roll| rolled(&of(Some(roll)))), saves, "{high}");
    }
    // Water is soft.
    let mut runner = stands(vec3(420.0, 0.0, -12.0), NORTH);
    runner.mode = Mode::Dive { step: 0, from: runner.pos, near: runner.pos, held: 0 };
    runner.pos.z = 30.0;
    let mut solids = Solids::new();
    solids.add_block(vec3(420.0, 0.0, -20.0), vec3(100.0, 300.0, 10.0), 0.0);
    let did = Yard::with(solids).hold(&mut runner, go(NORTH), 60);
    assert!(!did.contains(&Did::Fell) && runner.mode == Mode::Ground, "{did:?} {runner:?}");
}

#[test]
fn hands_and_feet_hold_nothing_in_a_dive() {
    // Into a wall one could hang from, past a bar one could swing on, and by a wall.
    let wall = blocks(&[(vec3(0.0, -20.0, 10.0), vec3(200.0, 40.0, 20.0))]);
    let bar = blocks(&[(vec3(0.0, -8.0, 21.0), vec3(60.0, 1.4, 1.4))]);
    let side = blocks(&[(vec3(8.0, -30.0, 40.0), vec3(10.0, 120.0, 80.0))]);
    for (yard, name) in [(&wall, "a wall"), (&bar, "a bar"), (&side, "a wall beside")] {
        for jump in [8.0, 14.0, 20.0] {
            let did = goes(yard, Goes { jump, dive: Some(7), ..RUNS }).0;
            let from = did.iter().position(|did| *did == Did::Dived).expect("it dives");
            let held = did[from..].iter().any(|did| matches!(did, Did::Caught { .. } | Did::Climbed { .. } | Did::Swung { .. } | Did::WallRan { .. } | Did::Vaulted));
            assert!(!held, "{name}: {did:?}");
        }
    }
    // Head on into it one is thrown down, and up again.
    let (did, _, runner) = goes(&wall, Goes { jump: 14.0, dive: Some(7), ..RUNS });
    assert!(did.contains(&Did::Fell) && did.contains(&Did::GotUp) && runner.pos.y > 0.0, "{did:?}");
}

#[test]
fn a_dive_turns_far_less_than_a_jump() {
    let yard = blocks(&[]);
    let turned = |dives: bool| {
        let mut runner = stands(vec3(0.0, 60.0, 0.0), NORTH);
        yard.hold(&mut runner, go(NORTH), 40);
        yard.step(&mut runner, Want { jump: true, ..go(NORTH) });
        yard.hold(&mut runner, go(NORTH), 8);
        yard.hold(&mut runner, Want { sprint: dives, ..go(EAST) }, 20);
        runner.vel.ground().normalized().dot(EAST)
    };
    assert!(turned(true) < 0.25 && turned(false) > 0.45, "{} and {}", turned(true), turned(false));
}

/// Steps on with `want` until it stands, and says how long that took.
fn stands_up(yard: &Yard, runner: &mut Runner, want: Want, most: u32) -> Option<u32> {
    (0..most).find(|_| {
        yard.step(runner, want);
        let slim = parkour::geom::Body { radius: runner.body().radius * 0.6, ..*runner.body() };
        let through = matches!(runner.mode, Mode::Down { .. } | Mode::Way { .. } | Mode::Vault { .. });
        assert!(through || yard.solids.fits(&slim, runner.pos), "it is in something: {runner:?}");
        matches!(runner.mode, Mode::Ground | Mode::Hang { .. })
    })
}

#[test]
fn one_who_ends_in_a_small_gap_gets_out_of_it_whatever_is_held() {
    // A long slot, one with a wall at its end, and a hole high up in a wall.
    let long = slot(12.0, 5.0, 90.0);
    let ends = blocks(&[
        (vec3(0.0, -30.0, 6.0), vec3(200.0, 60.0, 12.0)),
        (vec3(0.0, -30.0, 47.0), vec3(200.0, 60.0, 60.0)),
        (vec3(0.0, -40.0, 40.0), vec3(200.0, 20.0, 80.0)),
    ]);
    let low = slot(0.05, 5.0, 60.0);
    let high = slot(60.0, 6.0, 3.0);
    for (yard, at, name) in [(&long, vec3(0.0, -4.0, 12.6), "long"), (&ends, vec3(0.0, -4.0, 12.6), "ends"), (&low, vec3(0.0, -4.0, 0.4), "low"), (&high, vec3(0.0, -1.5, 60.4), "high")] {
        for fast in [50.0, 20.0, 5.0] {
            for want in [STILL, go(NORTH), go(SOUTH), go(EAST * 0.7 + NORTH * 0.7), Want { drop: true, ..go(NORTH) }, Want { jump: true, ..STILL }] {
                let mut runner = stands(at, NORTH);
                runner.mode = Mode::Dive { step: 5, from: vec3(0.0, 20.0, at.z), near: at, held: 0 };
                runner.vel = (NORTH * fast).at_height(-10.0);
                // One who holds north against the wall at the end lies there until they turn.
                let stays = name == "ends" && want.go.dot(NORTH) > 0.5;
                let up = stands_up(yard, &mut runner, want, 900);
                assert!(up.is_some() || stays, "{name}, at {fast}, {want:?}: {runner:?}");
                if stays && up.is_none() {
                    assert!(stands_up(yard, &mut runner, go(SOUTH), 400).is_some(), "{name}: {runner:?}");
                }
            }
        }
    }
}

#[test]
fn no_dive_holds_anyone_whatever_it_goes_into() {
    // Into heaps of blocks of every size, from every side and height, with things held.
    let mut rng = Rng::new(5);
    let (mut dives, mut lies, mut falls, mut longest) = (0, 0, 0, 0);
    for _ in 0..60 {
        let list: Vec<(Vec3, Vec3)> = (0..26)
            .map(|_| {
                let at = vec3(rng.range_f32(-34.0, 34.0), rng.range_f32(-34.0, 34.0), rng.range_f32(0.0, 34.0));
                (at, vec3(rng.range_f32(1.5, 26.0), rng.range_f32(1.5, 26.0), rng.range_f32(1.5, 14.0)))
            })
            .collect();
        let yard = blocks(&list);
        for _ in 0..60 {
            let at = vec3(rng.range_f32(-40.0, 40.0), rng.range_f32(-40.0, 40.0), rng.range_f32(0.0, 50.0));
            if !yard.solids.fits(&RUNNER.body, at) {
                continue;
            }
            let way = Vec2::from_angle(rng.range_f32(0.0, std::f32::consts::TAU));
            let mut runner = stands(at, way);
            runner.mode = Mode::Air;
            runner.off_ground = 60;
            runner.vel = (way * rng.range_f32(0.0, 70.0)).at_height(rng.range_f32(-160.0, 50.0));
            let mut did = yard.step(&mut runner, Want { sprint: true, ..go(way) });
            if !did.contains(&Did::Dived) {
                continue;
            }
            dives += 1;
            let mut want = go(way);
            let mut took = None;
            for step in 0..1200 {
                if step % 40 == 0 {
                    want = Want { go: if rng.chance(0.3) { Vec2::ZERO } else { Vec2::from_angle(rng.range_f32(0.0, std::f32::consts::TAU)) }, drop: rng.chance(0.3), jump: false, sprint: rng.chance(0.3) };
                }
                lies += u32::from(matches!(runner.mode, Mode::Crawl { .. }));
                did.extend(yard.step(&mut runner, want));
                if matches!(runner.mode, Mode::Ground | Mode::Hang { .. } | Mode::Swing { .. }) {
                    took = Some(step);
                    break;
                }
            }
            falls += u32::from(did.contains(&Did::Fell));
            let took = took.unwrap_or_else(|| panic!("held: {runner:?}, {did:?}"));
            longest = longest.max(took);
        }
    }
    println!("{dives} dives, {falls} falls, {lies} steps on their front, {longest} steps the longest");
    assert!(dives > 1500 && falls > 500 && lies > 40);
}

#[test]
fn the_ball_of_a_dive_is_in_the_body_that_stands_and_on_the_ground_there_is_less_of_it() {
    const {
        let stood = RUNNER.body;
        assert!(DIVE.height + parkour::dive::LIFTS < stood.height && DIVE.radius <= stood.radius);
        assert!(DIVE.lift + parkour::dive::LIFTS > stood.lift);
        assert!(FLAT.radius < DIVE.radius && FLAT.height < DIVE.height);
        assert!(MID.height < stood.height && MID.lift > stood.lift && MID.radius <= stood.radius);
    }
}

// Under a bar.

/// A bar over the way north at y = 0 with its top at `top`, and a wall under it up to
/// `sill`.
fn bar(top: f32, sill: f32) -> Yard {
    let mut list = vec![(vec3(0.0, -0.7, top - 0.7), vec3(60.0, 1.4, 1.4))];
    if sill > 0.0 {
        list.push((vec3(0.0, -0.7, sill / 2.0), vec3(60.0, 1.4, sill)));
    }
    blocks(&list)
}

/// Runs north, jumps `jump` off the bar and presses drop `drop` steps later.
fn ducks(yard: &Yard, jump: f32, drop: Option<u32>, sprint: bool) -> (Vec<Did>, Runner) {
    let mut runner = stands(vec3(0.0, 60.0, 0.0), NORTH);
    let (mut did, mut jumped) = (Vec::new(), None);
    for step in 0..260_u32 {
        if jumped.is_none() && runner.pos.y <= jump {
            jumped = Some(step);
        }
        let since = jumped.map(|at| step - at);
        let want = Want {
            go: NORTH,
            jump: since.is_some_and(|since| since < 3),
            drop: since.zip(drop).is_some_and(|(since, drop)| (drop..drop + 4).contains(&since)),
            sprint,
        };
        did.extend(yard.step(&mut runner, want));
        let slim = parkour::geom::Body { radius: runner.body().radius * 0.6, ..*runner.body() };
        assert!(matches!(runner.mode, Mode::Way { .. } | Mode::Vault { .. } | Mode::Down { .. }) || yard.solids.fits(&slim, runner.pos), "{runner:?}");
        if runner.pos.y < -40.0 || since.is_some_and(|since| since > 90) {
            break;
        }
    }
    (did, runner)
}

#[test]
fn drop_pressed_at_a_bar_is_the_way_under_it() {
    // The top of the bar and what is below it: the gap is what is between, less the bar.
    for (top, sill) in [(14.0, 0.0), (14.0, 6.0), (16.0, 8.0), (18.0, 10.0), (20.0, 12.0), (22.0, 0.0), (18.0, 11.4)] {
        let yard = bar(top, sill);
        for sprint in [false, true] {
            let (mut most, mut all, mut made) = (0, 0, 0);
            for jump in [10.0, 12.0, 14.0, 16.0, 18.0, 20.0] {
                let mut row = 0;
                for drop in 2..20 {
                    let (did, runner) = ducks(&yard, jump, Some(drop), sprint);
                    all += 1;
                    if did.contains(&Did::WentUnder) {
                        (made, row) = (made + 1, row + 1);
                        assert!(runner.pos.y < -8.0 && !did.contains(&Did::Fell), "{top} over {sill}: {did:?} {runner:?}");
                        assert!(runner.mode != Mode::Ground || runner.vel.length() > 45.0, "it is slowed: {runner:?}");
                    }
                }
                most = most.max(row);
            }
            // From somewhere a press at any of several steps does it.
            assert!(most >= 8, "a bar at {top} over {sill}, sprint {sprint}: {made} of {all}, {most} at best");
        }
    }
}

/// Runs north and jumps `jump` off the bar, with drop held for `long` steps from `press` steps
/// after the jump, or before it. What it did till it was under the bar, or a second later.
fn presses(yard: &Yard, jump: f32, (press, long): (i32, i32), sprint: bool) -> Vec<Did> {
    // A step of it is from where the jump is made by one who holds nothing.
    let free = blocks(&[]);
    let mut runner = stands(vec3(0.0, 60.0, 0.0), NORTH);
    let mut at = 0;
    while runner.pos.y > jump {
        free.step(&mut runner, Want { sprint, ..go(NORTH) });
        at += 1;
    }
    let mut runner = stands(vec3(0.0, 60.0, 0.0), NORTH);
    let mut did = Vec::new();
    for since in -at..60 {
        let drop = (press..press + long).contains(&since);
        did.extend(yard.step(&mut runner, Want { go: NORTH, jump: (0..4).contains(&since), drop, sprint }));
        if did.contains(&Did::WentUnder) {
            break;
        }
    }
    did
}

/// What the owner ran into, 2026-12-30: a press a little too early or late was a wall.
#[test]
fn a_press_at_a_bar_may_be_a_little_off() {
    let under = |yard: &Yard, jump: f32, press: (i32, i32), sprint: bool| presses(yard, jump, press, sprint).contains(&Did::WentUnder);
    for (top, sill) in [(15.6, 6.0), (16.0, 6.0), (16.5, 8.0), (17.0, 8.0)] {
        let yard = bar(top, sill);
        for sprint in [false, true] {
            let says = |what: &str, jump: f32| format!("{what}, a bar at {top} over {sill}, {jump} off, sprint {sprint}");
            for jump in [10.0, 14.0, 18.0] {
                // Both buttons at once, and drop a little first.
                for press in -3..=1 {
                    assert!(under(&yard, jump, (press, 30), sprint), "{}", says(&format!("a press at {press}"), jump));
                }
                // But a slide that was there before the jump is one.
                assert!(!under(&yard, jump, (-6, 30), sprint) && !under(&yard, jump, (-6, 5), sprint), "{}", says("a slide", jump));
            }
            // Far off, by one who holds it till they are there.
            for jump in [22.0, 26.0] {
                for press in 0..12 {
                    assert!(under(&yard, jump, (press, 40), sprint), "{}", says(&format!("held from {press}"), jump));
                }
            }
            // Up against the wall: some steps longer than it takes to get there.
            for jump in [8.0, 12.0] {
                let there = ((jump - 3.0) / if sprint { 68.0 * DT } else { 50.0 * DT }) as i32;
                for press in there..there + 6 {
                    assert!(under(&yard, jump, (press, 5), sprint), "{}", says(&format!("a press at {press}, there at {there}"), jump));
                }
                assert!(!under(&yard, jump, (there + 24, 5), sprint), "{}", says("much too late", jump));
            }
        }
    }
}

#[test]
fn a_slide_off_an_edge_goes_under_no_bar() {
    // Down a step too low to hang from, with a bar over the lower floor.
    let yard = blocks(&[(vec3(0.0, 50.0, 4.0), vec3(60.0, 60.0, 8.0)), (vec3(0.0, 9.0, 19.3), vec3(60.0, 1.4, 1.4))]);
    let mut slid = 0;
    for sprint in [false, true] {
        for tenth in 200..300 {
            let mut runner = stands(vec3(0.0, 70.0, 8.0), NORTH);
            let mut did = Vec::new();
            for _ in 0..120 {
                let drop = runner.pos.y < tenth as f32 / 10.0;
                did.extend(yard.step(&mut runner, Want { drop, sprint, ..go(NORTH) }));
            }
            if did.first() == Some(&Did::Slid) {
                slid += 1;
                assert!(!did.contains(&Did::WentUnder), "{tenth}: {did:?}");
            }
        }
    }
    assert!(slid > 100, "{slid}");
}

#[test]
fn a_bar_with_no_way_under_it_or_no_press_is_what_it_was() {
    let went = |yard: &Yard, press: bool| {
        (8..24).step_by(2).any(|jump| (2..20).any(|drop| ducks(yard, jump as f32, press.then_some(drop), false).0.contains(&Did::WentUnder)))
    };
    // A gap less than a body is thick, and a wall with a top like a bar's.
    assert!(!went(&bar(16.0, 10.4), true));
    assert!(!went(&blocks(&[(vec3(0.0, -0.7, 8.0), vec3(60.0, 1.4, 16.0))]), true));
    // A wall right behind it.
    assert!(!went(&blocks(&[(vec3(0.0, -0.7, 15.0), vec3(60.0, 1.4, 1.4)), (vec3(0.0, -7.0, 20.0), vec3(60.0, 4.0, 40.0))]), true));
    // With no press hands take a high one and swing.
    let high = bar(21.0, 0.0);
    assert!(!went(&high, false) && went(&high, true));
    assert!((8..24).any(|jump| ducks(&high, jump as f32, None, false).0.iter().any(|did| matches!(did, Did::Swung { .. }))));
}

#[test]
fn on_a_bar_drop_lets_go_and_on_the_ground_it_slides_as_before() {
    let high = bar(21.0, 0.0);
    let mut runner = stands(vec3(0.0, 60.0, 0.0), NORTH);
    let mut jumped = false;
    for _ in 0..200 {
        jumped |= runner.pos.y < 14.0;
        yard_step(&high, &mut runner, jumped);
        if matches!(runner.mode, Mode::Swing { .. }) {
            break;
        }
    }
    assert!(matches!(runner.mode, Mode::Swing { .. }), "{runner:?}");
    assert_eq!(high.step(&mut runner, Want { drop: true, ..go(NORTH) }), [Did::Dropped]);
    assert!(!high.hold(&mut runner, go(NORTH), 20).contains(&Did::WentUnder));
    // Along the ground, under a bar no run fits under.
    let low = bar(12.0, 0.0);
    let mut runner = stands(vec3(0.0, 60.0, 0.0), NORTH);
    while runner.pos.y > 14.0 {
        low.step(&mut runner, go(NORTH));
    }
    let did = low.hold(&mut runner, Want { drop: true, ..go(NORTH) }, 40);
    assert_eq!(did, [Did::Slid]);
    assert!(runner.pos.y < -4.0);
}

fn yard_step(yard: &Yard, runner: &mut Runner, jump: bool) {
    yard.step(runner, Want { jump, ..go(NORTH) });
}

// In the game.

#[test]
fn the_dive_and_the_way_under_are_on_the_buttons_and_the_hints_say_so() {
    let script = Script::parse_for::<World>("up:60 up+a:3 up:7 up+sprint:3 up:10 up+drop:6 up:60").expect("a valid script");
    let mut world = World::new(1, Tuning { start: parkour::Start::Street, ..Tuning::default() });
    let (mut events, mut said) = (Vec::new(), Vec::new());
    for frame in 0..script.len() {
        world.step(&script.input_at(frame), &mut events);
        let mut d = DrawList::new();
        world.draw(&mut d);
        let text = format!("{d:?}");
        let mode = &world.seat(0).expect("a player").runner.mode;
        said.push((matches!(mode, Mode::Air), matches!(mode, Mode::Dive { .. }), text.contains("dive"), text.contains("roll")));
    }
    let does = |name: &str| events.iter().any(|event| serde_json::to_string(event).expect("it is data").contains(name));
    assert!(does("\"dived\"") && does("\"rolled\"") && !does("\"fell\""), "{events:?}");
    assert!(said.iter().any(|(air, _, dive, _)| *air && *dive), "no hint of the dive in the air");
    assert!(said.iter().filter(|(_, dives, ..)| *dives).all(|(.., roll)| *roll), "a dive says what it wants");
}

#[test]
fn no_dive_holds_anyone_anywhere_on_the_island() {
    // Off everything a runner gets to stand on, seen from above, each way round.
    let (town, moves) = (town(), Tuning::default().moves);
    let (mut dives, mut lies, mut longest) = (0, 0, (0, Vec3::ZERO));
    let mut rng = Rng::new(9);
    for _ in 0..24_000 {
        let over = vec3(rng.range_f32(-800.0, 800.0), rng.range_f32(-560.0, 560.0), 260.0);
        // The highest thing there, or what is under it.
        let Some(mut top) = town.solids.floor(over, 300.0) else {
            continue;
        };
        if rng.chance(0.4) && let Some(next) = town.solids.floor(top.at - vec3(0.0, 0.0, 1.0), 300.0) {
            top = next;
        }
        if !town.solids.fits(&RUNNER.body, top.at) || top.at.z.abs() < 0.5 && town.ledges.near(top.at.ground(), 24.0).is_empty() {
            continue;
        }
        let way = Vec2::from_angle(rng.range_f32(0.0, std::f32::consts::TAU));
        let mut runner = stands(top.at, way);
        runner.vel = (way * rng.range_f32(20.0, 68.0)).at_height(0.0);
        let mut did = Vec::new();
        let dive = rng.range_i32(8, 26) as u32;
        let mut want = go(way);
        let mut done = None;
        for step in 0..1500 {
            let mut now = if step < 40 { go(way) } else { want };
            (now.jump, now.sprint) = (step < 3, (dive..dive + 4).contains(&step));
            now.drop |= step == dive + 16;
            if step % 60 == 0 {
                want = Want { go: if rng.chance(0.3) { Vec2::ZERO } else { Vec2::from_angle(rng.range_f32(0.0, std::f32::consts::TAU)) }, drop: rng.chance(0.2), ..STILL };
            }
            runner.step(town.place(), &moves, now, &mut did);
            lies += u32::from(matches!(runner.mode, Mode::Crawl { .. }));
            if step > dive && matches!(runner.mode, Mode::Ground | Mode::Hang { .. } | Mode::Swing { .. }) || runner.pos.z < -60.0 {
                done = Some(step);
                break;
            }
        }
        if !did.contains(&Did::Dived) {
            continue;
        }
        dives += 1;
        let done = done.unwrap_or_else(|| panic!("held, from {:?} {way:?}: {runner:?} {did:?}", top.at));
        if done > longest.0 {
            longest = (done, runner.pos);
        }
    }
    println!("{dives} dives, {lies} steps on their front, the longest {longest:?}");
    assert!(dives > 5000);
}

#[test]
fn a_way_under_anything_on_the_island_ends_with_room_to_stand() {
    let (town, moves) = (town(), Tuning::default().moves);
    let mut unders = 0;
    for (id, ledge) in town.ledges.iter() {
        for share in [0.2, 0.5, 0.8] {
            let p = ledge.at(ledge.length * share);
            for low in [6.0, 9.0, 12.0, 15.0, 18.0] {
                for askew in [-0.5, 0.0, 0.5] {
                    let way = Vec2::from_angle((-ledge.out).angle() + askew);
                    let at = p.ground().at_height(p.z - low) - (way * 7.0).at_height(0.0);
                    if !town.solids.fits(&RUNNER.body, at) {
                        continue;
                    }
                    let mut runner = stands(at, way);
                    (runner.mode, runner.off_ground, runner.vel) = (Mode::Air, 60, (way * 55.0).at_height(5.0));
                    let mut did = Vec::new();
                    runner.step(town.place(), &moves, Want { drop: true, ..go(way) }, &mut did);
                    if !did.contains(&Did::WentUnder) {
                        continue;
                    }
                    unders += 1;
                    while matches!(runner.mode, Mode::Under { .. }) {
                        runner.step(town.place(), &moves, go(way), &mut did);
                    }
                    assert!(town.solids.fits(&RUNNER.body, runner.pos), "ledge {id}: {runner:?}");
                }
            }
        }
    }
    println!("{unders} ways under a bar");
    assert!(unders > 300);
}

#[test]
fn past_what_a_roll_takes_the_hints_say_to_reach_and_not_to_roll() {
    let mut world = World::new(1, Tuning { start: parkour::Start::Street, ..Tuning::default() });
    world.seats[0].as_mut().expect("a player").runner.pos.z += 150.0;
    let (mut rolls, mut reaches) = (0, 0);
    for _ in 0..120 {
        world.step(&Input::default(), &mut Vec::new());
        let mut d = DrawList::new();
        world.draw(&mut d);
        let text = format!("{d:?}");
        let runner = &world.seat(0).expect("a player").runner;
        assert_eq!(text.contains("reach for a ledge"), runner.lost);
        if runner.lost {
            reaches += 1;
            assert!(!text.contains("before you land"), "told to roll where no roll helps");
        } else if text.contains("before you land: roll") {
            rolls += 1;
            assert_eq!(reaches, 0);
        }
    }
    assert!(rolls > 5 && reaches > 5, "{rolls} {reaches}");
}
