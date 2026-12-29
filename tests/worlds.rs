//! Shared worlds (the engine's A191 and A209): a few evenings of one world, with friends who are
//! not all in at once. What they plant, their times and their best runs are there the next time
//! for whoever comes, by who they are and not by the seat they sit in, and what each has on goes
//! with them and not with the world. And what becomes of a time once the island or the moves are
//! others, and that every world of an older game opens.
//!
//! `cargo test --test worlds -- --ignored keeps` keeps a world of the game as it is in
//! `tests/worlds/`, which is done once for each release: what is kept there has to open in every
//! later game.

use engine::prelude::*;
use net::{DirectRelay, PacketHub, Relay, Rollback, RollbackLink};
use parkour::hints::Practice;
use parkour::home::Used;
use parkour::look::{FIRST, Look};
use parkour::race::{Course, KEPT, KeptRaces, MOST, Race, Races, Rules, Run, trials};
use parkour::pose::Style;
use parkour::radio::KeptRadio;
use parkour::runner::Runner;
use parkour::town::town;
use parkour::{Event, FLAG, Kept, SEATS, SPRINT, Start, Tuning, USE, World, drill};

#[allow(dead_code)]
mod explore;

const WINDOW: u32 = 12;

fn acts(act: Act) -> Input {
    Input { actions: act.bit(), ..Input::NONE }
}

const UP: Input = Input { up: true, ..Input::NONE };

/// A friend of the world, by their number in it, and what they have on at home.
fn outfit(member: u8) -> Look {
    Look { shoes: member, hat: member % 5, top_color: member, ..FIRST[0] }
}

/// One who is in with no one else.
fn alone(input: Input) -> [Input; SEATS] {
    std::array::from_fn(|index| if index == 0 { input } else { Input::AWAY })
}

/// What a friend holds at a frame of an evening.
type Holds = fn(u64) -> Input;

/// Flags a hundred steps of running apart.
fn plants(frame: u64) -> Input {
    match frame {
        60..63 | 210..213 => acts(FLAG),
        70..210 => UP,
        _ => Input::NONE,
    }
}

/// On the mark, and as fast as one goes, twice.
fn races(frame: u64) -> Input {
    match frame % 330 {
        60..63 => acts(USE),
        90..260 => Input { actions: SPRINT.bit(), ..UP },
        _ => Input::NONE,
    }
}

fn looks_on(_: u64) -> Input {
    Input::NONE
}

/// One evening: the friends who are in, each in the seat of their place in the list, on links
/// that are late and lose packets, from the world as it was left, or a new one. All stand where
/// the first flag of the street is, a little apart. Gives the world as it is left.
fn evening(left: Option<&Save>, friends: &[(u8, Holds)], end: u64) -> (World, Vec<Event>) {
    let mut start = match left {
        Some(save) => World::load(1, Tuning::default(), save).unwrap(),
        None => World::new(1, Tuning::default()),
    };
    for (index, seat) in start.seats.iter_mut().enumerate() {
        let seat = seat.as_mut().unwrap();
        let (at, heading) = Start::Street.slot(index);
        (seat.runner, seat.heading) = (Runner::new(at, heading), heading);
    }
    let hub = PacketHub::new(SEATS as u32, 11, (2, 6), 100);
    let mut links: Vec<_> = (friends.iter().enumerate())
        .map(|(seat, (member, _))| {
            let relay = DirectRelay::new(SEATS as u32, seat as u32, 7, hub.packets(seat as u32));
            let mut rollback = Rollback::new(SEATS as u32, seat as u32, World::ROLLBACK_DELAY, WINDOW);
            (friends.len()..SEATS).for_each(|away| rollback.unseated(away as u32));
            friends.iter().enumerate().for_each(|(seat, (member, _))| rollback.member(seat as u32, *member));
            let mut link = RollbackLink::new(rollback, relay, start.clone());
            link.keep_saves();
            link.bring(&Save::of(&Kept { look: outfit(*member), learnt: drill::names(1 << member), radio: KeptRadio::default(), used: Used::default(), dressed: true, met: true, practice: Practice::default() }));
            (link, Vec::new())
        })
        .collect();
    for _ in 0..end * 4 {
        if links.iter().all(|(link, settled)| link.frame() >= end && settled.len() as u64 >= end) {
            break;
        }
        hub.tick();
        for ((link, settled), (_, holds)) in links.iter_mut().zip(friends) {
            link.poll(&mut Vec::new(), settled).unwrap();
            if link.frame() < end {
                link.step(holds(link.frame()), &mut Vec::new(), settled);
            }
        }
    }
    // A straight run of what all held is what each of them has.
    let (mut world, mut events) = (start, Vec::new());
    for inputs in &links[0].1 {
        assert!(inputs.iter().zip(friends).all(|(input, (member, _))| input.member == *member));
        let from = events.len();
        world.step_players(inputs, &mut events);
        world.check_invariants().unwrap();
        check_saves(&world, &events[from..]).unwrap();
    }
    for (link, settled) in &links {
        assert_eq!((settled.len() as u64, link.rollback().desync()), (end, None));
        assert!(*link.state() == world);
    }
    for (seat, (member, _)) in world.seats.iter().zip(friends) {
        assert_eq!(seat.as_ref().unwrap().chosen, outfit(*member), "each has on what is theirs");
    }
    (world, events)
}

