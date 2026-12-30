//! The game under rollback (the engine's A128), with no window and no network:
//! friends over the engine's packet link in memory, which is late and loses
//! packets by a seed. Each changes what they hold often, so guesses of the others
//! are wrong and frames are stepped again. All must settle on the world a
//! straight run of the settled inputs gives.
//!
//! What each has at home, their outfit and what they learnt, is in the match on every one of
//! them, one who comes in late too, and is theirs alone to keep.
//!
//! `cargo test --release --test together -- --nocapture --ignored` prints what a
//! match costs.

// The one place a clock is read: what the steps cost is the question here.
#![allow(clippy::disallowed_types)]

use std::time::{Duration, Instant};

use engine::prelude::*;
use net::{DirectRelay, Message, PacketHub, Relay, Rollback, RollbackLink};
use parkour::areas::{By, taghouse};
use parkour::hints::Practice;
use parkour::home::{Thing, Used};
use parkour::look::{FIRST, Look};
use parkour::radio::KeptRadio;
use parkour::runner::{Mode, Runner};
use parkour::race::trials;
use parkour::town::town;
use parkour::{DROP, Event, FLAG, HOME, Kept, LEDGES, PHONE, SEATS, SPRINT, Start, Tuning, USE, World, drill};

/// The window the shipped player plays a rollback match with.
const WINDOW: u32 = 12;

/// What a seat holds at a frame: at the wall and up it, along it into the others,
/// now and then a leap, a drop or a look round.
fn held(seat: u32, frame: u64) -> Input {
    let at = frame + u64::from(seat) * 37;
    let phase = at % 400;
    let input = Input {
        up: phase < 60,
        a: at % 45 < 4,
        left: (60..180).contains(&phase) && !(at / 9).is_multiple_of(5),
        right: (180..330).contains(&phase) && !(at / 11).is_multiple_of(6),
        look: if at.is_multiple_of(97) { (60, 0) } else { (0, 0) },
        ..Input::NONE
    };
    let input = if (at / 400).is_multiple_of(2) { with_sprint(input) } else { input };
    if (330..334).contains(&phase) { with_drop(input) } else { input }
}

fn with_sprint(mut input: Input) -> Input {
    input.actions |= SPRINT.bit();
    input
}

fn with_drop(mut input: Input) -> Input {
    input.actions |= DROP.bit();
    input
}

/// What a seat holds who runs at one of the moves' places: on ahead, a press that is
/// held from `press` on, a little apart for each, and toward a wall at one side for two of them.
fn ahead(seat: u32, frame: u64, press: u64) -> Input {
    let press = press + u64::from(seat) * 2;
    let on = (press..press + 40).contains(&frame);
    let late = frame > press + 60 && frame % 30 < 5;
    let input = Input { up: true, a: on || late, left: on && seat == 1, right: on && seat == 2, ..Input::NONE };
    // Two of them at a sprint.
    if seat % 2 == 1 { with_sprint(input) } else { input }
}

/// What a seat holds at a frame, and what goes with it.
type Holds = (fn(u32, u64, u64) -> Input, u64);

struct Friend {
    holds: Holds,
    link: RollbackLink<World, DirectRelay<net::MemoryPackets>>,
    settled: Vec<Vec<Input>>,
    seat: u32,
    again: u64,
    took: Vec<Duration>,
}

impl Friend {
    fn new(hub: &PacketHub, players: u32, seat: u32, start: &World, holds: Holds) -> Friend {
        let relay = DirectRelay::new(SEATS as u32, seat, 7, hub.packets(seat));
        let mut rollback = Rollback::new(SEATS as u32, seat, World::ROLLBACK_DELAY, WINDOW);
        for away in players..SEATS as u32 {
            rollback.unseated(away);
        }
        let link = RollbackLink::new(rollback, relay, start.clone());
        Friend { holds, link, settled: Vec::new(), seat, again: 0, took: Vec::new() }
    }

    fn done(&self, end: u64) -> bool {
        self.link.frame() >= end && self.settled.len() as u64 >= end
    }

    fn tick(&mut self, end: u64) {
        let began = Instant::now();
        let mut events = Vec::new();
        self.again += self.link.poll(&mut events, &mut self.settled).unwrap();
        if self.link.frame() < end {
            let local = (self.holds.0)(self.seat, self.link.frame(), self.holds.1);
            self.link.step(local, &mut events, &mut self.settled);
        }
        self.took.push(began.elapsed());
    }
}

/// `players` friends who play `end` frames before a facade, their packets two to
/// six ticks late and a tenth of them lost.
fn played(players: u32, end: u64) -> Vec<Friend> {
    let (friends, hung, shared) = played_at(Start::Wall, players, end);
    assert!(hung > end as usize / 4 && shared > 20, "hung {hung} steps, shared {shared}");
    friends
}

