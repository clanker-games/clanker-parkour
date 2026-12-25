//! The training places: that each stage can be done as it is shown, early and late and from
//! beside the middle too, by a player's own buttons, that it is done by no other way, and that
//! one who falls is back at once and can go home at any time.

use engine::prelude::*;
use parkour::drill::{self, ABOUT, COUNT, LESSONS, did, level, plays};
use parkour::home::Thing;
use parkour::runner::{Mode, Runner, Want};
use parkour::{DROP, Event, HOME, SEATS, SPRINT, Seat, Tuning, USE, World};

fn stages() -> impl Iterator<Item = (usize, usize)> {
    (0..COUNT).flat_map(|k| (0..level(k as u8).stages.len()).map(move |n| (k, n)))
}

fn named(k: usize, n: usize) -> &'static str {
    LESSONS[k].steps[n].name
}

#[test]
fn every_drill_has_something_said_at_each_stage() {
    engine::lessons::check_lessons(LESSONS).unwrap();
}

#[test]
fn every_stage_is_done_as_it_is_shown() {
    let moves = Tuning::default().moves;
    for (k, n) in stages() {
        assert_eq!(LESSONS[k].steps.len(), level(k as u8).stages.len(), "{}", ABOUT[k].0);
        let stage = &level(k as u8).stages[n];
        let go = plays(level(k as u8), n, |runner, step| (stage.play)(runner, step), &moves);
        assert!(go.done, "{}: not done, did {:b} of {:b}, ends at {:?}", named(k, n), go.did, stage.needs, go.end.pos);
        assert_eq!(go.ghost.len(), stage.ghost.len());
    }
}

#[test]
fn a_stage_forgives_one_who_is_early_or_late() {
    let moves = Tuning::default().moves;
    let mut hard = Vec::new();
    for (k, n) in stages() {
        let stage = &level(k as u8).stages[n];
        for by in [-3.0, -2.0, -1.0, 1.0, 2.0] {
            let go = plays(level(k as u8), n, |runner, step| {
                let mut seems = runner.clone();
                // Not round a corner, where the one who shows it goes by where they are.
                seems.pos.x += if matches!(runner.mode, Mode::Hang { .. }) { 0.0 } else { by };
                (stage.play)(&seems, step)
            }, &moves);
            if !go.done {
                hard.push(format!("{} {by:+}: did {:b} of {:b}, ends at {:.0?}", named(k, n), go.did, stage.needs, go.end.pos));
            }
        }
    }
    assert!(hard.is_empty(), "{}", hard.join("\n"));
}

#[test]
fn running_on_does_only_what_wants_no_press() {
    let moves = Tuning::default().moves;
    for (k, n) in stages() {
        let go = plays(level(k as u8), n, |_, _| Want { go: vec2(1.0, 0.0), ..Want::default() }, &moves);
        let free = ["run_to_the_gold", "run_the_beam", "vault_low", "fall_free", "fall_catch"].contains(&named(k, n));
        assert_eq!(go.done, free, "{}", named(k, n));
    }
}

/// The buttons that are a want, with the view turned the way it goes.
fn buttons(want: Want, seat: &mut Seat) -> Input {
    if want.go != Vec2::ZERO {
        seat.heading = want.go.angle();
    }
    let actions = if want.drop { DROP.bit() } else { 0 } | if want.sprint { SPRINT.bit() } else { 0 };
    Input { up: want.go != Vec2::ZERO, a: want.jump, actions, ..Input::NONE }
}

fn acts(act: Act) -> Input {
    Input { actions: act.bit(), ..Input::NONE }
}

fn step(world: &mut World, inputs: &[Input; SEATS]) -> Vec<Event> {
    let mut events = Vec::new();
    world.step_players(inputs, &mut events);
    world.check_invariants().unwrap();
    events
}

fn alone(world: &mut World, input: Input) -> Vec<Event> {
    step(world, &std::array::from_fn(|index| if index == 0 { input } else { Input::AWAY }))
}

fn seat(world: &World) -> &Seat {
    world.seat(0).unwrap()
}

/// A world whose player stands at one of the things at home.
fn at(thing: Thing) -> World {
    let mut world = World::new(1, Tuning::default());
    alone(&mut world, Input::NONE);
    let (at, heading) = thing.stand();
    let own = world.seats[0].as_mut().unwrap();
    own.runner = Runner::new(at, heading);
    own.heading = heading;
    for _ in 0..4 {
        alone(&mut world, Input::NONE);
    }
    world
}