/// Eight are in at once, of a world of ten. Two of them go, and the two who found it full come
/// in, one after the other, each to a seat another had, while the rest run on.
#[test]
fn eight_play_at_once_and_two_come_in_as_two_go() {
    const END: u64 = 1500;
    let runs = |member: u8, frame: u64| {
        let at = frame + u64::from(member) * 31;
        let input = Input { up: at % 200 < 150, a: at % 60 < 4, left: at % 170 > 130, ..Input::NONE };
        match at % 300 {
            20..23 | 160..163 => Input { actions: FLAG.bit(), ..input },
            _ if at % 110 < 60 => Input { actions: SPRINT.bit(), ..input },
            _ => input,
        }
    };
    let own = |member: u8| Save::of(&Kept { look: outfit(member), learnt: Vec::new(), radio: KeptRadio::default(), used: Used::default(), dressed: true, met: true, practice: Practice::default() });
    let hub = PacketHub::new(SEATS as u32, 5, (2, 6), 100);
    let start = World::new(1, Tuning { start: Start::Park, ..Tuning::default() });
    type Link = RollbackLink<World, DirectRelay<net::MemoryPackets>>;
    let mut links: Vec<Option<(u8, Link)>> = (0..SEATS as u32)
        .map(|seat| {
            let mut rollback = Rollback::new(SEATS as u32, seat, World::ROLLBACK_DELAY, WINDOW);
            (0..SEATS as u32).for_each(|seat| rollback.member(seat, seat as u8 + 1));
            let mut link = RollbackLink::new(rollback, DirectRelay::new(SEATS as u32, seat, 7, hub.packets(seat)), start.clone());
            link.keep_saves();
            link.bring(&own(seat as u8 + 1));
            Some((seat as u8 + 1, link))
        })
        .collect();
    let mut coming: Vec<(u32, u8, DirectRelay<net::MemoryPackets>, Vec<net::Message>)> = Vec::new();
    let mut came = Vec::new();
    for tick in 0..END * 6 {
        hub.tick();
        for (at, seat) in [(400, 3u32), (600, 6)] {
            if tick == at {
                hub.close_seat(seat);
                links[seat as usize] = None;
            }
        }
        for (at, seat, member) in [(800, 6u32, 9u8), (1100, 3, 10)] {
            if tick == at {
                let mut relay = DirectRelay::new(SEATS as u32, seat, 7, hub.reopen(seat));
                relay.comes_in();
                (0..SEATS as u32).filter(|other| *other != seat && links[*other as usize].is_none()).for_each(|other| relay.absent(other));
                coming.push((seat, member, relay, Vec::new()));
            }
        }
        for (_, link) in links.iter_mut().flatten() {
            if !link.rollback().coming().is_empty() {
                link.pause_for_coming();
            }
        }
        let first = &mut links[0].as_mut().unwrap().1;
        if let Some(&seat) = first.rollback().coming().first()
            && first.rollback().still()
            && let Some((_, member, ..)) = coming.iter().find(|(coming, ..)| *coming == seat)
        {
            came.push((seat, first.frame()));
            first.give_back(seat, *member).unwrap();
        }
        for (member, link) in links.iter_mut().flatten() {
            link.poll(&mut Vec::new(), &mut Vec::new()).unwrap();
            if link.frame() < END {
                link.step(runs(*member, link.frame()), &mut Vec::new(), &mut Vec::new());
            }
        }
        for at in (0..coming.len()).rev() {
            let (_, _, relay, held) = &mut coming[at];
            relay.poll(held);
            assert_eq!(relay.take_error(), None);
            if let Some(bytes) = relay.take_state() {
                let (seat, member, relay, held) = coming.remove(at);
                let mut link = RollbackLink::came_back(&bytes, seat, (World::ROLLBACK_DELAY, WINDOW), relay, held).unwrap();
                link.bring(&own(member));
                links[seat as usize] = Some((member, link));
            }
        }
        if links.iter().all(|link| link.as_ref().is_some_and(|(_, link)| link.rollback().settled() >= END)) {
            break;
        }
    }
    assert_eq!(came.len(), 2, "{came:?}");
    let links: Vec<_> = links.into_iter().flatten().collect();
    assert_eq!(links.len(), SEATS);
    let world = links[0].1.settled_state();
    world.check_invariants().unwrap();
    for (member, link) in &links {
        assert_eq!((link.rollback().settled(), link.rollback().desync()), (END, None));
        assert!(link.settled_state() == world, "member {member} ended elsewhere");
    }
    let who: Vec<u32> = world.seats.iter().flatten().map(|seat| seat.who).collect();
    assert_eq!(who, [1, 2, 3, 10, 5, 6, 9, 8]);
    for seat in world.seats.iter().flatten() {
        assert_eq!(seat.chosen, outfit(seat.who as u8));
    }
    // What the two planted who went is still theirs.
    let planted: Vec<u32> = world.races.planted.iter().map(|race| race.who).collect();
    println!("{}, planted by {planted:?}", world.races.summary());
    assert!(planted.len() > 8 && planted.contains(&4) && planted.contains(&7), "{planted:?}");
}

