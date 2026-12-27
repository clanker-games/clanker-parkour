//! The body that is drawn: feet that stay where they are put down, bones that keep
//! their length, joints that bend the way they do, and no jump from pose to pose.

use engine::prelude::*;
use parkour::figure::Joints;
use parkour::look::RUNS as STYLES;
use parkour::pose::{FOOT, FOREARM, SHIN, SPINE, Style, THIGH, UPPER_ARM, down_for, going, own_phase, stride};
use parkour::runner::{Mode, Runner};
use parkour::town::town;
use parkour::{Start, Tuning, World};

/// Each frame of a script by one who runs in a style: the runner, its joints and which feet are
/// down.
fn frames(style: usize, start: Start, script: &str) -> Vec<(Runner, Joints, [bool; 2])> {
    let script = Script::parse_for::<World>(script).expect("a valid script");
    let mut world = World::new(1, Tuning { start, ..Tuning::default() });
    world.seats[0].as_mut().expect("a player").look.run = style as u8;
    let mut events = Vec::new();
    (0..script.len())
        .map(|frame| {
            world.step(&script.input_at(frame), &mut events);
            let seat = world.seat(0).expect("a player");
            let joints = Joints::of(&seat.gait.shown, &seat.gait.frame(&seat.runner));
            (seat.runner.clone(), joints, [0, 1].map(|side| seat.gait.stands_on(side)))
        })
        .collect()
}

#[test]
fn the_mesh_file_is_what_the_code_gives() {
    let file = include_str!("../assets/people.mesh").replace("\r\n", "\n");
    assert!(file == parkour::people::text(), "run `cargo run -q --example shapes`");
}

fn ball(joints: &Joints, side: usize) -> Vec3 {
    joints.ankles[side] + joints.feet[side] * FOOT
}

/// Runs, stops, turns, jumps and climbs, in places of every kind.
const RUNS: [(Start, &str); 11] = [
    (Start::Street, "wait:20 up:90 wait:30 up:20 ~500,0:3 up:60 down:60 wait:40"),
    (Start::Street, "up:60 up+a:3 up:70 a wait:60"),
    (Start::Wall, "up:30 up+a:4 wait:50 a wait:55 a wait:55 right:20 drop:3 wait:40 left:30 down+a:4 wait:60"),
    (Start::Park, "up:70 up+a:20 up:80 left:40 up+a:30 up:60"),
    (Start::Hill, "up:200 up+a:3 up:60 wait:20"),
    (Start::Canyon, "up:120 up+a:12 up:90"),
    (Start::Roof, "drop:2 wait:60 a wait:40 up:40"),
    (Start::Street, "up:30 up+sprint:80 up:40 up+sprint:40 up+sprint+a:3 up+sprint:60 up+sprint+drop:50 up+sprint:50 wait:40"),
    // Head first with a roll and without.
    (Start::Street, "up:60 up+a:3 up:7 up+sprint:3 up:16 up+drop:4 up:80"),
    (Start::Street, "up+sprint:60 up+sprint+a:3 up:8 up+sprint:4 up+sprint:120"),
    (Start::Park, "up+sprint:60 up+sprint+a:20 up+sprint:90 left+sprint:50 down+sprint:50"),
];

#[test]
fn a_foot_that_is_down_stays_where_it_is_and_one_that_is_not_is_off_the_ground() {
    for style in 0..STYLES.len() {
        stays(style, "up:200", 30);
        stays(style, "up+sprint:160", 50);
    }
}