/// The same from any start, with how many steps they hung for, and how many two or
/// more hung from one ledge.
fn played_at(start: Start, players: u32, end: u64) -> (Vec<Friend>, usize, usize) {
    let world = World::new(1, Tuning { start, ..Tuning::default() });
    let (friends, _, seen) = one_world(world, (|seat, frame, _| held(seat, frame), 0), players, end, 100);
    (friends, seen.hung, seen.shared)
}

/// What was done in a match that settled.
#[derive(Default)]
struct Seen {
    /// Steps hung for, and those with two or more on one ledge.
    hung: usize,
    shared: usize,
    vaults: usize,
    along: usize,
    up: usize,
    swings: usize,
    slides: usize,
    rolls: usize,
    falls: usize,
    dives: usize,
    unders: usize,
}

/// `players` friends play `end` frames from `world`, and all end on the world that a
/// straight run of what they held gives, after stepping `again` frames or more again.
fn one_world(world: World, holds: Holds, players: u32, end: u64, again: u64) -> (Vec<Friend>, World, Seen) {
    let hub = PacketHub::new(SEATS as u32, 11, (2, 6), 100);
    let mut friends: Vec<Friend> = (0..players).map(|seat| Friend::new(&hub, players, seat, &world, holds)).collect();
    for _ in 0..end * 4 {
        if friends.iter().all(|friend| friend.done(end)) {
            break;
        }
        hub.tick();
        for friend in &mut friends {
            friend.tick(end);
        }
    }
    assert!(friends.iter().all(|friend| friend.done(end)), "the match did not end");
    let first = friends[0].settled.clone();
    assert!(friends.iter().all(|friend| friend.settled == first));
    let mut state = world;
    let mut seen = Seen::default();
    for inputs in &first {
        let mut events = Vec::new();
        state.step_players(inputs, &mut events);
        state.check_invariants().unwrap();
        for event in events {
            match event {
                Event::Vaulted { .. } => seen.vaults += 1,
                Event::WallRan { up: false, .. } => seen.along += 1,
                Event::WallRan { up: true, .. } => seen.up += 1,
                Event::Swung { .. } => seen.swings += 1,
                Event::Slid { .. } => seen.slides += 1,
                Event::Rolled { .. } => seen.rolls += 1,
                Event::Fell { .. } => seen.falls += 1,
                Event::Dived { .. } => seen.dives += 1,
                Event::WentUnder { .. } => seen.unders += 1,
                _ => {}
            }
        }
        let held: Vec<u32> = (state.seats.iter().flatten())
            .filter_map(|seat| match seat.runner.mode {
                Mode::Hang { ledge, .. } => Some(ledge),
                _ => None,
            })
            .collect();
        seen.hung += held.len();
        seen.shared += usize::from((0..held.len()).any(|k| held[..k].contains(&held[k])));
    }
    for friend in &friends {
        assert_eq!(friend.link.rollback().desync(), None);
        assert!(friend.again > again, "only {} stepped again", friend.again);
        assert!(*friend.link.state() == state, "player {} ended elsewhere", friend.seat + 1);
    }
    (friends, state, seen)
}

#[test]
fn four_friends_vault_run_walls_and_swing_on_one_world() {
    // All four go at each of the places made for the moves, a stride apart.
    let mut all = Seen::default();
    for trick in &town().tricks {
        let mut world = World::new(1, Tuning { start: Start::Street, ..Tuning::default() });
        world.step_players(&[Input::NONE; SEATS], &mut Vec::new());
        let way = (trick.to - trick.from).ground();
        for (index, seat) in world.seats.iter_mut().enumerate() {
            let seat = seat.as_mut().expect("all are in");
            let back = way.normalized() * (index as f32 * -2.0);
            seat.runner = Runner::new(trick.from + back.at_height(0.5), way.angle());
            seat.heading = way.angle();
        }
        for press in [4, 10, 16, 22, 28] {
            let (_, state, seen) = one_world(world.clone(), (ahead, press), 4, 160, 20);
            // What one who joins is sent.
            let sent = serde_json::to_string(&state).unwrap().len();
            assert!(sent < 12_900, "the state is {sent} bytes");
            all.vaults += seen.vaults;
            all.along += seen.along;
            all.up += seen.up;
            all.swings += seen.swings;
        }
    }
    println!("{} vaults, {} runs along, {} up, {} swings", all.vaults, all.along, all.up, all.swings);
    assert!(all.vaults > 20 && all.along > 10 && all.up > 10 && all.swings > 10);
}

/// What a seat holds who comes down from high up at a run: on ahead, and drop, for a slide
/// or a roll, pressed `press` steps in and again and again after that.
fn tumbles(seat: u32, frame: u64, press: u64) -> Input {
    let at = frame + u64::from(seat) * 3;
    let input = Input { up: true, a: at % 97 < 3, left: at % 120 > 90, ..Input::NONE };
    let input = if at % 70 < 45 { with_sprint(input) } else { input };
    if at >= press && (at - press) % 48 < 26 { with_drop(input) } else { input }
}

