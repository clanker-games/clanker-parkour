//! The hints along the bottom: that each goes once its player has done what it says so many times,
//! by itself, that a move counts when it came off, that what belongs to a moment stays, what is
//! kept of it, and that no move is another for it.

use engine::prelude::*;
use parkour::drill::{COUNT, Stage};
use parkour::hints::{Needs, Practice, Skill};
use parkour::home::Thing;
use parkour::runner::{Mode, Want};
use parkour::town::town;
use parkour::{DROP, Event, FLAG, Kept, LEDGES, PHONE, SEATS, SPRINT, Seat, Start, Tuning, USE, VIEW, Welcome, World};

fn acts(act: Act) -> Input {
    Input { actions: act.bit(), ..Input::NONE }
}

fn on_the_street() -> World {
    World::new(1, Tuning { start: Start::Street, ..Tuning::default() })
}

/// A step in which the first holds `input` and no one else a thing.
fn step(world: &mut World, input: Input) -> Vec<Event> {
    let mut events = Vec::new();
    world.step(&input, &mut events);
    world.check_invariants().unwrap();
    check_saves(world, &events).unwrap();
    events
}

fn plays(world: &mut World, script: &str) -> Vec<Event> {
    let script = Script::parse_for::<World>(script).unwrap();
    (0..script.len()).flat_map(|frame| step(world, script.input_at(frame))).collect()
}

fn own(world: &World) -> &Seat {
    world.seat(0).unwrap()
}

fn seat(world: &mut World) -> &mut Seat {
    world.seats[0].as_mut().unwrap()
}

/// What the bar says, on a keyboard.
fn bar(world: &World) -> String {
    let names = engine::buttons::Names::begin(World::ACTIONS, engine::Device::Keyboard);
    // A name of one letter is drawn as wide as two.
    let hints = world.hints(0).into_iter().map(|hint| format!("{} {}", names.named(hint.key.unwrap_or("")).trim(), hint.text));
    hints.collect::<Vec<_>>().join("  ")
}

/// Whether anything is drawn where the bar is.
fn has_band(world: &World) -> bool {
    let mut d = DrawList::new();
    world.draw(&mut d);
    d.commands().iter().any(|command| matches!(command.op, Op::Rect { rect, .. } if rect.y > 340.0 && rect.w > 600.0 && rect.h < 20.0))
}

/// One who has done all there is a hint for as often as it takes.
fn knows_all() -> Practice {
    let needs = serde_json::to_value(Tuning::default().hints).unwrap();
    serde_json::from_value(needs).unwrap()
}

fn practice(but: Skill, times: u32) -> Practice {
    let mut all = serde_json::to_value(knows_all()).unwrap();
    all[serde_json::to_value(but).unwrap().as_str().unwrap()] = times.into();
    serde_json::from_value(all).unwrap()
}

/// What of a runner has its own hints.
fn is_at(world: &mut World, mode: Mode, vel: Vec3) {
    let runner = &mut seat(world).runner;
    (runner.mode, runner.vel) = (mode, vel);
}

