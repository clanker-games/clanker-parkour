//! Races: flags planted and taken up, the clock, whose times are kept, the runs that are shown
//! again and how near they are to what was run, and every race of the island's own run from its
//! first flag to its second.

use engine::prelude::*;
use parkour::areas::is_ground;
use parkour::figure::Joints;
use parkour::home::{self, Thing};
use parkour::pale::Pale;
use parkour::phone::Page;
use parkour::pose::Style;
use parkour::race::{APART, Course, EACH, KEPT, LONGEST, No, Race, TIMES, WHOLE, clock, trials};
use parkour::runner::{Mode, Runner, Want};
use parkour::town::town;
use parkour::{DROP, Event, FLAG, HOME, LEDGES, PHONE, SEATS, SPRINT, Seat, Start, Tuning, USE, World};

#[allow(dead_code)]
mod explore;

fn acts(act: Act) -> Input {
    Input { actions: act.bit(), ..Input::NONE }
}

const UP: Input = Input { up: true, ..Input::NONE };
const DOWN: Input = Input { down: true, ..Input::NONE };
const A: Input = Input { a: true, ..Input::NONE };

fn step(world: &mut World, inputs: &[Input; SEATS]) -> Vec<Event> {
    let mut events = Vec::new();
    world.step_players(inputs, &mut events);
    world.check_invariants().unwrap();
    // What hints count is left out.
    events.retain(|event| !matches!(event, Event::Practised { .. }));
    events
}

/// `input` held by seat `index` for some steps, the others at rest.
fn holds(world: &mut World, index: usize, input: Input, steps: usize) -> Vec<Event> {
    let mut inputs = [Input::NONE; SEATS];
    inputs[index] = input;
    (0..steps).flat_map(|_| step(world, &inputs)).collect()
}

fn press(world: &mut World, index: usize, act: Act) -> Vec<Event> {
    let mut events = holds(world, index, acts(act), 1);
    events.extend(holds(world, index, Input::NONE, 1));
    events
}

fn seat(world: &World, index: usize) -> &Seat {
    world.seat(index).unwrap()
}

/// Four on the street, whom all see.
fn street() -> World {
    let mut world = World::new(1, Tuning { start: Start::Street, ..Tuning::default() });
    step(&mut world, &[UP; SEATS]);
    for _ in 0..20 {
        step(&mut world, &[Input::NONE; SEATS]);
    }
    world
}

/// The street with a race on it that seat 0 planted, `steps` of running long.
fn raced(steps: usize) -> World {
    let mut world = street();
    press(&mut world, 0, FLAG);
    holds(&mut world, 0, UP, steps);
    let events = press(&mut world, 0, FLAG);
    assert!(events.contains(&Event::RacePlanted { seat: 0 }), "{events:?}");
    world
}

/// Seat `index` goes on the mark of the first race by its flag, and runs it with `input`.
fn runs(world: &mut World, index: usize, input: Input) -> (u32, bool) {
    let mark = world.races.planted[0].start;
    let own = world.seats[index].as_mut().unwrap();
    (own.racing, own.runner) = (None, Runner::new(mark.at, 0.0));
    assert!(press(world, index, USE).contains(&Event::OnTheMark { seat: index as u32 }));
    for _ in 0..600 {
        for event in holds(world, index, input, 1) {
            if let Event::Raced { seat, steps, best } = event {
                assert_eq!(seat, index as u32);
                return (steps, best);
            }
        }
    }
    panic!("player {index} did not get there");
}

fn sprints() -> Input {
    Input { actions: SPRINT.bit(), ..UP }
}

#[test]
fn two_flags_are_a_race_and_the_way_between_its_first_time() {
    let mut world = street();
    let from = seat(&world, 0).runner.pos;
    assert_eq!(press(&mut world, 0, FLAG), [Event::FlagPlanted { seat: 0, at: from }]);
    // The clock waits for the first button.
    holds(&mut world, 0, Input::NONE, 50);
    assert_eq!(seat(&world, 0).racing.as_ref().unwrap().since, None);
    let events = holds(&mut world, 0, UP, 120);
    assert!(events.contains(&Event::SetOff { seat: 0 }));
    let events = holds(&mut world, 0, Input { actions: FLAG.bit(), ..UP }, 1);
    assert!(events.contains(&Event::RacePlanted { seat: 0 }), "{events:?}");
    let race = &world.races.planted[0];
    assert_eq!((race.start.at, race.runs.len()), (from, 1));
    // The flag is planted before that step's running.
    assert_eq!(race.runs[0].steps, 120);
    assert!(!race.runs[0].track.is_empty() && race.runs[0].track.steps() == 120);
    assert_eq!(world.races.news.len(), 1);
    assert_eq!(world.races.title(Course::Planted(race.id)), "Street");
}

#[test]
fn a_run_is_read_again_whenever_the_second_flag_was_planted() {
    // At every step between two that a run takes in, and with the state sent as it stands on
    // the way, as to a friend who comes in.
    for steps in 60..80 {
        let world = raced(steps);
        assert_eq!(world.races.planted[0].runs.len(), 1, "{steps}");
        let sent: World = serde_json::from_str(&serde_json::to_string(&world).unwrap()).unwrap_or_else(|error| panic!("{steps}: {error}"));
        assert!(sent == world);
        World::load(1, Tuning::default(), &world.world_save().unwrap()).unwrap_or_else(|error| panic!("{steps}: {error}"));
    }
}