#[test]
fn four_friends_slide_roll_and_tumble_on_one_world() {
    let mut all = Seen::default();
    for (k, (_, start)) in Start::ALL.into_iter().enumerate() {
        let mut world = World::new(1, Tuning { start, ..Tuning::default() });
        world.step_players(&[Input::NONE; SEATS], &mut Vec::new());
        // In the tag house there is a floor overhead: they fall on its roof.
        let roof = if start == Start::Taghouse { taghouse::ROOF } else { 0.0 };
        for (index, seat) in world.seats.iter_mut().enumerate() {
            let seat = seat.as_mut().expect("all are in");
            seat.runner.pos.z += roof + [70.0, 95.0, 120.0, 160.0][(index + k) % 4];
            seat.heading += 1.1 * k as f32;
        }
        for press in [20, 44, 52, 60, 66] {
            let (_, state, seen) = one_world(world.clone(), (tumbles, press), 4, 300, 20);
            let sent = serde_json::to_string(&state).unwrap().len();
            // Eight limp at once, as on the tag house's roof, is the most of all this.
            assert!(sent < 13_400, "the state is {sent} bytes");
            all.slides += seen.slides;
            all.rolls += seen.rolls;
            all.falls += seen.falls;
        }
    }
    println!("{} slides, {} rolls, {} falls", all.slides, all.rolls, all.falls);
    assert!(all.slides > 100 && all.rolls > 30 && all.falls > 100);
}

/// What a seat holds who runs on and jumps every so often, and `press` steps after each jump
/// presses sprint anew, two of them, or drop, and drop again for a roll, now and then too late.
fn dives(seat: u32, frame: u64, press: u64) -> Input {
    let at = frame + u64::from(seat) * 5;
    let since = at % 62;
    let input = Input { up: true, a: since < 3, left: at % 250 > 225, ..Input::NONE };
    let first = (press..press + 4).contains(&since);
    let last = (press + 14..press + 18).contains(&since) && !at.is_multiple_of(5);
    match seat.is_multiple_of(2) {
        true if first => with_sprint(input),
        _ if first || last => with_drop(input),
        _ => input,
    }
}

#[test]
fn four_friends_dive_and_go_under_bars_on_one_world() {
    let mut all = Seen::default();
    let mut go = |mut world: World, places: &dyn Fn(usize) -> Option<(Vec3, f32)>| {
        world.step_players(&[Input::NONE; SEATS], &mut Vec::new());
        for (index, seat) in world.seats.iter_mut().enumerate() {
            let seat = seat.as_mut().expect("all are in");
            if let Some((at, heading)) = places(index) {
                seat.runner = Runner::new(at, heading);
                seat.heading = heading;
            }
        }
        for press in [7, 10, 13] {
            let (_, state, seen) = one_world(world.clone(), (dives, press), 4, 300, 20);
            let sent = serde_json::to_string(&state).unwrap().len();
            assert!(sent < 12_900, "the state is {sent} bytes");
            all.dives += seen.dives;
            all.unders += seen.unders;
            all.rolls += seen.rolls;
            all.falls += seen.falls;
        }
    };
    for (_, start) in Start::ALL {
        go(World::new(1, Tuning { start, ..Tuning::default() }), &|_| None);
    }
    // At each place that is made for one of them, a stride apart.
    for trick in town().tricks.iter().filter(|trick| matches!(trick.by, By::Dive | By::Bar)) {
        let way = (trick.to - trick.from).ground();
        for back in 0..6 {
            let at = |index: usize| {
                let back = way.normalized() * (index as f32 * -2.0 - back as f32 * 5.0);
                Some((trick.from + back.at_height(0.0), way.angle()))
            };
            go(World::new(1, Tuning { start: Start::Street, ..Tuning::default() }), &at);
        }
    }
    println!("{} dives, {} ways under a bar, {} rolls, {} falls", all.dives, all.unders, all.rolls, all.falls);
    assert!(all.dives > 100 && all.unders > 10 && all.rolls > 30 && all.falls > 30);
}

/// What a seat holds who is at the mirror or the computer: opens it, goes about in it by keys
/// and by the mouse, goes to a training place or leaves, runs and jumps there and goes home.
fn at_home(seat: u32, frame: u64, by: u64) -> Input {
    let at = frame + u64::from(seat) * 23 + by;
    let phase = at % 260;
    let act = |act: Act| Input { actions: act.bit(), ..Input::NONE };
    match phase {
        4..8 => act(USE),
        12..70 if seat.is_multiple_of(2) => Input { look: (((at * 7 % 41) as i16) - 20, ((at * 11 % 31) as i16) - 14), mouse_left: at.is_multiple_of(9), ..Input::NONE },
        12..70 => Input { down: at % 8 < 3, right: at % 14 > 9, ..Input::NONE },
        74..78 => Input { a: true, ..Input::NONE },
        90..220 => with_sprint(Input { up: true, a: at % 50 < 6, ..Input::NONE }),
        230..234 | 240..244 => act(HOME),
        _ => Input::NONE,
    }
}