fn who_and_steps(runs: &[Run]) -> Vec<(u32, u32)> {
    runs.iter().map(|run| (run.who, run.steps)).collect()
}

#[test]
fn a_time_is_there_to_beat_when_its_player_is_not() {
    // Ann plants a race while Bob looks on.
    let (world, events) = evening(None, &[(1, plants), (2, looks_on)], 330);
    assert!(events.contains(&Event::RacePlanted { seat: 0 }), "{events:?}");
    let anns = world.races.planted[0].runs[0].clone();
    assert_eq!((anns.who, world.races.summary().as_str()), (1, "1 race, 1 time"));
    let first = world.world_save().unwrap();

    // The next day Cat is in alone, in the seat that was Ann's: Ann's run goes along with her.
    let mut half = World::load(1, Tuning::default(), &first).unwrap();
    assert_eq!(half.races.planted, world.races.planted);
    let (at, heading) = Start::Street.slot(0);
    half.seats[0].as_mut().unwrap().put(at, heading);
    for frame in 0..130 {
        let input = Input { member: 5, ..races(frame) };
        half.step_players(&alone(input), &mut Vec::new());
    }
    let racing = half.seat(0).unwrap().racing.as_ref().unwrap();
    assert_eq!(racing.pales.iter().map(|pale| pale.who).collect::<Vec<_>>(), [1]);
    assert!(half.seat(0).unwrap().own_here(&half.races).is_none());

    let (world, events) = evening(Some(&first), &[(5, races)], 330);
    let [Event::Raced { steps, best: true, .. }] = events.iter().filter(|event| matches!(event, Event::Raced { .. })).collect::<Vec<_>>()[..] else {
        panic!("{events:?}");
    };
    assert_eq!(who_and_steps(&world.races.planted[0].runs), [(5, *steps), (1, anns.steps)]);
    let second = world.world_save().unwrap();

    // Later Bob, Cat and Ann are in, none in the seat they had. Ann tries, with Cat's run
    // before her, and Bob has a time at last.
    let (world, _) = evening(Some(&second), &[(2, races), (5, looks_on), (1, races)], 660);
    let runs = &world.races.planted[0].runs;
    assert_eq!(runs.len(), 3);
    assert!(runs.iter().all(|run| [1, 2, 5].contains(&run.who) && !run.old && !run.track.is_empty()), "{:?}", who_and_steps(runs));
    let race = &world.races.planted[0];
    assert_eq!((race.who, race.top), (1, outfit(1).top_color));
    // Only Ann may take her flags up.
    let (at, heading) = (race.start.at, race.start.heading);
    let mut world = world;
    let mut presses = |seat: usize| {
        let member = [2, 5, 1][seat];
        let own = world.seats[seat].as_mut().unwrap();
        own.racing = None;
        own.put(at, heading);
        for frame in 0..20 {
            let mut inputs = [Input::AWAY; SEATS];
            for (seat, member) in [2, 5, 1].into_iter().enumerate() {
                inputs[seat] = Input { member, ..Input::NONE };
            }
            if frame % 8 < 2 && frame < 16 {
                inputs[seat] = Input { member, ..acts(FLAG) };
            }
            world.step_players(&inputs, &mut Vec::new());
        }
        world.races.planted.len()
    };
    assert_eq!((presses(1), presses(2)), (1, 0));
}

