//! Races: flags planted and taken up, the clock, whose times are kept, the runs that are shown
//! again and how near they are to what was run, and every race of the island's own run from its
//! first flag to its second.

use engine::prelude::*;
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
    assert_eq!(press(&mut world, 0, USE), [Event::Opened { seat: 0 }]);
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
    // Three of each, and as many planted ones, are what is kept.
    println!("{all} bytes in all");
    assert!(all * 6 < KEPT);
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