#[test]
fn four_friends_dress_and_train_on_one_world() {
    let (mut dressed, mut went) = (0, 0);
    for by in [0, 9, 31] {
        let mut world = World::new(1, Tuning::default());
        world.step_players(&[Input { up: true, ..Input::NONE }; SEATS], &mut Vec::new());
        for (index, seat) in world.seats.iter_mut().enumerate() {
            let seat = seat.as_mut().expect("all are in");
            let (at, heading) = Thing::ALL[index / 2 % 2].stand();
            seat.runner = Runner::new(at, heading);
            seat.heading = heading;
        }
        let (friends, state, _) = one_world(world.clone(), (at_home, by), 4, 700, 60);
        let mut events = Vec::new();
        for inputs in &friends[0].settled {
            world.step_players(inputs, &mut events);
        }
        dressed += events.iter().filter(|event| matches!(event, Event::Dressed { .. })).count();
        went += events.iter().filter(|event| matches!(event, Event::WentTo { .. })).count();
        let sent = serde_json::to_string(&state).unwrap().len();
        assert!(sent < 12_900, "the state is {sent} bytes");
    }
    println!("dressed {dressed} times, went to a training place {went} times");
    assert!(dressed >= 2 && went >= 8);
}

/// What a seat holds who marks out a race straight on, or waits at a friend's, and then runs
/// it again and again, `by` steps after the others.
fn racing(seat: u32, frame: u64, by: u64) -> Input {
    let act = |act: Act| Input { actions: act.bit(), ..Input::NONE };
    let at = frame + u64::from(seat) * by;
    match at {
        ..200 if matches!(seat % 4, 0 | 3) => return Input::NONE,
        20..24 => return act(FLAG),
        // Two of eight have a flag in the middle of theirs.
        90..94 if seat % 4 == 1 => return Input { up: true, ..act(USE) },
        30..150 => return Input { up: true, ..Input::NONE },
        150..154 => return act(FLAG),
        ..200 => return Input::NONE,
        _ => {}
    }
    match (at - 200) % 230 {
        0..4 => act(USE),
        on @ 12..200 => {
            let input = Input { up: true, a: on % (50 + 9 * u64::from(seat)) < 4, ..Input::NONE };
            if on > 30 * u64::from(seat) { with_sprint(input) } else { input }
        }
        _ => Input::NONE,
    }
}

#[test]
fn four_and_eight_friends_plant_flags_and_race_on_one_world() {
    let (mut planted, mut raced, mut best, mut passed) = (0, 0, 0, 0);
    for (players, by) in [(4, 0), (4, 5), (4, 23), (8, 3)] {
        let mut world = World::new(1, Tuning { start: Start::Park, ..Tuning::default() });
        let (friends, state, _) = one_world(world.clone(), (racing, by), players, 1100, 60);
        let mut events = Vec::new();
        for inputs in &friends[0].settled {
            world.step_players(inputs, &mut events);
        }
        planted += events.iter().filter(|event| matches!(event, Event::RacePlanted { .. })).count();
        raced += events.iter().filter(|event| matches!(event, Event::Raced { .. })).count();
        best += events.iter().filter(|event| matches!(event, Event::Raced { best: true, .. })).count();
        let sent = serde_json::to_string(&state).unwrap().len();
        println!("{players} friends, {} races, {sent} bytes", state.races.planted.len());
        assert!(sent < 120_000, "the state is {sent} bytes");
        assert!(state.races.planted.iter().any(|race| race.runs.len() > 1));
        assert!(state.races.planted.iter().any(|race| race.rules.by.len() == 1 && !race.runs.is_empty()));
        passed += events.iter().filter(|event| matches!(event, Event::WentBy { .. })).count();
    }
    println!("{planted} planted, {raced} run, {best} of them the best");
    assert!(planted >= 5 && raced > 20 && best > 3 && passed > 5, "{passed} went by a middle flag");
}

/// What a seat holds in a race that forbids the ground, over the flats: they go off at all angles,
/// so that some keep up, and most come down and are back on the mark, over and over.
fn off_the_roof(seat: u32, frame: u64, _: u64) -> Input {
    let Some(at) = frame.checked_sub(10 + u64::from(seat) * 7) else {
        return Input::NONE;
    };
    match at % 160 {
        ..4 if at < 160 => Input { actions: USE.bit(), ..Input::NONE },
        20..24 => Input { look: (60 * seat as i16 - 200, 0), ..Input { up: true, ..Input::NONE } },
        24..140 => with_sprint(Input { up: true, a: (at + u64::from(seat)) % 40 < 4, ..Input::NONE }),
        _ => Input::NONE,
    }
}