#[test]
fn all_of_it_is_done_from_the_computer_on_by_a_players_own_buttons() {
    let mut world = at(Thing::Computer);
    assert_eq!(seat(&world).near(), Some(Thing::Computer));
    alone(&mut world, acts(USE));
    alone(&mut world, Input::NONE);
    alone(&mut world, Input { a: true, ..Input::NONE });
    for (k, (title, _)) in ABOUT.into_iter().enumerate() {
        assert_eq!(seat(&world).drill(), Some(k as u8));
        let (mut was, mut since) = (usize::MAX, 0);
        let mut learned = false;
        for _ in 0..6000 {
            let own = world.seats[0].as_mut().unwrap();
            let run = own.run.as_ref().unwrap();
            if run.done.is_some_and(|done| done > 30) {
                break;
            }
            let (now, stage) = (run.at(), run.stage());
            since = if now == was { since + 1 } else { 0 };
            was = now;
            let want = if run.done.is_some() { Want::default() } else { (stage.play)(&own.runner, since) };
            let input = buttons(want, own);
            learned |= alone(&mut world, input).contains(&Event::Learned { seat: 0, drill: k as u32 });
        }
        assert!(learned, "{title} is not done, at {}: {:?}", named(k, was), seat(&world).runner);
        assert_eq!(seat(&world).learnt.count_ones() as usize, k + 1);
        alone(&mut world, acts(USE));
        alone(&mut world, Input::NONE);
    }
    // After the last one goes home, to the computer.
    assert_eq!(seat(&world).drill(), None);
    assert_eq!(seat(&world).near(), Some(Thing::Computer));
}

/// A world whose player is at a stage of a drill.
fn there(k: usize) -> World {
    let mut world = at(Thing::Computer);
    alone(&mut world, acts(USE));
    for _ in 0..k {
        alone(&mut world, Input::NONE);
        alone(&mut world, Input { down: true, ..Input::NONE });
    }
    alone(&mut world, Input { a: true, ..Input::NONE });
    assert_eq!(seat(&world).drill(), Some(k as u8));
    world
}

#[test]
fn one_who_falls_is_back_at_once_and_one_who_wants_to_goes_home() {
    for (k, (title, _)) in ABOUT.into_iter().enumerate() {
        let mut world = there(k);
        let pad = level(k as u8).stages[0].pad;
        // Off the side of it.
        world.seats[0].as_mut().unwrap().heading = 1.57;
        let mut steps = 0;
        while !alone(&mut world, Input { up: true, ..Input::NONE }).iter().any(|event| matches!(event, Event::Returned { .. })) {
            steps += 1;
            assert!(steps < 150, "{title}: still falling");
        }
        let own = seat(&world);
        assert!((own.runner.pos - pad).length() < 8.0 && own.heading == 0.0);
        alone(&mut world, Input::NONE);
        alone(&mut world, acts(HOME));
        assert_eq!((seat(&world).drill(), seat(&world).near()), (None, Some(Thing::Computer)));
    }
}

#[test]
fn one_who_gets_there_some_other_way_is_told_what_was_missing() {
    // Over the gap of the sprint by being put there.
    let mut world = there(3);
    world.seats[0].as_mut().unwrap().runner = Runner::new(vec3(140.0, 0.0, 0.0), 0.0);
    let mut back = false;
    for _ in 0..60 {
        back |= alone(&mut world, Input::NONE).iter().any(|event| matches!(event, Event::Returned { .. }));
    }
    let run = seat(&world).run.as_ref().unwrap();
    assert!(back && run.missed == did::SPRINT && run.said > 0 && run.at() == 0);
    let mut d = DrawList::new();
    world.draw_seat(0, &mut d);
    let texts = drawn(&d);
    assert!(texts.contains("Once more, with a sprint."), "{texts}");
}

fn drawn(d: &DrawList) -> String {
    format!("{:?}", d)
}

#[test]
fn all_have_room_at_every_pad() {
    for (k, n) in stages() {
        let level = level(k as u8);
        let stage = &level.stages[n];
        for index in 0..SEATS {
            // Four side by side, and four at their backs or before them.
            let at = stage.pad + vec3((index / 4) as f32 * 5.0, ((index % 4) as f32 - 1.5) * 4.0, 0.0);
            let floor = level.town.solids.floor(at + vec3(0.0, 0.0, 1.0), 3.0).unwrap_or_else(|| panic!("{}: no floor", named(k, n)));
            assert!((floor.at.z - at.z).abs() < 0.1, "{}: friend {index} stands at {at:?} over {:?}", named(k, n), floor.at);
            assert!(level.town.solids.fits(&parkour::runner::RUNNER.body, at + vec3(0.0, 0.0, 0.1)), "{}", named(k, n));
        }
        assert!(Mode::Ground == Runner::new(stage.pad, 0.0).mode);
    }
}

#[test]
fn the_names_of_what_is_learnt_are_kept_by() {
    for all in [0, 1, 0b1010_0000_0001, 0b1111_1111_1111] {
        assert_eq!(drill::learnt(&drill::names(all)), all);
    }
    assert_eq!(drill::learnt(&["no_such_drill".to_string()]), 0);
}

#[test]
fn a_stage_can_be_done_by_one_who_sprints_all_the_way() {
    let moves = Tuning::default().moves;
    for (k, n) in stages() {
        let stage = &level(k as u8).stages[n];
        let done = (-6..=6).filter(|by| {
            plays(level(k as u8), n, |runner, step| {
                let mut seems = runner.clone();
                seems.pos.x += if matches!(runner.mode, Mode::Hang { .. }) { 0.0 } else { *by as f32 * 2.0 };
                let want = (stage.play)(&seems, step);
                // The dive wants a new press of it.
                Want { sprint: want.sprint || runner.mode == Mode::Ground, ..want }
            }, &moves).done
        }).count();
        assert!(done > 2, "{}: done by {done}", named(k, n));
    }
}