#[test]
fn a_race_marked_out_at_a_run_has_no_time_and_one_in_the_air_waits_for_the_ground() {
    let mut world = street();
    holds(&mut world, 0, UP, 60);
    // Off the ground as it is pressed.
    holds(&mut world, 0, Input { a: true, ..UP }, 6);
    assert_eq!(seat(&world, 0).runner.mode, Mode::Air);
    let events = holds(&mut world, 0, Input { actions: FLAG.bit(), ..UP }, 1);
    assert!(!events.iter().any(|event| matches!(event, Event::FlagPlanted { .. })));
    let events = holds(&mut world, 0, UP, 90);
    assert_eq!(events.iter().filter(|event| matches!(event, Event::FlagPlanted { .. })).count(), 1);
    assert!(!seat(&world, 0).racing.as_ref().unwrap().rested);
    holds(&mut world, 0, UP, 40);
    press(&mut world, 0, FLAG);
    assert!(world.races.planted[0].runs.is_empty() && seat(&world, 0).racing.is_none());
}

#[test]
fn a_friend_beats_a_time_and_all_are_told_and_a_worse_one_takes_nothing_away() {
    let mut world = raced(160);
    let first = world.races.planted[0].runs[0].steps;
    let (steps, best) = runs(&mut world, 1, sprints());
    assert!(best && steps < first, "{steps} after {first}");
    let race = |world: &World| world.races.planted[0].runs.iter().map(|run| (run.who, run.steps)).collect::<Vec<_>>();
    let (one, two) = (seat(&world, 0).who, seat(&world, 1).who);
    assert_eq!(race(&world), [(two, steps), (one, first)]);
    assert!(world.races.news.iter().any(|news| !news.planted && news.who == two));
    // A second go that is slower.
    let (slow, best) = runs(&mut world, 1, UP);
    assert!(!best && slow > steps);
    assert_eq!(race(&world), [(two, steps), (one, first)]);
    let done = seat(&world, 1).racing.as_ref().unwrap().done.unwrap();
    assert_eq!((done.own, done.best.unwrap().0), (Some(steps), steps));
    // The same time as the best is no better than it.
    let (same, best) = runs(&mut world, 2, sprints());
    assert!(!best && same == steps, "{same}, {steps}");
    assert_eq!(race(&world)[0].0, two);
}

/// By how each ran then, whatever they or who races them have picked since.
#[test]
fn a_pale_runner_runs_as_the_one_it_was_did() {
    let mut world = street();
    world.seats[1].as_mut().unwrap().look.run = 1;
    press(&mut world, 0, FLAG);
    holds(&mut world, 0, UP, 160);
    press(&mut world, 0, FLAG);
    runs(&mut world, 1, sprints());
    world.seats[1].as_mut().unwrap().look.run = 0;
    let styles = |world: &World| world.races.planted[0].runs.iter().map(|run| run.style).collect::<Vec<_>>();
    assert_eq!(styles(&world), [Style::Light, Style::Athletic]);
    let mark = world.races.planted[0].start;
    let own = world.seats[2].as_mut().unwrap();
    (own.racing, own.runner) = (None, Runner::new(mark.at, 0.0));
    press(&mut world, 2, USE);
    holds(&mut world, 2, UP, 60);
    let pales: Vec<Style> = seat(&world, 2).racing.as_ref().unwrap().pales.iter().map(Pale::style).collect();
    assert!(pales.contains(&Style::Light) && seat(&world, 2).gait.style == Style::Athletic, "{pales:?}");
    // What is kept of it has it, and what an older game kept says nothing.
    let mut kept = serde_json::to_value(world.races.kept()).unwrap();
    let again = |kept: &serde_json::Value| parkour::race::Races::from_kept(serde_json::from_value(kept.clone()).unwrap(), &world.tuning.moves).planted[0].runs[0].style;
    assert_eq!(again(&kept), Style::Light);
    kept["flags"][0]["runs"][0].as_object_mut().unwrap().remove("style").unwrap();
    assert_eq!(again(&kept), Style::Athletic);
}

#[test]
fn use_is_another_go_at_once_and_flag_is_out_of_it() {
    let mut world = raced(160);
    let mark = world.races.planted[0].start.at;
    // From where it ended, the race of the time that is still shown.
    assert!(press(&mut world, 0, USE).contains(&Event::OnTheMark { seat: 0 }));
    assert_eq!(seat(&world, 0).runner.pos, mark);
    assert_eq!(seat(&world, 0).racing.as_ref().unwrap().pales.len(), 1);
    holds(&mut world, 0, UP, 70);
    assert_eq!(seat(&world, 0).racing.as_ref().unwrap().since, Some(70));
    // Held as it is pressed, so the clock goes from the next step on.
    holds(&mut world, 0, Input { actions: USE.bit(), ..UP }, 1);
    let racing = seat(&world, 0).racing.as_ref().unwrap();
    assert!((seat(&world, 0).runner.pos - mark).length() < 1.0 && racing.since == Some(1));
    assert_eq!(press(&mut world, 0, FLAG), [Event::RaceLeft { seat: 0 }]);
    assert!(seat(&world, 0).racing.is_none() && world.races.planted.len() == 1);
    // One who only runs by the flags is in no race.
    holds(&mut world, 0, UP, 200);
    assert!(seat(&world, 0).racing.is_none());
}