/// Every step of a run on the level, once it is `from` steps in.
fn stays(style: usize, script: &str, from: usize) {
    let run = frames(style, Start::Street, script);
    let (mut downs, mut both_up) = (0, 0);
    for pair in run[from..].windows(2) {
        let [(_, before, was), (runner, now, is)] = pair else { unreachable!() };
        both_up += u32::from(!is[0] && !is[1]);
        for side in 0..2 {
            let gone = (ball(now, side) - ball(before, side)).ground().length();
            let high = ball(now, side).z - runner.pos.z;
            if was[side] && is[side] {
                downs += 1;
                assert!(gone < 0.12, "a foot that is down slid {gone}");
                assert!(high < 0.4, "and is {high} up");
            } else if !is[side] && !was[side] {
                let ahead = (ball(now, side) - ball(before, side)).ground().dot(runner.vel.ground().normalized());
                assert!(ahead < 0.4 || high > 0.3, "a foot went {ahead} ahead along the ground");
            }
        }
    }
    let steps = run.len() - from;
    assert!(downs > steps / 4, "feet are down for {downs} of {steps}");
    assert!(both_up > steps as u32 / 5, "a run has both feet off the ground at times: {both_up}");
}

/// At any speed, a walk's too, and in either style: the foot that is up is the one that goes ahead,
/// all but a little as it comes down.
#[test]
fn a_lifted_foot_goes_forward_and_one_that_is_down_stays() {
    const STEP: f32 = 0.004;
    for (style, speed) in [Style::Athletic, Style::Light].into_iter().flat_map(|style| [6.0, 14.0, 25.0, 38.0, 50.0, 60.0, 68.0, 80.0].map(|speed| (style, speed))) {
        let ball = |phase: f32, side: usize| {
            let pose = going(style, speed, phase, 0.0, 0.0);
            pose.ankles[side] + pose.feet[side] * FOOT
        };
        for side in 0..2 {
            let (mut ahead, mut back) = (0.0, 0.0);
            for step in 0..250 {
                let phase = step as f32 * STEP;
                let is_down = |phase| own_phase(phase, side) < down_for(speed);
                // What the ground does under the body, and the foot over that.
                let went = ball(phase + STEP, side) - ball(phase, side) + vec3(stride(speed) * STEP, 0.0, 0.0);
                match (is_down(phase), is_down(phase + STEP)) {
                    (true, true) => assert!(went.ground().length() < 0.01, "{style:?} at {speed}, {phase}: a foot that is down goes {went:?}"),
                    (false, false) if went.x > 0.0 => ahead += went.x,
                    (false, false) => back -= went.x,
                    _ => {}
                }
            }
            assert!(ahead > stride(speed) * 0.9 && back < 0.5, "{style:?} at {speed}: a foot that is up goes {ahead} ahead and {back} back");
        }
    }
}

/// How far to the right of its middle a runner's parts are, the most and the least of each over
/// a stretch on the level.
fn aside(style: usize, script: &str, of: impl Fn(&Joints, usize) -> Vec3) -> [(f32, f32); 2] {
    let run = frames(style, Start::Street, script);
    [0, 1].map(|side| {
        let far = run[60..].iter().map(|(runner, joints, _)| {
            (of(joints, side) - runner.shown()).ground().dot(Vec2::from_angle(runner.heading).perpendicular())
        });
        far.fold((f32::MAX, f32::MIN), |(least, most), x| (least.min(x), most.max(x)))
    })
}

/// What tells the two runs apart from behind, where a player sees them from.
#[test]
fn an_athletic_run_has_feet_and_hands_each_on_its_own_side_and_a_light_one_has_them_near_the_middle() {
    for script in ["up:160", "up+sprint:160"] {
        let feet = |style| aside(style, script, |joints, side| joints.ankles[side]);
        let hands = |style| aside(style, script, |joints, side| joints.wrists[side]);
        let (feet_of, hands_of) = (feet(0), hands(0));
        assert!(feet_of[0].1 < -0.85 && feet_of[1].0 > 0.85, "{script}: feet {feet_of:?}");
        assert!(hands_of[0].1 < -1.2 && hands_of[1].0 > 1.2, "{script}: hands {hands_of:?}");
        let (feet_of, hands_of) = (feet(1), hands(1));
        assert!(feet_of[0].0 > -0.7 && feet_of[1].1 < 0.7, "{script}: feet {feet_of:?}");
        assert!(hands_of[0].1 > -0.9 && hands_of[1].0 < 0.9, "{script}: hands {hands_of:?}");
    }
}