#[test]
fn every_hint_goes_by_itself_once_its_own_count_is_reached() {
    let needs = Tuning::default().hints;
    let (stand, hop) = {
        let find = |stand: bool| town().ledges.iter().find(|(_, ledge)| ledge.hang && ledge.stand == stand).unwrap().0;
        (find(true), find(false))
    };
    let run = vec3(50.0, 0.0, 0.0);
    let hang = |ledge| Mode::Hang { ledge, along: 1.0, round: 0.0 };
    let swing = Mode::Swing { bar: 0, along: 1.0, side: 1.0, angle: 0.0, speed: 0.0 };
    let wall = Mode::Wall { out: vec2(1.0, 0.0), side: 1.0, step: 0 };
    let dive = Mode::Dive { step: 0, from: Vec3::ZERO, near: Vec3::ZERO, held: 0 };
    let slide = Mode::Slide { step: 0, tilt: 0.0 };
    let all: [(Skill, Mode, Vec3, &str); 22] = [
        (Skill::Jump, Mode::Ground, run, "Z jump"),
        (Skill::Wall, Mode::Ground, run, "Z hold to run on a wall"),
        (Skill::Sprint, Mode::Ground, run, "Shift sprint"),
        (Skill::Slide, Mode::Ground, run, "Ctrl slide"),
        (Skill::Edge, Mode::Ground, Vec3::ZERO, "Ctrl hang from an edge"),
        (Skill::Dive, Mode::Air, run, "Shift dive, then roll"),
        (Skill::Under, Mode::Air, run, "Ctrl at a bar: under it"),
        (Skill::Wall, Mode::Air, run, "Z hold to run on a wall"),
        (Skill::Roll, dive, run, "Ctrl just before you land: roll"),
        (Skill::SlideJump, slide, run, "Z jump"),
        (Skill::Slide, slide, run, "Ctrl let go to stand up"),
        (Skill::Kick, wall, run, "Z jump off"),
        (Skill::LetGo, wall, run, "Ctrl let go"),
        (Skill::Climb, hang(stand), Vec3::ZERO, "Z climb"),
        (Skill::Hop, hang(hop), Vec3::ZERO, "Z hop up"),
        (Skill::Along, hang(stand), Vec3::ZERO, "<> along"),
        (Skill::Along, swing, Vec3::ZERO, "<> go along"),
        (Skill::Climb, swing, Vec3::ZERO, "Z climb up when still"),
        (Skill::Phone, Mode::Ground, run, "I phone"),
        (Skill::View, Mode::Ground, run, "V view"),
        (Skill::Ledges, Mode::Ground, run, "Tab show ledges"),
        (Skill::Flag, Mode::Ground, run, "F flag"),
    ];
    for (skill, mode, vel, said) in all {
        let need = needs.of(skill);
        assert!(need > 0, "{skill:?} has no count in tuning.toml");
        let mut world = on_the_street();
        is_at(&mut world, mode, vel);
        for (times, says) in [(0, said), (need - 1, said), (need, ""), (need + 1, "")] {
            seat(&mut world).practice = practice(skill, times);
            assert_eq!(bar(&world), says, "{skill:?} done {times} times of {need}");
            assert_eq!(has_band(&world), !says.is_empty(), "a band with nothing in it, or none");
        }
        // And 0 is one that stays.
        let mut tuning = serde_json::to_value(&world.tuning).unwrap();
        tuning["hints"][serde_json::to_value(skill).unwrap().as_str().unwrap()] = 0.into();
        world.tuning = serde_json::from_value(tuning).unwrap();
        assert_eq!(bar(&world), said);
    }
    // The one that both a swing and its end teach.
    let mut world = on_the_street();
    is_at(&mut world, swing, Vec3::ZERO);
    seat(&mut world).practice = practice(Skill::Swing, 0);
    assert_eq!(bar(&world), "<> swing  Z let go");
    assert!(Skill::ALL.iter().all(|skill| *skill == Skill::Swing || all.iter().any(|one| one.0 == *skill)));
}

#[test]
fn what_one_who_is_new_reads_is_what_it_was() {
    let mut world = on_the_street();
    assert_eq!(bar(&world), "Z jump, hold to run on a wall  Shift sprint  Ctrl hang from an edge  F flag");
    is_at(&mut world, Mode::Air, vec3(50.0, 0.0, 0.0));
    assert!(bar(&world).starts_with("Shift dive, then roll  Ctrl at a bar: under it"));
    is_at(&mut world, Mode::Swing { bar: 0, along: 1.0, side: 1.0, angle: 0.0, speed: 0.0 }, Vec3::ZERO);
    assert!(bar(&world).starts_with("<> swing and go along  Z let go, or climb up when still  Ctrl drop"));
}

#[test]
fn slides_take_the_hint_of_the_slide_and_no_other() {
    let mut world = on_the_street();
    let need = world.tuning.hints.slide;
    for times in 1..=need {
        assert!(seat(&mut world).is_new_to(Skill::Slide, &Tuning::default().hints));
        let (at, heading) = Start::Street.slot(0);
        seat(&mut world).put(at, heading);
        let events = plays(&mut world, "wait:2 up:40 up+drop:30 up:20 wait:30");
        let told: Vec<_> = events.iter().filter(|event| matches!(event, Event::Practised { .. })).collect();
        assert_eq!(told, [&Event::Practised { seat: 0, skill: Skill::Slide, times }]);
        assert!(events.iter().all(|event| !matches!(event, Event::Practised { .. }) || World::saves(event)));
    }
    plays(&mut world, "up:30");
    let said = bar(&world);
    assert!(!said.contains("slide") && said.contains("jump") && said.contains("sprint"), "{said}");
    is_at(&mut world, Mode::Swing { bar: 0, along: 1.0, side: 1.0, angle: 0.0, speed: 0.0 }, Vec3::ZERO);
    assert!(bar(&world).contains("swing and go along"));
    // Past that it counts on, and there is nothing to write each time.
    let mut world = World::load(1, world.tuning.clone(), &world.save().unwrap()).unwrap();
    let events = plays(&mut world, "wait:2 up:40 up+drop:30 up:20 wait:30");
    assert!(!events.iter().any(|event| matches!(event, Event::Practised { .. })));
    assert_eq!(own(&world).practice.slide, need + 1);
}