#[test]
fn flags_are_taken_up_by_who_planted_them_with_two_presses() {
    let mut world = raced(100);
    let mark = world.races.planted[0].start.at;
    for index in [1, 0] {
        let own = world.seats[index].as_mut().unwrap();
        (own.racing, own.runner) = (None, Runner::new(mark, 0.0));
    }
    // A friend's press there plants a flag of their own.
    assert!(matches!(press(&mut world, 1, FLAG)[..], [Event::FlagPlanted { seat: 1, .. }]));
    assert_eq!(press(&mut world, 0, FLAG), []);
    assert_eq!(world.races.planted.len(), 1);
    // Friends in it are out of it as the flags go.
    let own = world.seats[2].as_mut().unwrap();
    own.runner = Runner::new(mark, 0.0);
    press(&mut world, 2, USE);
    holds(&mut world, 2, UP, 10);
    let events = press(&mut world, 0, FLAG);
    assert!(events.contains(&Event::FlagsUp { seat: 0 }) && world.races.planted.is_empty());
    holds(&mut world, 2, UP, 2);
    assert!(seat(&world, 2).racing.is_none());
    // And a first flag alone, where it stands.
    press(&mut world, 0, FLAG);
    assert!(seat(&world, 0).racing.is_some());
    assert_eq!(press(&mut world, 0, FLAG), [Event::FlagsUp { seat: 0 }]);
    assert!(seat(&world, 0).racing.is_none());
}

#[test]
fn a_flag_is_refused_too_near_and_one_too_many_and_after_too_long() {
    let mut world = street();
    press(&mut world, 0, FLAG);
    holds(&mut world, 0, UP, 32);
    holds(&mut world, 0, Input::NONE, 20);
    let off = (seat(&world, 0).runner.pos - seat(&world, 0).racing.as_ref().unwrap().start.at).length();
    assert!(off > 11.0 && off < APART, "{off}");
    press(&mut world, 0, FLAG);
    assert_eq!(seat(&world, 0).hand.no.map(|no| no.0), Some(No::TooNear));
    assert!(seat(&world, 0).racing.is_some());
    // It is still being marked out.
    holds(&mut world, 0, UP, 60);
    press(&mut world, 0, FLAG);
    assert_eq!(world.races.planted.len(), 1);
    let race = world.races.planted[0].clone();
    while world.races.planted.len() < EACH {
        let id = world.races.next;
        world.races.planted.push(Race { id, ..race.clone() });
        world.races.next += 1;
    }
    holds(&mut world, 0, UP, 120);
    press(&mut world, 0, FLAG);
    assert_eq!(seat(&world, 0).hand.no.map(|no| no.0), Some(No::TooMany));
    // Three minutes at the most.
    press(&mut world, 1, FLAG);
    holds(&mut world, 1, UP, 4);
    world.seats[1].as_mut().unwrap().racing.as_mut().unwrap().since = Some(LONGEST);
    holds(&mut world, 1, Input::NONE, 1);
    assert!(seat(&world, 1).racing.is_none());
    assert_eq!(seat(&world, 1).hand.no.map(|no| no.0), Some(No::TooLong));
}

#[test]
fn going_home_or_away_to_train_is_out_of_a_race_and_things_at_home_come_first() {
    let mut world = raced(100);
    press(&mut world, 0, USE);
    holds(&mut world, 0, UP, 20);
    press(&mut world, 0, HOME);
    press(&mut world, 0, HOME);
    assert!(home::inside(seat(&world, 0).runner.pos) && seat(&world, 0).racing.is_none());
    // A press of use before the mirror is for the mirror, and no flag is planted there.
    let (at, heading) = Thing::Mirror.stand();
    world.seats[0].as_mut().unwrap().runner = Runner::new(at, heading);
    holds(&mut world, 0, Input::NONE, 2);
    press(&mut world, 0, FLAG);
    assert_eq!(seat(&world, 0).hand.no.map(|no| no.0), Some(No::NotHere));
    assert_eq!(press(&mut world, 0, USE), [Event::Opened { seat: 0, first: true }]);
}

#[test]
fn the_phone_has_every_race_and_goes_there() {
    let mut world = raced(100);
    press(&mut world, 1, PHONE);
    press(&mut world, 1, LEDGES);
    assert_eq!(seat(&world, 1).phone.as_ref().unwrap().page, Page::Races);
    // The planted one is the first of the list, and the island's own come after it.
    for _ in 0..2 {
        holds(&mut world, 1, DOWN, 1);
        holds(&mut world, 1, Input::NONE, 1);
    }
    let events = [holds(&mut world, 1, A, 1), holds(&mut world, 1, Input::NONE, 1)].concat();
    assert!(events.contains(&Event::OnTheMark { seat: 1 }), "{events:?}");
    let own = seat(&world, 1);
    assert_eq!(own.racing.as_ref().unwrap().course, Some(Course::Trial(1)));
    assert_eq!((own.runner.pos, own.phone.is_none()), (trials()[1].start.at, true));
    // Back to the radio, where up and down are stations again.
    press(&mut world, 1, PHONE);
    let was = seat(&world, 1).radio;
    holds(&mut world, 1, DOWN, 1);
    assert_ne!(seat(&world, 1).radio, was);
}