/// A race over the flats with a flag in the middle, and a touch of the ground forbidden.
fn asks_more() -> Race {
    let trial = trials().iter().find(|trial| trial.title == "Flats to the sea").unwrap();
    let rules = trial.rules.clone();
    assert!(!rules.by.is_empty() && rules.no_ground);
    let k = trials().iter().position(|other| other == trial).unwrap();
    Race { id: 40, who: 2, top: 2, start: trial.start, finish: trial.finish, runs: vec![made_up(1, k, 900)], rules }
}

#[test]
fn what_a_race_asks_is_kept_and_a_time_by_other_rules_is_old() {
    let mut races = Races { next: 41, ..Races::default() };
    races.planted.push(asks_more());
    let kept = races.kept();
    let opened = World::load(1, Tuning::default(), &Save::of(&kept)).unwrap().races;
    assert_eq!(opened.planted, races.planted);
    // A run of a line from before it had flags is behind every new one, and there to be seen.
    for (rules, old) in [(trials()[0].rules.number(), false), (0, true)] {
        let mut races = Races::default();
        races.take(Course::Trial(0), Run { rules, ..made_up(1, 0, 300) });
        races.take(Course::Trial(0), made_up(2, 0, 400));
        let opened = World::load(1, Tuning::default(), &Save::of(&races.kept())).unwrap().races;
        let runs = opened.runs(Course::Trial(0));
        assert_eq!(runs.iter().find(|run| run.who == 1).unwrap().old, old);
        assert_eq!(runs[0].who, if old { 2 } else { 1 });
        assert!(runs.iter().all(|run| !run.track.is_empty()));
    }
    // Two flags and nothing more are what they were before a race could ask for more.
    assert_eq!(Rules::default().number(), 0);
}

/// One of the island's own races, run by `who` as its line goes, straight from flag to flag.
fn made_up(who: u32, trial: usize, steps: u32) -> Run {
    let trial = &trials()[trial];
    let mut track = parkour::track::Track::default();
    for step in 0..=steps {
        let at = trial.start.at + (trial.finish - trial.start.at) * (step as f32 / steps as f32);
        track.add(step, &Runner::new(at, 0.0), step == steps);
    }
    let ground = parkour::older::Ground::of(&track, &town().solids, &Tuning::default().moves);
    Run { who, top: who as u8, steps, track, ground, old: false, rules: trial.rules.number(), style: Style::Athletic }
}

#[test]
fn a_time_of_an_older_game_is_marked_and_a_new_one_goes_before_it() {
    let (world, _) = evening(None, &[(1, plants), (2, looks_on)], 330);
    let moves = Tuning::default().moves;
    let kept = world.races.kept();
    // As it was, nothing is old. With a sprint made faster all is.
    assert!(!Races::from_kept(kept.clone(), &moves).planted[0].runs[0].old);
    let faster = parkour::runner::Moves { sprint_speed: moves.sprint_speed * 1.01, ..moves.clone() };
    let old = Races::from_kept(kept.clone(), &faster);
    assert!(old.planted[0].runs[0].old);
    // With the first game back it is of it again.
    assert!(!Races::from_kept(old.kept(), &moves).planted[0].runs[0].old);

    // In a world whose moves were others all runs are old: a slower one is the best.
    let text = Save::of(&kept).json().to_string();
    let number = text.split("\"is\":").nth(1).unwrap().split('}').next().unwrap().to_string();
    let other = text.replace(&format!("\"is\":{number}"), "\"is\":1");
    let save = Save::of(&serde_json::from_str::<KeptRaces>(&other).unwrap());
    let opened = World::load(1, Tuning::default(), &save).unwrap();
    assert!(opened.races.planted[0].runs[0].old);
    let (world, events) = evening(Some(&save), &[(2, races)], 330);
    assert!(events.iter().any(|event| matches!(event, Event::Raced { best: true, .. })), "{events:?}");
    let runs = &world.races.planted[0].runs;
    assert_eq!(runs.iter().map(|run| (run.who, run.old)).collect::<Vec<_>>(), [(2, false), (1, true)]);
    // And Ann's own new time is in place of her old one, though it is slower.
    let (world, _) = evening(Some(&save), &[(1, |frame| match frame { 60..63 => acts(USE), 200..400 => UP, _ => Input::NONE })], 500);
    let runs = &world.races.planted[0].runs;
    assert_eq!(runs.iter().map(|run| (run.who, run.old)).collect::<Vec<_>>(), [(1, false)]);
}