#[test]
fn a_move_counts_when_it_came_off_and_not_as_a_button_is_pressed() {
    // Buttons with nothing to do them at: standing, none is a slide, a sprint or a flight.
    let mut world = on_the_street();
    plays(&mut world, "drop:3 wait:3 sprint:40 wait:3 drop:3 wait:10");
    assert_eq!(own(&world).practice, Practice::default());
    // From eleven meters up: with the press too early, and in time.
    let falls = |script: &str| {
        let mut world = on_the_street();
        seat(&mut world).runner.pos.z += 88.0;
        let events = plays(&mut world, script);
        (own(&world).practice, events.iter().any(|event| matches!(event, Event::Fell { .. })))
    };
    let down = {
        let mut world = on_the_street();
        seat(&mut world).runner.pos.z += 88.0;
        (0..200).take_while(|_| !step(&mut world, Input::NONE).iter().any(|event| matches!(event, Event::Landed { .. }))).count()
    };
    assert_eq!(falls(&format!("wait:{} drop:3 wait:60", down - 40)), (Practice::default(), true));
    assert_eq!(falls(&format!("wait:{} drop:3 wait:60", down - 8)), (Practice { roll: 1, ..Practice::default() }, false));
    // A dive that is rolled out of is one, and one that ends on the face is none.
    let dives = |script: &str| {
        let mut world = on_the_street();
        plays(&mut world, script);
        own(&world).practice
    };
    let well = dives("up:60 up+a:3 up:7 up+sprint:3 up:10 up+drop:6 up:60");
    assert_eq!((well.jump, well.dive, well.roll), (1, 1, 1));
    let badly = dives("up:60 up+a:3 up:7 up+sprint:3 up:90");
    assert_eq!((badly.jump, badly.dive, badly.roll), (1, 0, 0));
    // A sprint is one up to speed, once for as long as it is held, and a run is none.
    let sprints = |script: &str| dives(script).sprint;
    assert_eq!([sprints("up:90"), sprints("up+sprint:6 up:60"), sprints("up+sprint:120"), sprints("up+sprint:60 up:60 up+sprint:60")], [0, 0, 1, 2]);
}

/// The buttons that are a want, with the view turned the way it goes.
fn buttons(want: Want, own: &mut Seat) -> Input {
    if want.go != Vec2::ZERO {
        own.heading = want.go.angle();
    }
    let held = |on: bool, act: Act| if on { act.bit() } else { 0 };
    Input { up: want.go != Vec2::ZERO, a: want.jump, actions: held(want.drop, DROP) | held(want.sprint, SPRINT), ..Input::NONE }
}