#[test]
fn times_are_kept_one_a_player_and_whole_runs_only_of_the_best() {
    let mut world = raced(100);
    let run = world.races.planted[0].runs[0].clone();
    // As many as have come and gone, each a step slower than the last.
    for k in 1..TIMES as u32 + 4 {
        world.seats[1].as_mut().unwrap().who = 100 + k;
        world.races.planted[0].runs.retain(|run| run.who != 100 + k);
        runs(&mut world, 1, if k % 2 == 0 { UP } else { sprints() });
    }
    let kept = &world.races.planted[0].runs;
    assert_eq!(kept.len(), TIMES);
    assert!(kept.iter().take(WHOLE).all(|run| !run.track.is_empty()) && kept.iter().skip(WHOLE).all(|run| run.track.is_empty()));
    assert!(kept.iter().all(|other| other.steps <= run.steps + 10));
}

/// Runs a race of the island's own by the wants that `fly` finds for its line, as the seat's
/// own buttons.
fn flown(k: usize) -> (World, Vec<Runner>, u32) {
    let trial = &trials()[k];
    let flow = town().flows.iter().find(|flow| flow.name == trial.name).unwrap();
    // From where the mark is, which is clear of what stands beside it.
    let flow = &parkour::areas::Flow { from: trial.start.at, ..flow.clone() };
    let moves = Tuning::default().moves;
    let held = explore::flows::fly(town(), &moves, flow);
    assert_eq!(held.ended, None, "{}", trial.name);
    let mut world = street();
    press(&mut world, 0, PHONE);
    press(&mut world, 0, LEDGES);
    world.seats[0].as_mut().unwrap().phone.as_mut().unwrap().row = k as u32;
    let events = [holds(&mut world, 0, A, 1), holds(&mut world, 0, Input::NONE, 2)].concat();
    assert!(events.contains(&Event::OnTheMark { seat: 0 }), "{}: {events:?}", trial.name);
    let mut seen = vec![seat(&world, 0).runner.clone()];
    let (mut leant, mut exact) = (0.0, seat(&world, 0).runner.clone());
    let on = held.held.last().copied().unwrap_or_default();
    for want in held.held.iter().copied().chain(std::iter::repeat_n(on, 40)) {
        // A stick that leans a fifth of the way is a key held one step of five.
        leant += want.go.length();
        let holds = leant > 0.99;
        leant -= if holds { 1.0 } else { 0.0 };
        // And put right where it would have gone.
        world.seats[0].as_mut().unwrap().runner = exact.clone();
        exact.step(town().place(), &moves, want, &mut Vec::new());
        for event in wants(&mut world, want, holds) {
            if let Event::Raced { steps, .. } = event {
                seen.push(seat(&world, 0).runner.clone());
                return (world, seen, steps);
            }
        }
        seen.push(seat(&world, 0).runner.clone());
    }
    panic!("{}: not over at {:?}, which ends at {:?}", trial.name, seat(&world, 0).runner.pos, trial.finish);
}

fn wants(world: &mut World, want: Want, holds_on: bool) -> Vec<Event> {
    let mut input = Input { a: want.jump, up: holds_on, ..Input::NONE };
    for (held, act) in [(want.drop, DROP), (want.sprint, SPRINT)] {
        input.actions |= if held { act.bit() } else { 0 };
    }
    if input.up {
        world.seats[0].as_mut().unwrap().heading = want.go.angle();
    }
    holds(world, 0, input, 1)
}

/// How far the joints of a pale runner are from those of the one it was, at the most and in
/// the middle of all.
fn apart(track: &parkour::track::Track, seen: &[Runner]) -> (f32, f32, f32) {
    let (place, moves) = (town().place(), Tuning::default().moves);
    let mut pale = Pale::new(1, track.steps(), track, place).unwrap();
    let mut gait = parkour::gait::Gait::new(&seen[0], place);
    let (mut off, mut far) = (0.0_f32, Vec::new());
    for (step, runner) in seen.iter().enumerate().skip(1) {
        gait.step(runner, place);
        pale.step(track, step as u32, place, &moves);
        let (joints, at) = pale.joints(track, step as u32, place).unwrap();
        off = off.max((at - runner.shown()).length());
        let own = Joints::of(&gait.shown, &gait.frame(runner));
        let both = [(own.hips, joints.hips), (own.neck, joints.neck), (own.wrists[0], joints.wrists[0]), (own.wrists[1], joints.wrists[1]), (own.ankles[0], joints.ankles[0]), (own.ankles[1], joints.ankles[1])];
        far.push(both.into_iter().map(|(a, b)| (a - b).length()).sum::<f32>() / 6.0);
    }
    let middle = far.iter().sum::<f32>() / far.len() as f32;
    (off, far.into_iter().fold(0.0, f32::max), middle)
}

