//! The game under rollback (the engine's A128), with no window and no network:
//! friends over the engine's packet link in memory, which is late and loses
//! packets by a seed. Each changes what they hold often, so guesses of the others
//! are wrong and frames are stepped again. All must settle on the world a
//! straight run of the settled inputs gives.
//!
//! `cargo test --release --test together -- --nocapture --ignored` prints what a
//! match costs.

// The one place a clock is read: what the steps cost is the question here.
#![allow(clippy::disallowed_types)]

use std::time::{Duration, Instant};

use engine::prelude::*;
use net::{DirectRelay, PacketHub, Rollback, RollbackLink};
use parkour::runner::Mode;
use parkour::{DROP, SEATS, Start, Tuning, World};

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
    if (330..334).contains(&phase) { with_drop(input) } else { input }
}

fn with_drop(mut input: Input) -> Input {
    input.actions |= DROP.bit();
    input
}

struct Friend {
    link: RollbackLink<World, DirectRelay<net::MemoryPackets>>,
    settled: Vec<Vec<Input>>,
    seat: u32,
    again: u64,
    took: Vec<Duration>,
}

impl Friend {
    fn new(hub: &PacketHub, players: u32, seat: u32, start: &World) -> Friend {
        let relay = DirectRelay::new(SEATS as u32, seat, 7, hub.packets(seat));
        let mut rollback = Rollback::new(SEATS as u32, seat, World::ROLLBACK_DELAY, WINDOW);
        for away in players..SEATS as u32 {
            rollback.unseated(away);
        }
        let link = RollbackLink::new(rollback, relay, start.clone());
        Friend { link, settled: Vec::new(), seat, again: 0, took: Vec::new() }
    }

    fn done(&self, end: u64) -> bool {
        self.link.frame() >= end && self.settled.len() as u64 >= end
    }

    fn tick(&mut self, end: u64) {
        let began = Instant::now();
        let mut events = Vec::new();
        self.again += self.link.poll(&mut events, &mut self.settled).unwrap();
        if self.link.frame() < end {
            let local = held(self.seat, self.link.frame());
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
    let hub = PacketHub::new(SEATS as u32, 11, (2, 6), 100);
    let mut friends: Vec<Friend> = (0..players).map(|seat| Friend::new(&hub, players, seat, &world)).collect();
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
    // How many steps two or more hung from one ledge.
    let (mut shared, mut hung) = (0, 0);
    for inputs in &first {
        state.step_players(inputs, &mut Vec::new());
        state.check_invariants().unwrap();
        let held: Vec<u32> = (state.seats.iter().flatten())
            .filter_map(|seat| match seat.runner.mode {
                Mode::Hang { ledge, .. } => Some(ledge),
                _ => None,
            })
            .collect();
        hung += held.len();
        shared += usize::from((0..held.len()).any(|k| held[..k].contains(&held[k])));
    }
    for friend in &friends {
        assert_eq!(friend.link.rollback().desync(), None);
        assert!(friend.again > 100, "only {} stepped again", friend.again);
        assert!(*friend.link.state() == state, "player {} ended elsewhere", friend.seat + 1);
    }
    (friends, hung, shared)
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
    for players in [2, 4] {
        for friend in played(players, 1200) {
            let ms = |time: Duration| time.as_secs_f64() * 1000.0;
            let frames = friend.took.len() as f64;
            let mean = ms(friend.took.iter().sum()) / frames;
            let most = ms(friend.took.into_iter().max().unwrap_or_default());
            println!("{players} players: {:.1} steps again a frame, {mean:.3} ms a frame, {most:.2} at most", friend.again as f64 / frames);
        }
    }
}