#[test]
fn a_best_that_is_old_goes_behind_those_that_were_too_slow_to_be_kept_whole() {
    let faster = parkour::runner::Moves { sprint_speed: 90.0, ..Tuning::default().moves };
    let mut races = Races::default();
    for who in 1..=5 {
        let mut run = made_up(who, 0, 300 + 10 * who);
        if who == 1 {
            run.ground = parkour::older::Ground::of(&run.track, &town().solids, &faster);
        }
        races.take(Course::Trial(0), run);
    }
    let world = World::load(1, Tuning::default(), &Save::of(&races.kept())).unwrap();
    let runs = &world.races.boards[0].runs;
    assert_eq!(runs.iter().map(|run| (run.who, run.old)).collect::<Vec<_>>(), [(2, false), (3, false), (4, false), (5, false), (1, true)]);
    assert!(runs[4].track.is_empty() && !runs[0].track.is_empty());
}

#[test]
fn flags_whose_ground_is_gone_stay_and_cannot_be_run() {
    let (world, _) = evening(None, &[(1, plants)], 330);
    let mut races = world.races.kept();
    let course = Course::Planted(races.flags[0].id);
    // As if a house had been put where the second flag is, and the ground taken from another.
    let inside = town().buildings[0].front(0.0, -20.0).at_height(6.0);
    let mut air = races.flags[0].clone();
    (air.id, air.finish.z) = (races.flags[0].id + 1, 300.0);
    races.flags[0].finish = inside;
    races.flags.push(air);
    let mut world = World::load(1, Tuning::default(), &Save::of(&races)).unwrap();
    assert!(world.races.is_lost(course) && world.races.is_lost(Course::Planted(races.flags[1].id)));
    let start = races.flags[0].start;
    world.seats[0].as_mut().unwrap().put(start.at, start.heading);
    let mut events = Vec::new();
    for frame in 0..10 {
        let input = Input { member: 1, ..if frame == 4 { acts(USE) } else { Input::NONE } };
        world.step_players(&alone(input), &mut events);
    }
    assert!(!events.iter().any(|event| matches!(event, Event::OnTheMark { .. })));
    let mut d = DrawList::new();
    world.draw(&mut d);
    let said = serde_json::to_string(&d).unwrap();
    assert!(said.contains("The ground here has changed."));
    assert!(world.seat(0).unwrap().own_here(&world.races).is_some(), "and may be taken up");
}

/// Whoever stands somewhere may plant the second flag there, and it is not lost for being on an
/// edge or a slope.
#[test]
fn no_place_one_gets_to_is_taken_for_ground_that_is_gone() {
    let mut world = World::new(3, Tuning { start: Start::Hill, ..Tuning::default() });
    let mut rng = Rng::new(3);
    let (from, mut asked) = (trials()[0].start, 0);
    for (_, start) in Start::ALL {
        let (at, heading) = start.slot(0);
        world.seats[0].as_mut().unwrap().put(at, heading);
        for _ in 0..40 {
            let input = Input { a: rng.chance(0.3), look: (rng.range_i32(-600, 600) as i16, 0), ..UP };
            for step in 0..45 {
                world.step(&if step == 0 { input } else { Input { look: (0, 0), ..input } }, &mut Vec::new());
                let runner = &world.seat(0).unwrap().runner;
                if step % 5 == 0 && runner.mode == parkour::runner::Mode::Ground {
                    let mut races = Races::default();
                    races.planted.push(Race { id: 0, who: 1, top: 0, start: from, finish: runner.pos, rules: Rules::default(), runs: Vec::new() });
                    assert!(!races.is_lost(Course::Planted(0)), "at {:?}", runner.pos);
                    asked += 1;
                }
            }
        }
    }
    assert!(asked > 2000, "{asked}");
}