#[test]
fn each_race_of_the_island_is_run_and_shown_again_as_it_was() {
    assert_eq!(trials().len(), town().flows.len());
    let mut all = 0;
    for (k, trial) in trials().iter().enumerate() {
        assert!(trial.title.len() <= 18 && trial.title != trial.name, "{} has no title", trial.name);
        let (world, seen, steps) = flown(k);
        let run = &world.races.boards[0].runs[0];
        assert_eq!((run.steps, run.track.steps(), seen.len() as u32), (steps, steps, steps + 1));
        let (off, most, middle) = apart(&run.track, &seen);
        let size = run.track.size();
        println!("{:<18} {:>6} s, {size} bytes, off {off:.2}, joints {most:.1} at most and {middle:.2}", trial.title, clock(steps));
        assert!(off < 2.0, "{}: {off} units off its way", trial.name);
        assert!(middle < 2.0, "{}: held {middle} units from how it was", trial.name);
        assert!(size as u32 * 60 / steps < 200, "{size} bytes for {steps} steps");
        all += size;
    }
    // Three of each, and a fifth of all for planted ones, are what is kept. Past that the
    // longest of the third best goes first.
    println!("{all} bytes in all");
    assert!(all * 3 + KEPT / 5 < KEPT);
}

#[test]
fn a_tumble_a_swing_and_a_climb_are_shown_again_too() {
    // Up two facades; and down from too high, up again and on.
    let place = town().place();
    let moves = Tuning::default().moves;
    let go = |heading: f32| Want { go: Vec2::from_angle(heading), ..Want::default() };
    for (start, press) in [(Start::Tower, 40), (Start::Wall, 40), (Start::Street, 0)] {
        let (at, heading) = start.slot(0);
        let at = if start == Start::Street { at + vec3(0.0, 0.0, 130.0) } else { at };
        let mut runner = Runner::new(at, heading);
        let mut track = parkour::track::Track::default();
        track.add(0, &runner, false);
        let mut seen = vec![runner.clone()];
        for step in 1..=700_u32 {
            let want = Want { jump: press > 0 && step % 60 < 20, ..go(heading) };
            runner.step(place, &moves, want, &mut Vec::new());
            track.add(step, &runner, step == 700);
            seen.push(runner.clone());
        }
        let (off, most, middle) = apart(&track, &seen);
        let modes: std::collections::BTreeSet<String> = seen.iter().map(|runner| format!("{:?}", runner.mode).split([' ', '{']).next().unwrap().to_string()).collect();
        println!("{start:?} {modes:?} off {off:.2}, joints {most:.1} at most and {middle:.2}, {} bytes", track.size());
        assert!(off < 3.0 && middle < 1.5, "{start:?}: {off}, {middle}");
        // It is the same after a save.
        let text = serde_json::to_string(&track).unwrap();
        assert_eq!(serde_json::from_str::<parkour::track::Track>(&text).unwrap(), track);
    }
}

/// A way marked out from the street by seat 0, with a middle flag after so many steps of running,
/// and the second as many further on.
fn by_a_middle(steps: usize) -> World {
    let mut world = street();
    press(&mut world, 0, FLAG);
    holds(&mut world, 0, UP, steps);
    let events = press(&mut world, 0, USE);
    assert!(events.iter().any(|event| matches!(event, Event::FlagPlanted { .. })), "{events:?}");
    holds(&mut world, 0, UP, steps);
    let events = press(&mut world, 0, FLAG);
    assert!(events.contains(&Event::RacePlanted { seat: 0 }), "{events:?}");
    world
}

fn at(world: &mut World, index: usize, at: Vec3) {
    world.seats[index].as_mut().unwrap().runner = Runner::new(at, 0.0);
}

#[test]
fn a_middle_flag_has_to_be_gone_by() {
    let mut world = by_a_middle(70);
    let race = world.races.planted[0].clone();
    assert_eq!((race.rules.by.len(), race.rules.no_ground, race.runs.len()), (1, false, 1));
    assert_eq!(race.runs[0].rules, race.rules.number());
    assert_ne!(race.runs[0].rules, 0);
    // By it on the way: the race is run.
    let events = {
        press(&mut world, 0, USE);
        holds(&mut world, 0, sprints(), 200)
    };
    assert_eq!(events.iter().filter(|event| **event == Event::WentBy { seat: 0 }).count(), 1);
    assert!(events.iter().any(|event| matches!(event, Event::Raced { seat: 0, .. })) && !events.contains(&Event::Missed { seat: 0 }));
    // Another way round it: told once at the second flag, and the clock goes on.
    let aside = vec3(0.0, 0.0, 30.0);
    press(&mut world, 1, HOME);
    at(&mut world, 1, race.start.at);
    press(&mut world, 1, USE);
    holds(&mut world, 1, UP, 3);
    at(&mut world, 1, race.start.at + aside);
    holds(&mut world, 1, UP, 3);
    at(&mut world, 1, race.finish + aside);
    holds(&mut world, 1, UP, 3);
    at(&mut world, 1, race.finish);
    let events = holds(&mut world, 1, Input::NONE, 30);
    assert_eq!(events.iter().filter(|event| **event == Event::Missed { seat: 1 }).count(), 1, "{events:?}");
    let racing = seat(&world, 1).racing.as_ref().unwrap();
    assert!(racing.done.is_none() && racing.been == 0 && racing.since == Some(39), "{racing:?}");
    let said = |world: &World| {
        let mut d = DrawList::new();
        world.draw_seat(1, &mut d);
        serde_json::to_string(&d).unwrap()
    };
    assert!(said(&world).contains("You missed a flag."));
    // Back for it, and there again: that is the race.
    at(&mut world, 1, race.rules.by[0]);
    assert!(holds(&mut world, 1, Input::NONE, 1).contains(&Event::WentBy { seat: 1 }));
    assert!(said(&world).contains("1 of 1 middle flag"));
    at(&mut world, 1, race.finish);
    assert!(matches!(holds(&mut world, 1, Input::NONE, 1)[..], [Event::Raced { seat: 1, .. }]));
}