#[test]
fn all_the_training_teaches_every_move_and_counts_each() {
    let mut world = World::new(1, Tuning { welcome: Welcome::Never, ..Tuning::default() });
    let (at, heading) = Thing::Computer.stand();
    seat(&mut world).put(at, heading);
    step(&mut world, Input::NONE);
    for input in [acts(USE), Input::NONE, Input { a: true, ..Input::NONE }] {
        step(&mut world, input);
    }
    let mut events = Vec::new();
    for _ in 0..COUNT {
        let (mut was, mut since) = (usize::MAX, 0);
        for _ in 0..6000 {
            let own = seat(&mut world);
            let run = own.run.as_ref().unwrap();
            if run.done.is_some_and(|done| done > 30) {
                break;
            }
            let (now, stage): (usize, &Stage) = (run.at(), run.stage());
            since = if now == was { since + 1 } else { 0 };
            was = now;
            let want = if run.done.is_some() { Want::default() } else { (stage.play)(&own.runner, since) };
            let input = buttons(want, own);
            events.extend(step(&mut world, input));
        }
        step(&mut world, acts(USE));
        step(&mut world, Input::NONE);
    }
    let practice = own(&world).practice;
    println!("{practice:?}");
    let beside = [Skill::Phone, Skill::View, Skill::Ledges, Skill::Flag];
    let none: Vec<_> = Skill::ALL.iter().filter(|skill| practice.of(**skill) == 0 && !beside.contains(skill)).collect();
    assert!(none.is_empty(), "never counted: {none:?}");
    // As often as it was done, and once for each.
    let did = |is: fn(&Event) -> bool| events.iter().filter(|event| is(event)).count() as u32;
    assert_eq!(practice.slide, did(|event| matches!(event, Event::Slid { .. })));
    assert_eq!(practice.under, did(|event| matches!(event, Event::WentUnder { .. })));
    assert_eq!(practice.swing, did(|event| matches!(event, Event::Flew { .. })));
    assert_eq!(practice.dive, did(|event| matches!(event, Event::Dived { .. })));
    // In a training place the way on and the way home are said for good.
    for _ in 0..4 {
        step(&mut world, Input::NONE);
    }
    let (at, heading) = Thing::Computer.stand();
    seat(&mut world).put(at, heading);
    for input in [Input::NONE, acts(USE), Input::NONE, Input { a: true, ..Input::NONE }, Input::NONE] {
        step(&mut world, input);
    }
    seat(&mut world).practice = knows_all();
    assert_eq!(bar(&world), "E again  H home");
}

#[test]
fn the_buttons_beside_the_moves_go_by_use_and_what_belongs_to_a_moment_stays() {
    let mut world = on_the_street();
    seat(&mut world).practice = Practice { phone: 0, view: 0, ledges: 0, flag: 0, ..knows_all() };
    assert_eq!(bar(&world), "I phone  V view  Tab show ledges  F flag");
    for act in [VIEW, VIEW, LEDGES, LEDGES] {
        step(&mut world, acts(act));
        step(&mut world, Input::NONE);
    }
    assert_eq!(bar(&world), "I phone  F flag");
    for _ in 0..2 {
        step(&mut world, acts(PHONE));
        step(&mut world, Input::NONE);
        // The phone says its own, whoever has it out.
        assert!(bar(&world).contains("put it away"));
        step(&mut world, acts(PHONE));
        step(&mut world, Input::NONE);
    }
    assert_eq!(bar(&world), "F flag");
    step(&mut world, acts(FLAG));
    assert_eq!(bar(&world), "F 2nd flag");
    plays(&mut world, "wait up:80 flag:2 wait:2");
    assert_eq!((own(&world).practice.flag, bar(&world).as_str()), (2, ""));
    seat(&mut world).racing = None;
    assert_eq!(bar(&world), "F take up");
    // Down after a fall, on one's front and past what a roll takes.
    seat(&mut world).practice = knows_all();
    let (at, heading) = Start::Street.slot(0);
    seat(&mut world).put(at, heading);
    is_at(&mut world, Mode::Rise { step: 0, steps: 20 }, Vec3::ZERO);
    assert!(bar(&world).contains("get up"));
    is_at(&mut world, Mode::Crawl { step: 0 }, Vec3::ZERO);
    assert!(bar(&world).contains("crawl out"));
    seat(&mut world).runner.lost = true;
    assert!(bar(&world).contains("reach for a ledge"));
}