#[test]
fn eight_friends_come_down_where_the_ground_is_forbidden_and_are_back_on_the_mark() {
    let course = trials().iter().position(|trial| trial.title == "Flats to the sea").unwrap();
    let mark = trials()[course].start;
    let mut world = World::new(1, Tuning::default());
    for seat in world.seats.iter_mut().flatten() {
        seat.put(mark.at, mark.heading);
    }
    let (friends, state, _) = one_world(world.clone(), (off_the_roof, 0), 8, 1100, 60);
    let mut events = Vec::new();
    for inputs in &friends[0].settled {
        world.step_players(inputs, &mut events);
        world.check_invariants().unwrap();
    }
    assert!(world == state);
    let count = |wanted: fn(&Event) -> bool| events.iter().filter(|event| wanted(event)).count();
    let (down, marks) = (count(|event| matches!(event, Event::Grounded { .. })), count(|event| matches!(event, Event::OnTheMark { .. })));
    println!("{down} times down and {marks} times on the mark");
    assert!(down >= 8 && marks >= down);
}

/// What a seat holds who plays tag: the first starts it, all run out and in
/// through one place, so that they get to one another, and now and then one goes out of it by a flag or on the phone, and
/// comes in again. `by` is another way to go about it.
fn tagging(seat: u32, frame: u64, by: u64) -> Input {
    let act = |act: Act| Input { actions: act.bit(), ..Input::NONE };
    let own = u64::from(seat);
    // On the phone from `at` on: out, on to a page `pages` further, and the first thing on it,
    // twice, as going out of a round asks for.
    let phones = |at: u64, pages: u64| match frame.checked_sub(at) {
        Some(0..3) => Some(act(PHONE)),
        Some(on) if (6..6 + pages * 6).contains(&on) => Some(if on % 6 < 3 { act(LEDGES) } else { Input::NONE }),
        Some(on) if (9 + pages * 6..12 + pages * 6).contains(&on) || (15 + pages * 6..18 + pages * 6).contains(&on) => Some(Input { a: true, ..Input::NONE }),
        Some(on) if on < 22 + pages * 6 => Some(Input::NONE),
        _ => None,
    };
    let first = phones(20, 2).filter(|_| seat == 0);
    let leaves = phones(620 + by, 0).filter(|_| seat == 1);
    let again = phones(760 + by, 0).filter(|_| seat == 1);
    if let Some(input) = first.or(leaves).or(again) {
        return input;
    }
    match frame {
        ..20 => Input { up: frame < 4, ..Input::NONE },
        20..60 => Input::NONE,
        // One plants a flag, which is the way out of it, and one goes home.
        900..903 if seat == 2 => act(FLAG),
        950..953 | 960..963 if seat == 3 => act(HOME),
        _ => {
            // Out and back in again, through the middle where they began, each by a way of their own.
            let at = frame + own * (7 + by);
            let out = at % 90 < 45;
            let input = Input { up: out, down: !out, a: at % (70 + own) < 4, left: at % (110 + by) < 9, right: at % 130 < 7, ..Input::NONE };
            if at % 160 < 90 { with_sprint(input) } else { input }
        }
    }
}

#[test]
fn four_and_eight_friends_play_tag_on_one_world() {
    let (mut began, mut touched, mut passed, mut left, mut joined) = (0, 0, 0, 0, 0);
    for (players, by, start) in [(2, 0, Start::Street), (4, 0, Start::Street), (4, 9, Start::Park), (4, 23, Start::Home), (4, 5, Start::Medina), (8, 3, Start::Street), (8, 31, Start::Medina), (8, 12, Start::Roof)] {
        let mut world = World::new(1, Tuning { start, ..Tuning::default() });
        let (friends, state, _) = one_world(world.clone(), (tagging, by), players, 2000, 60);
        let mut events = Vec::new();
        for inputs in &friends[0].settled {
            world.step_players(inputs, &mut events);
        }
        let of = |is: fn(&Event) -> bool| events.iter().filter(|event| is(event)).count();
        began += of(|event| matches!(event, Event::TagBegan { .. }));
        touched += of(|event| matches!(event, Event::Tagged { by: Some(_), .. }));
        passed += of(|event| matches!(event, Event::Tagged { by: None, .. }));
        left += of(|event| matches!(event, Event::TagLeft { .. }));
        joined += of(|event| matches!(event, Event::TagJoined { .. }));
        let sent = serde_json::to_string(&state).unwrap().len();
        println!("{players} friends at {start:?}, {sent} bytes, {:?}", state.tag.as_ref().map(|round| round.table().iter().map(|player| (player.seat, player.steps)).collect::<Vec<_>>()));
        assert!(sent < 40_000, "the state is {sent} bytes");
    }
    println!("{began} rounds, {touched} touches, {passed} passed on by one who left, {left} left, {joined} joined");
    assert!(began >= 6 && touched > 8 && left >= 8 && joined >= 4);
}