#[test]
fn middle_flags_are_gone_by_in_any_order_and_no_more_than_three_are_planted() {
    let mut world = street();
    press(&mut world, 0, FLAG);
    let start = seat(&world, 0).runner.pos;
    let refused = |world: &World| seat(world, 0).hand.no.map(|no| no.0);
    // Too near the first, and too near one another but for the one one stands by.
    at(&mut world, 0, start + vec3(15.0, 0.0, 0.0));
    press(&mut world, 0, USE);
    assert_eq!(refused(&world), Some(No::TooClose));
    let places = [40.0, 80.0, 120.0].map(|along| start + vec3(along, 0.0, 0.0));
    for place in places {
        at(&mut world, 0, place);
        press(&mut world, 0, USE);
    }
    assert_eq!(seat(&world, 0).racing.as_ref().unwrap().by.len(), 3);
    at(&mut world, 0, start + vec3(160.0, 0.0, 0.0));
    press(&mut world, 0, USE);
    assert_eq!(refused(&world), Some(No::NoMore));
    at(&mut world, 0, places[1]);
    assert_eq!(press(&mut world, 0, USE), [Event::FlagsUp { seat: 0 }]);
    assert_eq!(seat(&world, 0).racing.as_ref().unwrap().by.len(), 2);
    at(&mut world, 0, start + vec3(160.0, 0.0, 0.0));
    press(&mut world, 0, FLAG);
    let race = world.races.planted[0].clone();
    // The far one first.
    press(&mut world, 0, USE);
    holds(&mut world, 0, UP, 1);
    for (place, been) in [(places[2], 0b10), (places[0], 0b11)] {
        at(&mut world, 0, place);
        holds(&mut world, 0, UP, 1);
        assert_eq!(seat(&world, 0).racing.as_ref().unwrap().been, been);
    }
    at(&mut world, 0, race.finish);
    assert!(holds(&mut world, 0, UP, 1).iter().any(|event| matches!(event, Event::Raced { .. })));
}

#[test]
fn use_plants_nothing_in_a_race_of_two_flags_and_a_press_in_the_air_waits() {
    // What was two flags is two flags, and the same number of rules as before there were any.
    let world = raced(100);
    let race = &world.races.planted[0];
    assert!(race.rules.is_plain() && race.runs[0].rules == 0);
    let text = serde_json::to_string(race).unwrap();
    assert!(!text.contains("rules"), "{text}");
    let mut world = street();
    press(&mut world, 0, FLAG);
    holds(&mut world, 0, UP, 60);
    holds(&mut world, 0, Input { a: true, ..UP }, 6);
    assert_eq!(seat(&world, 0).runner.mode, Mode::Air);
    holds(&mut world, 0, Input { actions: USE.bit(), ..UP }, 1);
    assert!(seat(&world, 0).racing.as_ref().unwrap().by.is_empty());
    holds(&mut world, 0, UP, 60);
    assert_eq!(seat(&world, 0).racing.as_ref().unwrap().by.len(), 1);
}

/// A race over two boxes' height that seat 0 marked out with no foot on the ground, from the top
/// of a roof along it.
fn on_a_roof() -> World {
    let mut world = World::new(1, Tuning { start: Start::Roof, ..Tuning::default() });
    step(&mut world, &[UP; SEATS]);
    for _ in 0..20 {
        step(&mut world, &[Input::NONE; SEATS]);
    }
    let (from, to) = ends_on_a_roof();
    let own = world.seats[0].as_mut().unwrap();
    own.put(from, (to - from).ground().angle());
    holds(&mut world, 0, Input::NONE, 5);
    press(&mut world, 0, FLAG);
    holds(&mut world, 0, UP, 5);
    own_to(&mut world, 0, to);
    world
}

fn own_to(world: &mut World, index: usize, to: Vec3) {
    let own = world.seats[index].as_mut().unwrap();
    own.runner = Runner::new(to, own.heading);
}

/// Two places on the flats' roofs, a leap apart.
fn ends_on_a_roof() -> (Vec3, Vec3) {
    let flow = town().flows.iter().find(|flow| flow.name == "off the flats and out to sea").unwrap();
    (flow.from, flow.legs[1].1)
}