#[test]
fn it_is_kept_for_next_time_by_two_devices_too_and_an_old_save_opens() {
    // As v0.7 wrote it.
    let old = Save::of(&serde_json::json!({
        "look": serde_json::to_value(parkour::look::FIRST[2]).unwrap(), "learnt": ["drill_slide"], "dressed": true, "met": true,
    }));
    let world = World::load(1, Tuning::default(), &old).unwrap();
    assert_eq!((own(&world).learnt.count_ones(), own(&world).practice), (1, Practice::default()));

    let kept = |practice: Practice| Save::of(&Kept { practice, ..old.read::<Kept>().unwrap() });
    let (one, two) = (Practice { slide: 5, roll: 1, ..Practice::default() }, Practice { roll: 4, hop: 2, ..Practice::default() });
    let both = Practice { slide: 5, roll: 4, hop: 2, ..Practice::default() };
    assert_eq!(World::own_of_two(&kept(one), &kept(two)), kept(both));
    assert_eq!(World::own_of_two(&kept(two), &kept(one)), kept(both));
    assert_eq!(World::own_of_two(&old, &kept(one)), kept(one));
    let world = World::load(1, Tuning::default(), &kept(both)).unwrap();
    assert_eq!((own(&world).practice, world.save().unwrap()), (both, kept(both)));

    // What a later game counts too is no matter, and what no one can have done is held to the most.
    let mut later = serde_json::to_value(kept(one).read::<Kept>().unwrap()).unwrap();
    later["practice"] = serde_json::json!({ "slide": 4_000_000_000u32, "cartwheel": 3 });
    let world = World::load(1, Tuning::default(), &Save::of(&later)).unwrap();
    assert_eq!(own(&world).practice, Practice { slide: 99, ..Practice::default() });

    // The largest there is goes into a match with all else that is kept.
    let mut world = World::load(1, Tuning::default(), &kept(serde_json::from_value(
        serde_json::Value::Object(serde_json::to_value(knows_all()).unwrap().as_object().unwrap().keys().map(|name| (name.clone(), 99.into())).collect()),
    ).unwrap())).unwrap();
    seat(&mut world).learnt = (1 << COUNT) - 1;
    let size = world.save().unwrap().json().len();
    println!("the largest is {size} bytes");
    assert!(size < 1200, "{size} bytes, of the 2048 there may be");
}

#[test]
fn the_computer_at_home_has_all_hints_back() {
    let mut world = World::new(1, Tuning { welcome: Welcome::Never, ..Tuning::default() });
    let (at, heading) = Thing::Computer.stand();
    seat(&mut world).put(at, heading);
    step(&mut world, Input::NONE);
    step(&mut world, acts(USE));
    // Not where all are there still, and not asked for by one who has only begun.
    seat(&mut world).practice = Practice { slide: 1, ..Practice::default() };
    assert!(!bar(&world).contains("hints"));
    step(&mut world, Input::NONE);
    step(&mut world, acts(LEDGES));
    assert_eq!(own(&world).practice.slide, 1);
    step(&mut world, Input::NONE);
    seat(&mut world).practice = knows_all();
    assert!(bar(&world).contains("Tab show all hints again") && bar(&world).ends_with("E done"), "{}", bar(&world));
    let events = step(&mut world, acts(LEDGES));
    assert_eq!(events, [Event::HintsBack { seat: 0 }]);
    assert!(World::saves(&events[0]) && own(&world).menu.is_some());
    assert_eq!(own(&world).practice, Practice::default());
    assert!(!bar(&world).contains("hints"));
}

#[test]
fn no_move_is_another_for_what_one_has_practised() {
    let needs: Needs = Needs::default();
    for (seed, start) in [(3, Start::Street), (4, Start::Site), (5, Start::Park), (6, Start::Roofs)] {
        let mut rng = Rng::new(seed);
        let mut new = World::new(1, Tuning { start, ..Tuning::default() });
        let mut old = new.clone();
        seat(&mut old).practice = knows_all();
        old.tuning.hints = needs.clone();
        for _ in 0..60 {
            let Some(next) = new.next_move(&mut rng) else {
                break;
            };
            for frame in 0..next.script().len() {
                let input = next.script().input_at(frame);
                let (mut one, mut two) = (Vec::new(), Vec::new());
                new.step(&input, &mut one);
                old.step(&input, &mut two);
                one.retain(|event| !matches!(event, Event::Practised { .. }));
                assert_eq!(one, two);
                assert_eq!((&new.seat(0).unwrap().runner, &new.races), (&old.seat(0).unwrap().runner, &old.races));
            }
        }
    }
}

#[test]
fn each_of_a_match_has_their_own() {
    let mut world = on_the_street();
    let slides = Input { up: true, ..acts(DROP) };
    let runs = Input { up: true, ..Input::NONE };
    let mut events = Vec::new();
    for step in 0..70 {
        let inputs: [Input; SEATS] = std::array::from_fn(|seat| if seat == 2 && step >= 40 { slides } else if seat < 4 { runs } else { Input::AWAY });
        world.step_players(&inputs, &mut events);
    }
    for index in 0..4 {
        assert_eq!(world.seat(index).unwrap().practice.slide, u32::from(index == 2));
    }
}