/// What a seat holds who asks for the way to a race of their own on the phone, runs along it for
/// a while and off it, takes the dots up, and asks for another's.
fn asking(seat: u32, frame: u64, by: u64) -> Input {
    let act = |act: Act| Input { actions: act.bit(), ..Input::NONE };
    let own = u64::from(seat);
    // The phone, its page of races, down to one of them, over to the way and there it is.
    let asks = |at: u64, down: u64| match frame.checked_sub(at)? {
        0..3 => Some(act(PHONE)),
        6..9 => Some(act(LEDGES)),
        on @ 12.. if on < 12 + down * 6 => Some(if on % 6 < 3 { Input { down: true, ..Input::NONE } } else { Input::NONE }),
        on if (15 + down * 6..18 + down * 6).contains(&on) => Some(Input { right: true, ..Input::NONE }),
        on if (21 + down * 6..24 + down * 6).contains(&on) => Some(Input { a: true, ..Input::NONE }),
        on => (on < 26 + down * 6).then_some(Input::NONE),
    };
    // Out again, it is on the race one is led to, with what takes the dots up chosen.
    let ends = |at: u64| match frame.checked_sub(at)? {
        0..3 => Some(act(PHONE)),
        9..12 => Some(Input { a: true, ..Input::NONE }),
        on => (on < 14).then_some(Input::NONE),
    };
    let phone = asks(20 + own * by, 1 + own * 2).or(ends(520 + own * 9)).or(asks(560 + own * by, own));
    phone.unwrap_or_else(|| {
        let at = frame + own * 17;
        let input = Input { up: frame > 4, left: at % 120 < 9, a: at % (80 + own) < 4, ..Input::NONE };
        if at % 200 < 120 { with_sprint(input) } else { input }
    })
}

#[test]
fn eight_friends_are_led_each_to_a_race_of_their_own_on_one_world() {
    for (by, start) in [(0, Start::Street), (3, Start::Medina)] {
        let mut world = World::new(1, Tuning { start, ..Tuning::default() });
        let (friends, state, _) = one_world(world.clone(), (asking, by), 8, 1000, 60);
        let mut events = Vec::new();
        let (mut most, mut led) = (0, 0);
        for inputs in &friends[0].settled {
            world.step_players(inputs, &mut events);
            let now = world.seats.iter().flatten().filter(|seat| seat.guide.is_some()).count();
            if now > led {
                most = most.max(serde_json::to_string(&world).unwrap().len());
            }
            led = led.max(now);
        }
        assert!(world == state);
        let asked = events.iter().filter(|event| matches!(event, Event::WayAsked { .. })).count();
        let took: Vec<_> = friends.iter().map(|friend| friend.took.iter().max().unwrap().as_millis()).collect();
        println!("{asked} ways asked for, {led} led at once, {most} bytes at the most, the longest ticks {took:?} ms");
        // One of them may have a race nearer than directions are offered to.
        assert!(asked >= 10 && led >= 7, "{asked} and {led}");
        assert!(most < 160_000, "the state is {most} bytes");
    }
}

/// What a seat has at home: an outfit like no other's but for the top, which has the color of
/// the last one's, and two places learnt.
fn at_their_home(seat: u32) -> Kept {
    let look = Look { shoes: 1 + seat as u8, hat: 1 + seat as u8, top: 4, top_color: [6, 6, 9, 9][seat as usize], run: seat as u8 % 2, ..FIRST[0] };
    Kept { look, learnt: drill::names(0b11 << (2 * seat)), radio: KeptRadio::default(), used: Used { mirror: true, computer: true }, dressed: true, met: true, practice: Practice { slide: 4 + seat, ..Practice::default() } }
}

/// What one holds who turns to the mirror and walks there.
fn over_to_the_mirror(seat: Option<&parkour::Seat>) -> Input {
    let Some(seat) = seat else { return Input::NONE };
    let way = (Thing::Mirror.stand().0 - seat.runner.pos).ground();
    if way.length() < 4.0 {
        return Input::NONE;
    }
    let half = std::f32::consts::PI;
    let off = (way.angle() - seat.heading + half).rem_euclid(2.0 * half) - half;
    let look = (off / Tuning::default().look_speed).clamp(-90.0, 90.0) as i16;
    Input { look: (look, 0), up: off.abs() < 0.3, ..Input::NONE }
}