#[test]
fn a_run_that_never_touched_the_ground_may_forbid_it() {
    let mut world = on_a_roof();
    press(&mut world, 0, FLAG);
    assert_eq!(world.races.planted.len(), 1);
    assert_eq!(seat(&world, 0).may_forbid(&world.races), Some((world.races.planted[0].id, false)));
    let shows = seat(&world, 0).shows;
    assert_eq!(press(&mut world, 0, LEDGES), [Event::GroundRuled { seat: 0 }]);
    // Which is what the button is for then, and not the ledges.
    assert_eq!(seat(&world, 0).shows, shows);
    let race = world.races.planted[0].clone();
    assert!(race.rules.no_ground && race.runs[0].rules == race.rules.number() && race.rules.number() != 0);
    // There and back, as often as one likes.
    press(&mut world, 0, LEDGES);
    assert!(!world.races.planted[0].rules.no_ground && world.races.planted[0].runs[0].rules == 0);
    press(&mut world, 0, LEDGES);
    let kept = Save::of(&world.races.kept());
    let again = World::load(1, Tuning::default(), &kept).unwrap();
    assert!(again.races.planted[0].rules.no_ground && !again.races.planted[0].runs[0].old);

    // A friend who touches the ground is back on the mark, and stands there until they let go.
    own_to(&mut world, 1, race.start.at);
    press(&mut world, 1, USE);
    holds(&mut world, 1, UP, 5);
    own_to(&mut world, 1, Start::Street.slot(1).0);
    let events = holds(&mut world, 1, UP, 1);
    assert_eq!(events, [Event::Grounded { seat: 1 }]);
    let events = holds(&mut world, 1, UP, 60);
    assert!(events.contains(&Event::OnTheMark { seat: 1 }), "{events:?}");
    let own = seat(&world, 1);
    assert!((own.runner.pos - race.start.at).length() < 0.5 && own.racing.as_ref().unwrap().since.is_none());
    holds(&mut world, 1, Input::NONE, 1);
    let events = holds(&mut world, 1, UP, 5);
    assert!(events.contains(&Event::SetOff { seat: 1 }));
    // And once they have a time no one changes what it was run by.
    own_to(&mut world, 1, race.finish);
    assert!(holds(&mut world, 1, UP, 1).iter().any(|event| matches!(event, Event::Raced { seat: 1, .. })));
    assert_eq!(seat(&world, 0).may_forbid(&world.races), None);
}

#[test]
fn a_run_that_was_on_the_ground_may_not_forbid_it() {
    let world = raced(100);
    assert_eq!(seat(&world, 0).may_forbid(&world.races), None);
    // But for the second flag itself, which one comes down to.
    for (off, may) in [(5.0, true), (60.0, false)] {
        let mut world = on_a_roof();
        let down = Start::Street.slot(0).0;
        own_to(&mut world, 0, down + vec3(off, 0.0, 0.0));
        holds(&mut world, 0, UP, 1);
        own_to(&mut world, 0, down);
        press(&mut world, 0, FLAG);
        assert_eq!(seat(&world, 0).may_forbid(&world.races).is_some(), may, "{off}");
    }
}

/// All that seat 0 is told.
fn told(world: &World) -> String {
    let mut d = DrawList::new();
    world.draw_seat(0, &mut d);
    serde_json::to_string(&d).unwrap()
}

/// Where seat 0 sees that it may not touch the ground.
fn forbidden(world: &World) -> Vec<Vec3> {
    let mut d = DrawList::new();
    world.draw_seat(0, &mut d);
    engine::parts::check_gpu::<World>(&d).unwrap();
    let marks = d.commands().iter().filter(|command| command.tag.is_some_and(|tag| tag.kind == "no_ground"));
    marks.map(|command| match &command.op {
        Op::Block { center, .. } => *center,
        other => panic!("{other:?}"),
    }).collect()
}

#[test]
fn the_ground_is_marked_where_and_when_it_may_not_be_touched() {
    // Of the island's own, one that forbids it does from the mark on, and another never.
    for (title, forbids) in [("Building site", true), ("Park boxes", true), ("Red trail", true), ("Flats to the sea", true), ("White houses", false)] {
        let trial = trials().iter().find(|trial| trial.title == title).unwrap();
        let mut world = street();
        own_to(&mut world, 0, trial.start.at);
        assert!(forbidden(&world).is_empty(), "{title}: before the race");
        press(&mut world, 0, USE);
        assert!(seat(&world, 0).racing.is_some(), "{title}");
        let marks = forbidden(&world);
        // From the flats' roof the ground is far down, and marked there.
        assert_eq!(marks.len() > 40, forbids, "{title}: {}", marks.len());
        assert!(marks.iter().all(|at| is_ground(*at) || (at.z - parkour::areas::WATER).abs() < 0.5), "{title}");
        holds(&mut world, 0, UP, 1);
        assert_eq!(told(&world).contains("Stay off the ground"), forbids, "{title}");
    }
    // One that begins on the ground allows it as far as its first middle flag, and says so.
    let mut world = by_a_middle(70);
    world.races.planted[0].rules.no_ground = true;
    let race = world.races.planted[0].clone();
    own_to(&mut world, 0, race.start.at);
    press(&mut world, 0, USE);
    holds(&mut world, 0, UP, 5);
    assert!(forbidden(&world).is_empty() && told(&world).contains("The ground is fine up to the middle flag"));
    own_to(&mut world, 0, race.rules.by[0] + vec3(0.0, 0.0, 6.0));
    holds(&mut world, 0, Input::NONE, 2);
    assert!(told(&world).contains("From here on, never touch the ground!"));
    let few = forbidden(&world).len();
    seat_up(&mut world);
    holds(&mut world, 0, Input::NONE, 4);
    seat_up(&mut world);
    assert!(forbidden(&world).len() > few, "they spread from the runner");
}