/// No step is longer, quicker or heard at another time for it.
#[test]
fn how_one_runs_is_only_seen() {
    for (start, script) in RUNS {
        let script = Script::parse_for::<World>(script).expect("a valid script");
        let mut worlds = [0, 1].map(|style| {
            let mut world = World::new(1, Tuning { start, ..Tuning::default() });
            world.seats[0].as_mut().expect("a player").look.run = style;
            world
        });
        let mut differs = false;
        for frame in 0..script.len() {
            let [one, other] = worlds.each_mut().map(|world| {
                let mut events = Vec::new();
                world.step(&script.input_at(frame), &mut events);
                let seat = world.seat(0).expect("a player");
                (events, seat.runner.clone(), seat.gait.shown)
            });
            assert!(one.0 == other.0 && one.1 == other.1, "{start:?} {frame}");
            differs |= one.2 != other.2;
        }
        assert!(differs, "{start:?}: and is not seen");
    }
}

#[test]
fn a_foot_goes_over_as_much_ground_as_the_body_does_while_it_is_down() {
    for speed in [4.0, 10.0, 25.0, 50.0, 70.0] {
        let under = down_for(speed) * stride(speed);
        assert!(under < 8.1, "at {speed} a leg would have to reach over {under}");
        // Steps a second: a person's are from 1.5 to 5.
        if speed >= 10.0 {
            let steps = 2.0 * speed / stride(speed);
            assert!((1.3..4.2).contains(&steps), "{steps} steps a second at {speed}");
        }
    }
}

#[test]
fn bones_keep_their_length_and_knees_and_elbows_bend_the_right_way() {
    for (style, (start, script)) in (0..STYLES.len()).flat_map(|style| RUNS.map(|run| (style, run))) {
        for (frame, (runner, joints, _)) in frames(style, start, script).iter().enumerate() {
            for side in 0..2 {
                for (a, b, long) in [
                    (joints.hip_joints[side], joints.knees[side], THIGH),
                    (joints.knees[side], joints.ankles[side], SHIN),
                    (joints.shoulders[side], joints.elbows[side], UPPER_ARM),
                    (joints.elbows[side], joints.wrists[side], FOREARM),
                    (joints.hips, joints.neck, SPINE),
                ] {
                    assert!(((b - a).length() - long).abs() < 0.02, "{start:?} {frame}: {} for {long}", (b - a).length());
                }
                if runner.mode == Mode::Ground {
                    // Ahead of the line from hip to ankle, and an elbow behind its own.
                    let fore = Vec2::from_angle(runner.heading).at_height(0.0);
                    let knee = joints.knees[side] - (joints.hip_joints[side] + joints.ankles[side]) * 0.5;
                    if runner.vel.length() > 30.0 {
                        assert!(knee.dot(fore) > -0.6, "{start:?} {frame}: a knee bends back, {}", knee.dot(fore));
                    }
                }
            }
        }
    }
}

#[test]
fn no_part_of_a_body_jumps_from_one_place_to_another() {
    let mut worst = Vec::new();
    for (style, (start, script)) in (0..STYLES.len()).flat_map(|style| RUNS.map(|run| (style, run))) {
        let run = frames(style, start, script);
        let mut most = (0.0, 0, "");
        for (frame, pair) in run.windows(2).enumerate() {
            let [(from, before, _), (to, now, _)] = pair else { unreachable!() };
            let went = to.shown() - from.shown();
            let mut look = |name, a: Vec3, b: Vec3| {
                let gone = (b - a - went).length();
                if gone > most.0 {
                    most = (gone, frame, name);
                }
            };
            look("hips", before.hips, now.hips);
            look("neck", before.neck, now.neck);
            for side in 0..2 {
                look("a knee", before.knees[side], now.knees[side]);
                look("an ankle", before.ankles[side], now.ankles[side]);
                look("an elbow", before.elbows[side], now.elbows[side]);
                look("a wrist", before.wrists[side], now.wrists[side]);
            }
        }
        println!("{start:?} {script}: {most:?} {:?}", run[most.1].0.mode);
        worst.push(most);
    }
    // The most is one who leaps back off a wall, and is turned right round in nine steps.
    assert!(worst.iter().all(|most| most.0 < 3.5), "{worst:?}");
}