/// A friend who keeps what is theirs: what their client wrote, in order.
struct Keeper {
    link: RollbackLink<World, DirectRelay<net::MemoryPackets>>,
    seat: u32,
    wrote: Vec<Kept>,
}

impl Keeper {
    fn new(mut link: RollbackLink<World, DirectRelay<net::MemoryPackets>>, seat: u32) -> Keeper {
        link.bring(&Save::of(&at_their_home(seat)));
        Keeper { link, seat, wrote: Vec::new() }
    }

    /// Steps on to frame `end`, running about from the first of it on, and at the mirror from
    /// frame `dress` on: open it, down four rows to what is under the hat, one on, and leave.
    fn tick(&mut self, end: u64, dress: u64) {
        let mut events = Vec::new();
        self.link.poll(&mut events, &mut Vec::new()).unwrap();
        let frame = self.link.frame();
        if frame < end {
            let act = |act: Act| Input { actions: act.bit(), ..Input::NONE };
            let input = match frame.checked_sub(dress) {
                // The fourth comes in where one starts, and walks over to it.
                None if self.seat == 3 => over_to_the_mirror(self.link.state().seat(3)),
                None => Input { left: frame % 40 < 4, right: (20..24).contains(&(frame % 40)), ..Input::NONE },
                Some(0..4) => act(USE),
                Some(on @ 10..50) => Input { down: on % 8 < 4, ..Input::NONE },
                Some(54..58) => Input { right: true, ..Input::NONE },
                Some(64..68) => act(USE),
                Some(_) => Input::NONE,
            };
            self.link.step(input, &mut events, &mut Vec::new());
        }
        if let Some(own) = self.link.take_own() {
            // As the shipped player does: not what is there as it is.
            let own: Kept = own.read().unwrap();
            if own != *self.wrote.last().unwrap_or(&at_their_home(self.seat)) {
                self.wrote.push(own);
            }
        }
    }
}

#[test]
fn an_outfit_and_what_was_learnt_come_along_with_one_who_comes_in_late_too() {
    const END: u64 = 1500;
    let hub = PacketHub::new(SEATS as u32, 23, (2, 6), 100);
    let start = |seat: u32| {
        let mut relay = DirectRelay::new(SEATS as u32, seat, 7, hub.packets(seat));
        (3..SEATS as u32).for_each(|seat| relay.absent(seat));
        let mut rollback = Rollback::new(SEATS as u32, seat, World::ROLLBACK_DELAY, WINDOW);
        (3..SEATS as u32).for_each(|seat| rollback.unseated(seat));
        // Each before the mirror, where they stay.
        let mut world = World::new(1, Tuning::default());
        let (at, heading) = Thing::Mirror.stand();
        for own in world.seats.iter_mut().flatten() {
            own.runner = Runner::new(at, heading);
            own.heading = heading;
        }
        Keeper::new(RollbackLink::new(rollback, relay, world), seat)
    };
    let mut friends: Vec<Keeper> = (0..3).map(start).collect();
    let mut late: Option<(DirectRelay<net::MemoryPackets>, Vec<Message>)> = None;
    let mut came = None;
    for tick in 0..END * 6 {
        if friends.len() == 4 && friends.iter().all(|friend| friend.link.rollback().settled() >= END) {
            break;
        }
        hub.tick();
        if tick == 280 {
            for friend in &friends {
                for seat in 0..3 {
                    let own = friend.link.settled_state().seat(seat).unwrap();
                    assert_eq!(own.chosen, at_their_home(seat as u32).look);
                    assert_eq!(own.learnt, 0b11 << (2 * seat));
                }
            }
        }
        if tick == 500 {
            late = Some((DirectRelay::new(SEATS as u32, 3, 7, hub.reopen(3)), Vec::new()));
        }
        for friend in &mut friends {
            if !friend.link.rollback().coming().is_empty() {
                friend.link.pause_for_coming();
            }
        }
        // The first gives the fourth the match as it stands, once all stand at one frame.
        let first = &mut friends[0].link;
        if first.rollback().coming() == [3] && first.rollback().still() {
            came = Some(first.frame());
            first.give_back(3, 0).unwrap();
        }
        for friend in &mut friends {
            // The second dresses with three in, the fourth with four.
            let dress = [END, 300, END, 1100][friend.seat as usize];
            friend.tick(END, dress);
        }
        if let Some((relay, held)) = &mut late {
            relay.poll(held);
            assert_eq!(relay.take_error(), None);
            if let Some(bytes) = relay.take_state() {
                let (relay, held) = late.take().unwrap();
                let link = RollbackLink::came_back(&bytes, 3, (World::ROLLBACK_DELAY, WINDOW), relay, held).unwrap();
                friends.push(Keeper::new(link, 3));
            }
        }
    }
    let came = came.expect("the fourth came in");
    assert!(came > 300, "came in at {came}");
    let settled: Vec<&World> = friends.iter().map(|friend| friend.link.settled_state()).collect();
    for (friend, world) in friends.iter().zip(&settled) {
        assert_eq!(friend.link.rollback().desync(), None);
        assert!(*world == settled[0], "player {} ended elsewhere", friend.seat + 1);
        world.check_invariants().unwrap();
    }
    for (friend, own) in friends.iter().zip(settled[0].seats.iter().flatten()) {
        let had = at_their_home(friend.seat);
        // All have what they learnt before, and no top of a friend's color on.
        assert_eq!(own.learnt, 0b11 << (2 * friend.seat));
        if friend.seat % 2 == 0 {
            // These changed nothing, so nothing is written.
            assert_eq!((own.chosen, friend.wrote.len()), (had.look, 0));
            continue;
        }
        // What these wrote is what they had with the one thing changed: their top's own color,
        // though a friend has it on, and never what a new player has.
        assert_eq!(friend.wrote, [Kept { look: own.chosen, ..had.clone() }]);
        let same = Look { hat: own.chosen.hat, hat_color: own.chosen.hat_color, ..had.look };
        assert!(own.chosen != had.look && own.chosen == same, "{:?} of {:?}", own.chosen, had.look);
        assert_ne!(own.look.top_color, own.chosen.top_color);
    }
}