/// Up in the air again, over where they are.
fn seat_up(world: &mut World) {
    let own = world.seats[0].as_mut().unwrap();
    own.runner.pos.z += 6.0;
    own.runner.vel = Vec3::ZERO;
}

#[test]
fn what_is_marked_is_the_ground_and_all_the_ground_is_marked() {
    use parkour::areas::{ground_seen, underground};
    let solids = &town().solids;
    let mut stood = 0;
    // Wherever feet may stand, on the island and on the stairs down from it.
    for (x, y) in (-150..150).flat_map(|x| (-150..150).map(move |y| (x as f32 * 6.0 + 0.7, y as f32 * 6.0 + 0.3))) {
        if let Some(hit) = solids.floor(vec3(x, y, 2.95), 27.0).filter(|hit| hit.at.z > underground::DEEP && hit.normal.z > 0.9)
            && !parkour::areas::in_water(hit.at)
        {
            let seen = ground_seen(hit.at + vec3(0.0, 0.0, 0.2), solids);
            // What is a little under the sea is not seen, and the water over it is.
            if seen.is_some_and(|at| at.z == parkour::areas::WATER && hit.at.z < at.z) {
                continue;
            }
            // Under what stands in the sea there is water, and it is marked far under who stands on that.
            match seen {
                Some(at) if is_ground(hit.at) => assert!((at.z - hit.at.z).abs() < 0.1, "{:?}: {seen:?}", hit.at),
                _ => assert!(!is_ground(hit.at) && seen.is_none_or(|at| at.z < hit.at.z - 0.5), "{:?}: {seen:?}", hit.at),
            }
            stood += 1;
        }
    }
    assert!(stood > 10_000, "{stood}");
    // On the water of a pool in the underground, and not on its bed.
    for at in underground::drips() {
        assert!(ground_seen(*at, solids).is_some_and(|seen| (seen.z - at.z).abs() < 0.1), "{at:?}: {:?}", ground_seen(*at, solids));
    }
}

#[test]
fn middle_flags_by_any_order_say_when_the_ground_is_forbidden_and_the_last_ring_is_free() {
    for order in [[0, 1], [1, 0]] {
        let mut world = by_a_middle(70);
        let race = &mut world.races.planted[0];
        race.rules.no_ground = true;
        race.rules.by.push(race.rules.by[0] + vec3(40.0, 0.0, 0.0));
        let race = race.clone();
        own_to(&mut world, 0, race.start.at);
        press(&mut world, 0, USE);
        holds(&mut world, 0, UP, 3);
        for flag in order {
            own_to(&mut world, 0, race.rules.by[flag] + vec3(0.0, 0.0, 8.0));
            holds(&mut world, 0, Input::NONE, 1);
            let (few, told) = (forbidden(&world).len(), told(&world));
            assert_eq!(told.contains("From here on, never touch the ground!"), flag == 0, "{order:?}");
            assert!(few < 40 || order[1] != flag || flag != 0, "{order:?}: {few} at once");
            assert!(flag == 0 || order[0] == 0 || told.contains("The ground is fine up to the first middle flag"), "{order:?}");
        }
        for _ in 0..12 {
            seat_up(&mut world);
            holds(&mut world, 0, Input::NONE, 3);
        }
        // Over the last flag, which is on the ground: its ring is where one may come down.
        own_to(&mut world, 0, race.finish + vec3(20.0, 0.0, 14.0));
        let marks = forbidden(&world);
        assert!(marks.len() > 40 && marks.iter().all(|at| !parkour::race::is_there(*at, race.finish)), "{order:?}");
    }
}

#[test]
fn the_marks_are_seen_from_high_up_as_well() {
    for (title, up) in [("Flats to the sea", 0.0), ("Red trail", 0.0), ("Building site", 0.0)] {
        let trial = trials().iter().find(|trial| trial.title == title).unwrap();
        let mut world = street();
        own_to(&mut world, 0, trial.start.at + vec3(0.0, 0.0, up));
        press(&mut world, 0, USE);
        let own = seat(&world, 0);
        let camera = own.camera(&world.tuning);
        let clear = |at: &Vec3| {
            let off = *at + vec3(0.0, 0.0, 0.6) - camera.from;
            off.dot(camera.at - camera.from) > 0.0 && town().solids.ray(camera.from, *at + vec3(0.0, 0.0, 0.6)).is_none()
        };
        let marks = forbidden(&world);
        assert!((40..900).contains(&marks.len()), "{title}: {}", marks.len());
        assert!(marks.iter().filter(|at| clear(at)).count() > 10, "{title}: none is in view of {}", marks.len());
    }
}