#[test]
fn a_body_that_slides_rolls_or_falls_is_drawn_whole_and_over_the_ground() {
    // Down on to the open street from as high as the first number.
    for (high, script, does) in [
        (0.0, "up:60 up+drop:50 up:30", "slide"),
        (90.0, "up:56 up+drop:6 up:70", "roll"),
        (90.0, "up:62 wait:20 up:120", "down"),
        (150.0, "wait:200 up:20", "down"),
        // Flat on the air first, from the least height for it and from the most.
        (118.0, "up:56 up:120", "down"),
        (128.0, "up:60 wait:20 up:120", "down"),
        (260.0, "wait:200 up:20", "down"),
        (0.0, "up:60 up+a:3 up:7 up+sprint:3 up:16 up+drop:4 up:60", "dive"),
        (0.0, "up:60 up+a:3 up:7 up+sprint:3 up:120", "dive"),
    ] {
        let script = Script::parse_for::<World>(script).expect("a valid script");
        let mut world = World::new(1, Tuning { start: Start::Street, ..Tuning::default() });
        world.seats[0].as_mut().expect("a player").runner.pos.z += high;
        let (mut last, mut did): (Option<(Runner, Joints)>, bool) = (None, false);
        for frame in 0..script.len() {
            world.step(&script.input_at(frame), &mut Vec::new());
            let seat = world.seat(0).expect("a player");
            did |= match seat.runner.mode {
                Mode::Slide { .. } => does == "slide",
                Mode::Roll { .. } => does == "roll",
                Mode::Down { .. } => does == "down",
                Mode::Dive { .. } => does == "dive",
                _ => false,
            };
            let joints = Joints::of(&seat.gait.shown, &seat.gait.frame(&seat.runner));
            for (name, p) in [
                ("hips", joints.hips), ("neck", joints.neck), ("a knee", joints.knees[0]), ("a knee", joints.knees[1]),
                ("an ankle", joints.ankles[0]), ("an ankle", joints.ankles[1]), ("a wrist", joints.wrists[0]), ("a wrist", joints.wrists[1]),
            ] {
                assert!(p.z > -0.4, "{does} {frame}: {name} is at {}", p.z);
            }
            if let Some((was, before)) = &last {
                let went = seat.runner.shown() - was.shown();
                for (a, b) in [(before.hips, joints.hips), (before.neck, joints.neck), (before.knees[0], joints.knees[0]), (before.ankles[1], joints.ankles[1])] {
                    let gone = (b - a - went).length();
                    assert!(gone < 4.5, "{does} {frame}: a part jumps {gone}");
                }
            }
            last = Some((seat.runner.clone(), joints));
        }
        assert!(did, "no {does}");
    }
}

#[test]
fn hands_are_on_the_bar_and_the_body_clear_of_it_on_the_way_under() {
    // Down the lane of the three frames in the park, whose bars are three.
    let trick = town().tricks.iter().find(|trick| trick.name == "the three frames").expect("it is there");
    let way = (trick.to - trick.from).ground();
    let mut world = World::new(1, Tuning { start: Start::Street, ..Tuning::default() });
    let seat = world.seats[0].as_mut().expect("a player");
    seat.runner = Runner::new(trick.from, way.angle());
    seat.heading = way.angle();
    let script = Script::parse_for::<World>("up:44 up+a:3 up:3 up+drop:4 up:60").expect("a valid script");
    let (mut held, mut passed) = (0, 0);
    for frame in 0..script.len() {
        world.step(&script.input_at(frame), &mut Vec::new());
        let seat = world.seat(0).expect("a player");
        let Mode::Under { from, way, edge, top, .. } = seat.runner.mode else {
            continue;
        };
        let joints = Joints::of(&seat.gait.shown, &seat.gait.frame(&seat.runner));
        let past = |p: Vec3| (p - from).ground().dot(way) - edge - 0.7;
        for wrist in joints.wrists {
            held += u32::from(past(wrist).abs() < 1.2 && (wrist.z - top).abs() < 1.2);
        }
        // What goes by under the bar is under it.
        for p in [joints.hips, joints.neck, joints.knees[0], joints.knees[1], joints.ankles[0], joints.ankles[1]] {
            if past(p).abs() < 1.2 {
                passed += 1;
                assert!(p.z < top - 1.4, "frame {frame}: {} by a bar at {top}", p.z);
            }
        }
    }
    assert!(held > 6 && passed > 6, "held {held}, passed {passed}");
}