#[test]
fn two_friends_who_guess_wrong_end_on_one_world() {
    played(2, 900);
}

#[test]
fn four_friends_who_guess_wrong_end_on_one_world() {
    played(4, 900);
}

#[test]
fn eight_friends_who_guess_wrong_end_on_one_world() {
    played(8, 700);
}

#[test]
fn eight_friends_slide_dive_and_tumble_on_one_world() {
    let mut all = Seen::default();
    for (k, start) in [Start::Park, Start::Site, Start::Harbor].into_iter().enumerate() {
        let mut world = World::new(1, Tuning { start, ..Tuning::default() });
        world.step_players(&[Input::NONE; SEATS], &mut Vec::new());
        for (index, seat) in world.seats.iter_mut().flatten().enumerate() {
            seat.runner.pos.z += [70.0, 95.0, 120.0, 160.0][(index + k) % 4];
            seat.heading += 0.8 * index as f32;
        }
        let holds: [Holds; 2] = [(tumbles, 52), (dives, 10)];
        for holds in holds {
            let (_, state, seen) = one_world(world.clone(), holds, 8, 400, 20);
            // What one who joins is sent.
            let sent = serde_json::to_string(&state).unwrap().len();
            assert!(sent < 24_000, "the state is {sent} bytes");
            all.falls += seen.falls;
            all.dives += seen.dives;
            all.slides += seen.slides;
        }
    }
    assert!(all.falls > 30 && all.dives > 20 && all.slides > 20, "{} falls, {} dives, {} slides", all.falls, all.dives, all.slides);
}

#[test]
fn four_friends_end_on_one_world_in_every_area() {
    for (_, start) in Start::ALL.into_iter().filter(|(_, start)| start.area().is_some()) {
        played_at(start, 4, 400);
    }
}

#[test]
fn one_who_joins_a_climb_that_is_on_steps_as_the_others_do() {
    // The newcomer has the state as JSON, sent as they come in.
    let inputs = |frame: u64, played: usize| -> Vec<Input> {
        (0..SEATS).map(|seat| if seat < played { held(seat as u32, frame) } else { Input::AWAY }).collect()
    };
    let mut host = World::new(1, Tuning { start: Start::Wall, ..Tuning::default() });
    for frame in 0..300 {
        host.step_players(&inputs(frame, 2), &mut Vec::new());
    }
    let sent = serde_json::to_string(&host).unwrap();
    assert!(sent.len() < 8000, "the state is {} bytes", sent.len());
    let mut guest: World = serde_json::from_str(&sent).unwrap();
    for frame in 300..700 {
        for world in [&mut host, &mut guest] {
            world.step_players(&inputs(frame, 3), &mut Vec::new());
        }
        assert!(guest == host, "they differ at frame {frame}");
    }
}

#[test]
#[ignore = "a measure, run in release: cargo test --release --test together -- --nocapture --ignored"]
fn what_a_match_costs() {
    for players in [2, 4, 8] {
        for friend in played(players, 1200) {
            let ms = |time: Duration| time.as_secs_f64() * 1000.0;
            let frames = friend.took.len() as f64;
            let mean = ms(friend.took.iter().sum()) / frames;
            let most = ms(friend.took.into_iter().max().unwrap_or_default());
            println!("{players} players: {:.1} steps again a frame, {mean:.3} ms a frame, {most:.2} at most", friend.again as f64 / frames);
        }
    }
}