#[test]
fn a_world_as_full_as_can_be_is_small_enough() {
    let mut races = Races::default();
    // All sixteen have the longest times there can be in each of the island's own, and each has
    // four flags out that all have run.
    let members = 2 * SEATS as u32;
    for id in 0..MOST as u32 {
        let trial = &trials()[id as usize % trials().len()];
        races.planted.push(Race { id, who: 1 + id % members, top: 0, start: trial.start, finish: trial.finish, rules: trial.rules.clone(), runs: Vec::new() });
    }
    for who in 1..=members {
        for k in 0..trials().len() {
            races.take(Course::Trial(k as u8), made_up(who, k, 10_000 + who * 40));
        }
        for id in 0..MOST {
            races.take(Course::Planted(id as u32), made_up(who, id % trials().len(), 400 + who));
        }
    }
    assert_eq!(races.summary(), "64 races, 1376 times");
    let size: usize = races.boards.iter().flat_map(|board| &board.runs).map(|run| run.track.size()).sum();
    assert!(size <= KEPT, "{size}");
    // The best is kept whole of every one.
    assert!(races.boards.iter().filter(|board| !board.runs[0].track.is_empty()).count() >= 6);
    assert!(races.planted.iter().all(|race| !race.runs[0].track.is_empty()));
    let save = Save::of(&races.kept());
    println!("{} bytes", save.json().len());
    assert!(save.json().len() < 500_000);
    let world = World::load(1, Tuning::default(), &save).unwrap();
    assert_eq!(world.races.boards, races.boards);
}

#[test]
fn every_world_of_an_older_game_opens() {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/worlds");
    let mut names: Vec<_> = std::fs::read_dir(folder).unwrap().map(|entry| entry.unwrap().path()).collect();
    names.sort();
    assert!(names.len() >= 2);
    for path in names {
        let text = std::fs::read_to_string(&path).unwrap();
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        if name.starts_with("tuning") {
            // A world is opened with the tuning it was made with, and one that does not read
            // shuts it for good: give a number added later `#[serde(default = "...")]`, and
            // take none out.
            serde_json::from_str::<Tuning>(&text).unwrap_or_else(|error| panic!("{name}: {error}"));
            continue;
        }
        let kept: KeptRaces = serde_json::from_str(&text).unwrap_or_else(|error| panic!("{name}: {error}"));
        let world = World::load(1, Tuning::default(), &Save::of(&kept)).unwrap_or_else(|error| panic!("{name}: {error}"));
        assert_eq!(world.races.planted.len(), kept.flags.len(), "{name}");
        // Until version 0.5 a race was two flags, and nothing has come to be asked of one since.
        // The island's own have got flags in the middle, so all times of them are old.
        if ["world-1.json", "world-2.json"].contains(&name.as_str()) {
            assert!(world.races.planted.iter().all(|race| race.rules.is_plain() && !race.runs.is_empty()), "{name}");
            assert!(!world.races.boards.is_empty() && world.races.boards.iter().flat_map(|board| &board.runs).all(|run| run.old), "{name}");
        }
        let marked: Vec<bool> = world.races.planted.iter().flat_map(|race| &race.runs).map(|run| run.old).collect();
        println!("{name}: {}, old {marked:?}", world.races.summary());
    }
}

#[test]
#[ignore = "keeps a world of the game as it is, for later games to open"]
fn keeps_a_world_of_this_game() {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/worlds");
    std::fs::create_dir_all(folder).unwrap();
    let count = std::fs::read_dir(folder).unwrap().count() / 2 + 1;
    let (mut world, _) = evening(None, &[(1, plants), (2, looks_on)], 330);
    world.races.take(Course::Trial(0), made_up(2, 0, 700));
    world.races.planted.push(asks_more());
    world.races.next = 41;
    std::fs::write(format!("{folder}/world-{count}.json"), Save::of(&world.races.kept()).json()).unwrap();
    std::fs::write(format!("{folder}/tuning-{count}.json"), serde_json::to_string_pretty(&Tuning::default()).unwrap()).unwrap();
}