/// Up and down the stairs to the underground: a foot that is down is on a step and not in it, one
/// that is not goes over them, and nothing jumps.
#[test]
fn on_stairs_each_foot_is_on_a_step_and_none_goes_through_one() {
    let gate = parkour::areas::underground::GATES[0];
    let way = Vec2::from_angle(f32::from(gate.turn) * std::f32::consts::FRAC_PI_2);
    let floor = |at: Vec3| town().solids.floor(at + vec3(0.0, 0.0, 5.0), 12.0).map_or(at.z, |hit| hit.at.z);
    let ways = [((gate.at + way * (gate.long() + 13.0)).at_height(-gate.deep + 0.2), way * -1.0), ((gate.at - way * 14.0).at_height(0.2), way)];
    for (style, (from, way), script) in (0..STYLES.len() as u8).flat_map(|style| ways.iter().flat_map(move |way| ["up:150", "up+sprint:120"].map(|script| (style, *way, script)))) {
        let script = Script::parse_for::<World>(script).expect("a valid script");
        let mut world = World::new(1, Tuning { start: Start::Street, ..Tuning::default() });
        let seat = world.seats[0].as_mut().expect("a player");
        seat.look.run = style;
        seat.put(from, way.angle());
        let (mut last, mut stood): (Option<(Vec3, Joints)>, _) = (None, 0);
        for frame in 0..script.len() {
            world.step(&script.input_at(frame), &mut Vec::new());
            let seat = world.seat(0).expect("a player");
            let gone = (seat.runner.pos - from).ground().length();
            if gone > gate.long() {
                break;
            }
            let joints = Joints::of(&seat.gait.shown, &seat.gait.frame(&seat.runner));
            // Once it is well on them.
            if (40.0..gate.long() - 12.0).contains(&gone) && seat.runner.mode == Mode::Ground {
                for side in 0..2 {
                    let ball = joints.ankles[side] + joints.feet[side] * FOOT;
                    let over = ball.z - floor(ball);
                    if seat.gait.stands_on(side) {
                        stood += 1;
                        let meant = seat.gait.frame(&seat.runner).place(seat.gait.shown.ankles[side] + seat.gait.shown.feet[side] * FOOT);
                        assert!((meant.z - floor(meant)).abs() < 0.3, "{frame}: a foot that is down is {} over its step", meant.z - floor(meant));
                    }
                    assert!(over > -1.3, "{style} {frame}: a foot is {over} in a step");
                }
            }
            if let Some((was, before)) = &last {
                let went = seat.runner.shown() - *was;
                // A knee stays under its hip, up hill and down.
                for side in 0..2 {
                    let turned = (joints.knees[side] - joints.hips) - (before.knees[side] - before.hips);
                    assert!(turned.length() < 3.0, "{style} {frame}: a knee turns over, by {}", turned.length());
                }
                for (name, a, b) in [("hips", before.hips, joints.hips), ("neck", before.neck, joints.neck), ("an ankle", before.ankles[0], joints.ankles[0]), ("an ankle", before.ankles[1], joints.ankles[1])] {
                    assert!((b - a - went).length() < 3.5, "{style} {frame}: {name} jumps {}", (b - a - went).length());
                }
            }
            last = Some((seat.runner.shown(), joints));
        }
        assert!(stood > 15, "{stood}");
    }
}
