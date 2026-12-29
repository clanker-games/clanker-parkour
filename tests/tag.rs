//! Tag: who is picked up and where they are put, the head start, a touch and what is none, who
//! is faster, every way out of a round and into one that is on, the time and the table, what is
//! heard of it and by whom, and that all of it fits on the phone.

use engine::parts::check_gpu;
use engine::prelude::*;
use parkour::hints::Practice;
use parkour::home;
use parkour::phone::Page;
use parkour::race::Course;
use parkour::runner::{Mode, Moves, RUNNER, Runner, Want};
use parkour::tag::{Ask, EVERY, FASTER, FASTEST, FREE, GROWS, HELD, MINUTES, REACH, Round, SAFE, SETTLES, SHOWN, SPREAD, WAITS, What, asks, places, reach, touches};
use parkour::town::town;
use parkour::{DROP, Event, FLAG, HOME, LEDGES, PHONE, SEATS, SPRINT, Seat, Start, Tuning, USE, VIEW, View, Welcome, World, drill};

const NONE: Input = Input::NONE;
const UP: Input = Input { up: true, ..NONE };
const DOWN: Input = Input { down: true, ..NONE };
const RIGHT: Input = Input { right: true, ..NONE };
const LEFT: Input = Input { left: true, ..NONE };
const A: Input = Input { a: true, ..NONE };

fn acts(act: Act) -> Input {
    NONE.holding(act)
}

/// A step in which each seat that is in holds what `held` has for it, and nothing else.
fn step(world: &mut World, held: &[(usize, Input)]) -> Vec<Event> {
    let mut inputs: [Input; SEATS] = std::array::from_fn(|seat| if world.seat(seat).is_some() { NONE } else { Input::AWAY });
    for (seat, input) in held {
        inputs[*seat] = *input;
    }
    let mut events = Vec::new();
    world.step_players(&inputs, &mut events);
    world.check_invariants().unwrap();
    // Feet are left out, and what hints count.
    events.retain(|event| !matches!(event, Event::Stepped { .. } | Event::Landed { .. } | Event::Practised { .. }));
    events
}

fn holds(world: &mut World, held: &[(usize, Input)], steps: u32) -> Vec<Event> {
    (0..steps).flat_map(|_| step(world, held)).collect()
}

fn press(world: &mut World, seat: usize, input: Input) -> Vec<Event> {
    [step(world, &[(seat, input)]), step(world, &[])].concat()
}

/// The first `players` seats in, whom all see, at a start.
fn is_in(start: Start, players: usize) -> World {
    let mut world = World::new(1, Tuning { start, welcome: Welcome::Never, ..Tuning::default() });
    let inputs: Vec<Input> = (0..SEATS).map(|seat| if seat < players { UP } else { Input::AWAY }).collect();
    world.step_players(&inputs, &mut Vec::new());
    holds(&mut world, &[], 10);
    world
}

fn seat(world: &World, seat: usize) -> &Seat {
    world.seat(seat).unwrap()
}

fn round(world: &World) -> &Round {
    world.tag.as_ref().expect("a round of tag")
}

/// Who is in it, by their seats.
fn playing(world: &World) -> Vec<usize> {
    round(world).playing().map(|player| usize::from(player.seat)).collect()
}

/// The page of tag, on the phone of a seat.
fn page(world: &mut World, index: usize) {
    press(world, index, acts(PHONE));
    while seat(world, index).phone.as_ref().expect("a phone").page != Page::Tag {
        press(world, index, acts(LEDGES));
    }
}

fn starts(world: &mut World, index: usize) -> Vec<Event> {
    page(world, index);
    press(world, index, A)
}

/// Out of the round by the phone, which asks for it twice.
fn leaves(world: &mut World, index: usize) -> Vec<Event> {
    page(world, index);
    let events = press(world, index, A);
    assert!(events.is_empty() && playing(world).contains(&index), "one press only asks: {events:?}");
    press(world, index, A)
}

/// A round of `players` in the street with seat `it` it, all of them far from one another
/// along it, and a touch counts.
fn on(players: usize, it: usize) -> World {
    let mut world = is_in(Start::Street, players);
    starts(&mut world, 0);
    world.tag.as_mut().expect("a round").it = it as u8;
    for index in 0..players {
        put(&mut world, index, street(60.0 * index as f32));
    }
    let since = round_since(&world);
    holds(&mut world, &[], FREE + 1 - since);
    assert!(round(&world).counts() && round(&world).it == it as u8);
    world
}

fn round_since(world: &World) -> u32 {
    round(world).since
}

/// The floor of the street, so far along it.
fn street(x: f32) -> Vec3 {
    let at = vec3(x - 290.0, 0.0, 3.0);
    town().solids.floor(at, 10.0).unwrap_or_else(|| panic!("no street at {at:?}")).at
}

/// Puts a seat where another is, so far along the street from it.
fn beside(world: &mut World, index: usize, other: usize, x: f32) {
    let at = seat(world, other).runner.pos + vec3(x, 0.0, 0.0);
    put(world, index, at);
}

fn put(world: &mut World, index: usize, at: Vec3) {
    world.seats[index].as_mut().unwrap().runner = Runner::new(at, 0.0);
}

fn tagged(events: &[Event]) -> Vec<(u32, Option<u32>)> {
    let of = |event: &Event| if let Event::Tagged { seat, by, .. } = event { Some((*seat, *by)) } else { None };
    events.iter().filter_map(of).collect()
}

#[test]
fn it_begins_on_the_phone_with_every_friend_who_is_free() {
    let mut world = is_in(Start::Park, 7);
    // One trains, one is in a menu, one is in a race, one marks out a way for one.
    world.seats[1].as_mut().unwrap().run = Some(drill::Run { drill: 0, ..Default::default() });
    world.seats[2].as_mut().unwrap().runner = Runner::new(home::Thing::Mirror.stand().0, 0.0);
    press(&mut world, 2, acts(USE));
    let (mark, _) = world.races.ends(Course::Trial(0)).unwrap();
    put(&mut world, 3, mark.at);
    press(&mut world, 3, acts(USE));
    press(&mut world, 4, acts(FLAG));
    assert!(seat(&world, 2).menu.is_some() && seat(&world, 3).racing.is_some() && seat(&world, 4).racing.is_some());
    // A friend with the phone out, and another station on it.
    press(&mut world, 5, acts(PHONE));
    press(&mut world, 5, DOWN);
    let was: Vec<Vec3> = (0..7).map(|k| seat(&world, k).runner.pos).collect();

    let events = starts(&mut world, 0);
    assert_eq!(playing(&world), [0, 5, 6]);
    assert!(events.iter().any(|event| matches!(event, Event::TagBegan { seat: 0, players: 0b110_0001, .. })), "{events:?}");
    // Their phones are away, what was on is kept, and nothing of theirs waits for a press.
    assert!(events.contains(&Event::PhoneAway { seat: 5 }) && events.contains(&Event::Tuned { seat: 5, station: 2 }), "{events:?}");
    for index in [0, 5, 6] {
        let own = seat(&world, index);
        assert!(own.phone.is_none() && own.racing.is_none() && own.hand == Default::default() && own.flash > 0 && own.runner.mode == Mode::Ground);
        assert!((own.runner.pos - was[0]).length() < 60.0);
    }
    // And the rest are where they were, but for the one who trains, who is on no pad.
    for (index, was) in was.iter().enumerate().take(5).skip(2) {
        assert!((seat(&world, index).runner.pos - *was).length() < 1.0);
    }
    assert!(playing(&world).contains(&usize::from(round(&world).it)));
    assert_eq!(round(&world).minutes, 3);
}

#[test]
fn who_is_it_first_goes_by_the_seed_and_a_match_is_the_same_twice() {
    let first = |seed: u64| {
        let mut world = is_in(Start::Street, 5);
        world.rng = Rng::new(seed);
        starts(&mut world, 2);
        round(&world).it
    };
    let all: std::collections::BTreeSet<u8> = (0..40).map(first).collect();
    assert_eq!(all.len(), 5);
    assert!((0..5).all(|seed| first(seed) == first(seed)));
}

#[test]
fn one_who_is_alone_cannot_start_and_the_page_says_why() {
    let mut world = is_in(Start::Home, 1);
    page(&mut world, 0);
    assert_eq!(press(&mut world, 0, A), []);
    // It stays out, as nothing was done, and any other button puts it away.
    assert!(world.tag.is_none() && seat(&world, 0).phone.is_some());
    assert!(says(&world, 0).iter().any(|text| text == "It takes two"));
    press(&mut world, 0, acts(PHONE));
    assert!(seat(&world, 0).phone.is_none());
    // Seats no one has touched a button of are no friends.
    let mut world = World::new(1, Tuning::default());
    step(&mut world, &[(0, UP)]);
    page(&mut world, 0);
    press(&mut world, 0, A);
    assert!(world.tag.is_none());
    // Nor does one who trains start one, or join one.
    let mut world = is_in(Start::Street, 3);
    world.seats[0].as_mut().unwrap().run = Some(drill::Run { drill: 0, ..Default::default() });
    page(&mut world, 0);
    press(&mut world, 0, A);
    assert!(world.tag.is_none() && says(&world, 0).iter().any(|text| text == "Go home first"));
    press(&mut world, 0, acts(PHONE));
    starts(&mut world, 1);
    page(&mut world, 0);
    press(&mut world, 0, A);
    assert_eq!(playing(&world), [1, 2]);
}

#[test]
fn a_round_is_two_three_or_five_minutes_by_keys_and_by_the_mouse() {
    let mut world = is_in(Start::Street, 2);
    page(&mut world, 0);
    press(&mut world, 0, LEFT);
    press(&mut world, 0, LEFT);
    assert_eq!(seat(&world, 0).phone.as_ref().unwrap().long, 0);
    for _ in 0..3 {
        press(&mut world, 0, RIGHT);
    }
    press(&mut world, 0, A);
    assert_eq!((round(&world).minutes, round(&world).left()), (5, 5 * 3600));
    // The phone comes out with its page then, and one goes out of it with a press.
    press(&mut world, 1, acts(PHONE));
    assert_eq!(seat(&world, 1).phone.as_ref().unwrap().page, Page::Tag);

    let mut world = is_in(Start::Street, 2);
    press(&mut world, 0, acts(PHONE));
    holds(&mut world, &[], 15);
    let click = Input { mouse_left: true, ..NONE };
    for word in ["TAG", "2", "START"] {
        let at = place_of(&world, 0, word);
        points(&mut world, 0, at);
        press(&mut world, 0, click);
    }
    assert_eq!((round(&world).minutes, seat(&world, 0).phone.is_none()), (2, true));
}

/// Every text of a frame of a seat's, with its place.
fn texts(world: &World, index: usize) -> Vec<(Vec2, String, f32, &'static str)> {
    let mut d = DrawList::new();
    world.draw_seat(index as u32, &mut d);
    check_gpu::<World>(&d).unwrap();
    let names = drill::buttons_named();
    let text = |command: &Command| match &command.op {
        Op::Text { pos, text, scale, .. } => Some((*pos, text.clone(), names.shown_len(text) as f32 * 8.0 * *scale as f32, command.tag.map_or("", |tag| tag.kind))),
        _ => None,
    };
    d.commands().iter().filter_map(text).collect()
}

fn says(world: &World, index: usize) -> Vec<String> {
    texts(world, index).into_iter().map(|(_, text, ..)| text).collect()
}

/// The middle of a word that is drawn.
fn place_of(world: &World, index: usize, word: &str) -> Vec2 {
    let (at, _, wide, _) = texts(world, index).into_iter().find(|(_, text, ..)| text == word).unwrap_or_else(|| panic!("no {word}"));
    at + vec2(wide / 2.0, 4.0)
}

/// Moves the mouse until the pointer of a seat's phone is at a place of the canvas.
fn points(world: &mut World, index: usize, to: Vec2) {
    for _ in 0..400 {
        let off = to - seat(world, index).phone.as_ref().unwrap().pointer.unwrap_or(vec2(320.0, 180.0));
        if off.length() < 1.0 {
            return;
        }
        let count = |by: f32| if by.abs() < 0.5 { 0 } else { (by * 2.0).clamp(-90.0, 90.0) as i16 };
        step(world, &[(index, Input { look: (count(off.x), count(off.y)), ..NONE })]);
    }
    panic!("the pointer does not get to {to:?}");
}

/// Eight places for one who starts from a runner: each has room, stays where it is and is clear
/// of the rest, and one gets away from each to somewhere.
fn all_stand(from: &Runner, what: &str) {
    let moves = Tuning::default().moves;
    let places = places(from, from.heading, SEATS - 1);
    assert_eq!(places.len(), SEATS);
    for (k, (at, heading)) in places.iter().enumerate() {
        assert!(town().solids.fits(&RUNNER.body, *at), "{what}: no room at {at:?}");
        assert!(places[..k].iter().all(|(other, _)| (*other - *at).length() >= SPREAD.min(8.9)), "{what}: two at {at:?}");
        let mut runner = Runner::new(*at, *heading);
        for _ in 0..20 {
            runner.step(town().place(), &moves, Want::default(), &mut Vec::new());
        }
        // On stairs a body may come to stand on the next step, which is 2.6 up.
        assert!(runner.mode == Mode::Ground && (runner.pos - *at).length() < 2.7, "{what}: {at:?} to {:?}, {:?}", runner.pos, runner.mode);
        let gets = (0..8).map(|k| {
            let mut runner = runner.clone();
            let go = Vec2::from_angle(k as f32 * std::f32::consts::FRAC_PI_4);
            for _ in 0..90 {
                runner.step(town().place(), &moves, Want { go, ..Want::default() }, &mut Vec::new());
            }
            (runner.pos - *at).ground().length()
        });
        assert!(gets.fold(0.0, f32::max) > 15.0, "{what}: no way from {at:?}");
    }
}

#[test]
fn all_are_put_on_ground_with_room_wherever_the_starter_is() {
    for (name, start) in Start::ALL {
        let (at, heading) = start.slot(0);
        all_stand(&Runner::new(at, heading), name);
        // In the middle of a jump there, and a fall.
        for up in [8.0, 90.0] {
            let runner = Runner { mode: Mode::Air, ..Runner::new(at + vec3(0.0, 0.0, up), heading) };
            if town().solids.fits(&RUNNER.body, runner.pos) {
                all_stand(&runner, &format!("{name}, {up} up"));
            }
        }
    }
    // Out at sea, and far down under it.
    for at in [vec3(-1100.0, 0.0, -9.0), vec3(0.0, 900.0, -100.0)] {
        all_stand(&Runner { mode: Mode::Air, ..Runner::new(at, 0.0) }, "at sea");
    }
}

#[test]
fn all_are_put_on_ground_with_room_by_one_who_hangs_or_is_on_a_small_roof() {
    let ledges = &town().ledges;
    let (mut hung, mut stood) = (0, 0);
    for id in (0..ledges.len() as u32).step_by(97) {
        let ledge = ledges.get(id).unwrap();
        let along = ledge.length / 2.0;
        if ledge.hang {
            let (hands, out) = parkour::runner::hold(ledges, id, along, 0.0).unwrap();
            let runner = Runner { mode: Mode::Hang { ledge: id, along, round: 0.0 }, ..Runner::new(RUNNER.feet(hands, out), 0.0) };
            all_stand(&runner, &format!("hanging from {id}"));
            hung += 1;
        }
        // On top of it, a little in.
        let on = ledge.at(along) + (ledge.out * -2.6).at_height(0.05);
        if ledge.stand && town().solids.fits(&RUNNER.body, on) {
            all_stand(&Runner::new(on, 0.0), &format!("on top of {id}"));
            stood += 1;
        }
    }
    println!("{hung} hung, {stood} stood");
    assert!(hung > 30 && stood > 30);
}

#[test]
fn the_one_who_is_it_stands_for_three_seconds_and_touches_no_one_for_five() {
    let mut world = is_in(Start::Street, 3);
    starts(&mut world, 0);
    world.tag.as_mut().unwrap().it = 1;
    let all: Vec<(usize, Input)> = (0..3).map(|k| (k, UP)).collect();
    let from: Vec<Vec3> = (0..3).map(|k| seat(&world, k).runner.pos).collect();
    let went = |world: &World, k: usize| (seat(world, k).runner.pos - from[k]).length();
    while round_since(&world) < HELD {
        step(&mut world, &all);
        assert!(went(&world, 1) < 0.5);
    }
    assert!(went(&world, 0) > 60.0 && went(&world, 2) > 20.0);
    holds(&mut world, &all, 30);
    assert!(went(&world, 1) > 5.0);
    // Beside another all the while, and it counts from the fifth second on.
    let mut events = Vec::new();
    while round_since(&world) < FREE {
        put(&mut world, 1, street(100.0));
        put(&mut world, 2, street(106.0));
        assert!(tagged(&events).is_empty() && round(&world).players.iter().all(|player| player.steps == 0));
        events.extend(step(&mut world, &[]));
    }
    assert!(events.iter().any(|event| matches!(event, Event::TagOn { seat: 1, players: 0b111 })));
    assert_eq!(tagged(&events), [(2, Some(1))]);
}

#[test]
fn a_touch_passes_it_on_to_the_nearest_and_of_two_as_near_to_the_lower_seat() {
    let mut world = on(4, 3);
    let (mut near, mut even) = (world.clone(), world.clone());
    put(&mut near, 3, street(300.0));
    put(&mut near, 0, street(292.0));
    put(&mut near, 2, street(306.0));
    assert_eq!(tagged(&step(&mut near, &[])), [(2, Some(3))]);
    // Of two on both sides, whichever way round they are.
    for (one, other) in [(1, 2), (2, 1)] {
        put(&mut even, 3, street(300.0));
        put(&mut even, one, street(294.0));
        put(&mut even, other, street(306.0));
        assert_eq!(tagged(&step(&mut even.clone(), &[])), [(1, Some(3))]);
    }
    // Just out of reach is none.
    put(&mut world, 3, street(300.0));
    put(&mut world, 1, street(300.0 + REACH + 0.5));
    assert!(tagged(&holds(&mut world, &[], 30)).is_empty());
    put(&mut world, 1, street(300.0 + REACH - 0.5));
    assert_eq!(tagged(&step(&mut world, &[])), [(1, Some(3))]);
    assert_eq!(round(&world).it, 1);
}

#[test]
fn no_touch_goes_through_a_wall_or_a_floor_or_far_over_a_head() {
    let at = |x: f32, y: f32, z: f32| Runner::new(home::place(vec3(x, y, z)), 0.0);
    // The front wall of the home between them, and then the same two beside one another.
    let (inside, outside) = (at(-19.0, 6.42, 0.0), at(-19.0, -2.42, 0.0));
    for runner in [&inside, &outside] {
        assert!(town().solids.fits(&RUNNER.body, runner.pos));
    }
    assert!(reach(&inside, &outside).is_some() && touches(&inside, &outside).is_none());
    assert!(touches(&inside, &at(-19.0, 14.0, 0.0)).is_some());
    // The floor with the beds between one who jumps and one who stands on it.
    let (under, over) = (at(-22.0, 45.0, 5.4), at(-22.0, 45.0, 22.0));
    assert!(reach(&under, &over).is_some() && touches(&under, &over).is_none());
    // Over a head by more than a little.
    let (low, high) = (at(4.0, 26.0, 0.0), at(4.0, 26.0, 17.0));
    assert!(touches(&low, &high).is_some() && touches(&high, &low).is_some());
    assert!(touches(&low, &at(4.0, 26.0, 18.0)).is_none());

    // And in a round.
    let mut world = on(2, 0);
    world.seats[0].as_mut().unwrap().runner = inside.clone();
    world.seats[1].as_mut().unwrap().runner = outside;
    assert!(tagged(&holds(&mut world, &[], 60)).is_empty());
    world.seats[1].as_mut().unwrap().runner = at(-19.0, 14.0, 0.0);
    assert_eq!(tagged(&step(&mut world, &[])), [(1, Some(0))]);
}

#[test]
fn the_one_who_was_it_is_safe_for_two_seconds_and_the_new_one_waits_for_one() {
    let mut world = on(3, 0);
    put(&mut world, 0, street(200.0));
    put(&mut world, 1, street(205.0));
    assert_eq!(tagged(&step(&mut world, &[])), [(1, Some(0))]);
    // A third is there at once, and is touched once the first second is over.
    let mut third = world.clone();
    put(&mut third, 2, street(208.0));
    let after = |world: &mut World| (1..400).find(|_| !tagged(&step(world, &[])).is_empty()).unwrap();
    assert_eq!(after(&mut third), WAITS);
    assert_eq!((round(&third).it, round(&third).safe(0), round(&third).safe(1), round(&third).safe(2)), (2, SAFE - WAITS, SAFE, 0));
    assert_eq!(after(&mut world), SAFE);
    assert_eq!(round(&world).it, 0);
}

#[test]
fn the_one_who_is_it_runs_and_sprints_five_in_a_hundred_faster_and_no_one_else() {
    let moves = Tuning::default().moves;
    for held in [UP, UP.holding(SPRINT)] {
        let mut world = on(3, 1);
        for index in 0..3 {
            let at = street(0.0) + vec3(0.0, (index as f32 - 1.0) * 14.0, 0.0);
            put(&mut world, index, at);
            world.seats[index].as_mut().unwrap().heading = 0.0;
        }
        holds(&mut world, &[(0, held), (1, held), (2, held)], 70);
        let speed = |k: usize| seat(&world, k).runner.vel.ground().length();
        let most = if held == UP { moves.run_speed } else { moves.sprint_speed };
        assert!((speed(0) - most).abs() < 0.5 && (speed(2) - most).abs() < 0.5, "{} and {}", speed(0), speed(2));
        assert!((speed(1) - most * FASTER).abs() < 0.5, "{} and not {}", speed(1), most * FASTER);
    }
    // Nothing else of the moves is another.
    let world = on(2, 1);
    let own = round(&world).moves(1, &moves).unwrap();
    assert_eq!(Moves { run_speed: moves.run_speed, sprint_speed: moves.sprint_speed, ..own }, moves);
    assert_eq!(round(&world).moves(0, &moves), None);
}

#[test]
fn who_stays_it_gets_faster_until_the_next_touch() {
    let mut world = on(2, 0);
    assert_eq!(round(&world).faster(), FASTER);
    let rest = 2 * EVERY - round(&world).hunts;
    holds(&mut world, &[], rest);
    assert_eq!(round(&world).faster(), FASTER + GROWS * 2.0);
    holds(&mut world, &[], EVERY * 20);
    assert_eq!(round(&world).faster(), FASTEST);
    beside(&mut world, 1, 0, 6.0);
    assert_eq!(tagged(&step(&mut world, &[])), [(1, Some(0))]);
    assert_eq!(round(&world).faster(), FASTER);
}

/// A race that is begun by the one who is it is run as by anyone.
#[test]
fn no_race_is_run_with_the_speed_of_the_one_who_is_it() {
    let (mark, _) = World::new(1, Tuning::default()).races.ends(Course::Trial(0)).unwrap();
    let runs = |mut world: World| {
        put(&mut world, 1, mark.at);
        world.seats[1].as_mut().unwrap().runner.heading = mark.heading;
        // With the way ahead held from the very step on.
        step(&mut world, &[(1, UP.holding(USE))]);
        let mut seen = Vec::new();
        for _ in 0..60 {
            step(&mut world, &[(1, UP)]);
            seen.push(seat(&world, 1).runner.pos);
        }
        assert!(seat(&world, 1).racing.is_some());
        seen
    };
    assert_eq!(runs(on(3, 1)), runs(on(3, 0)));
}

/// One who plants a flag at a sprint is in a race from that step on, and no step of it is
/// another by who was it.
#[test]
fn a_flag_planted_at_a_sprint_is_left_as_fast_as_by_anyone() {
    let mut other = on(3, 0);
    put(&mut other, 1, street(0.0) + vec3(0.0, 14.0, 0.0));
    other.seats[1].as_mut().unwrap().heading = 0.0;
    let ahead = UP.holding(SPRINT);
    holds(&mut other, &[(1, ahead)], 70);
    let mut it = other.clone();
    it.tag.as_mut().unwrap().it = 1;
    let mut plain = it.clone();
    let flag = Input { actions: SPRINT.bit() | FLAG.bit(), ..UP };
    for held in std::iter::once(flag).chain([ahead; 60]) {
        step(&mut it, &[(1, held)]);
        step(&mut other, &[(1, held)]);
        step(&mut plain, &[(1, ahead)]);
        assert_eq!(seat(&it, 1).runner, seat(&other, 1).runner);
    }
    assert!(seat(&it, 1).racing.is_some() && !playing(&it).contains(&1));
    assert!(seat(&plain, 1).runner.pos.x > seat(&it, 1).runner.pos.x + 1.0);
}

/// What seat 2 does to be out of a round.
type Goes = fn(&mut World) -> Vec<Event>;

/// Every way out of a round, for seat 2 of four.
fn ways_out() -> Vec<(&'static str, Goes)> {
    vec![
        ("home", |world| {
            let events = press(world, 2, acts(HOME));
            assert!(events.is_empty() && playing(world).contains(&2), "one press only asks");
            press(world, 2, acts(HOME))
        }),
        ("a flag", |world| press(world, 2, acts(FLAG))),
        ("the mark of a race", |world| {
            let (mark, _) = world.races.ends(Course::Trial(2)).unwrap();
            put(world, 2, mark.at);
            press(world, 2, acts(USE))
        }),
        ("a race on the phone", |world| {
            press(world, 2, acts(PHONE));
            press(world, 2, acts(LEDGES));
            press(world, 2, acts(LEDGES));
            press(world, 2, A)
        }),
        ("the phone", |world| leaves(world, 2)),
        ("a training place", |world| {
            world.seats[2].as_mut().unwrap().runner = Runner::new(home::Thing::Computer.stand().0, 0.0);
            press(world, 2, acts(USE));
            assert!(playing(world).contains(&2) && seat(world, 2).menu.is_some(), "a menu is no way out");
            press(world, 2, A)
        }),
        ("out of the match", |world| {
            let events = step(world, &[(2, Input::AWAY)]);
            assert!(world.seat(2).is_none());
            events
        }),
    ]
}

#[test]
fn whoever_goes_is_out_of_it_and_if_they_were_it_the_nearest_is() {
    for (name, goes) in ways_out() {
        // Not it: nothing else changes.
        let mut world = on(4, 0);
        let events = goes(&mut world);
        assert!(events.iter().any(|event| matches!(event, Event::TagLeft { seat: 2, players: 0b1111 })), "{name}: {events:?}");
        assert_eq!((playing(&world), round(&world).it), (vec![0, 1, 3], 0), "{name}");
        // It: the nearest to where they were is, who waits as after a touch.
        let mut world = on(4, 2);
        put(&mut world, 3, street(150.0));
        holds(&mut world, &[], 2);
        let was = seat(&world, 2).runner.pos;
        let events = goes(&mut world);
        // By where they were: where they are now is home, or a mark.
        let there = [0, 1, 3].into_iter().min_by(|a, b| {
            let off = |k: &usize| (seat(&world, *k).runner.pos - if name.contains("the mark") || name.contains("training") { round_at(name) } else { was }).length();
            off(a).total_cmp(&off(b))
        });
        assert_eq!(tagged(&events), [(there.unwrap() as u32, None)], "{name}");
        assert_eq!(playing(&world), [0, 1, 3], "{name}");
        assert!(round(&world).waits > WAITS - 3 && (0..4).all(|seat| round(&world).safe(seat) == 0), "{name}");
        // And the last two: with one gone it is over.
        let mut world = on(4, 2);
        for index in [0, 1] {
            leaves(&mut world, index);
        }
        assert_eq!(playing(&world), [2, 3]);
        let events = goes(&mut world);
        assert!(events.contains(&Event::TagOver { players: 0b1000 }), "{name}: {events:?}");
        assert!(!round(&world).on() && round(&world).winners().is_empty());
        holds(&mut world, &[], SHOWN + 1);
        assert!(world.tag.is_none());
    }
}

/// Where a way out had them stand before they went, by a flag or at the computer.
fn round_at(name: &str) -> Vec3 {
    if name.contains("training") { home::Thing::Computer.stand().0 } else { World::new(1, Tuning::default()).races.ends(Course::Trial(2)).unwrap().0.at }
}

#[test]
fn a_friend_comes_in_late_from_where_they_stand_and_not_with_less_time_than_the_rest() {
    let mut world = on(3, 1);
    let round_of = |world: &mut World, steps: [u32; 3]| {
        let round = world.tag.as_mut().unwrap();
        round.since = 4000;
        round.players.iter_mut().zip(steps).for_each(|(player, steps)| player.steps = steps);
    };
    round_of(&mut world, [300, 900, 0]);
    // One comes into the match, and is told of it.
    let mut inputs = [NONE; SEATS];
    inputs[4..].fill(Input::AWAY);
    world.step_players(&inputs, &mut Vec::new());
    holds(&mut world, &[(3, UP)], 30);
    holds(&mut world, &[], 30);
    let at = seat(&world, 3).runner.pos;
    page(&mut world, 3);
    let events = press(&mut world, 3, A);
    assert!(events.contains(&Event::TagJoined { seat: 3, players: 0b1111 }), "{events:?}");
    assert!((seat(&world, 3).runner.pos - at).length() < 1.0);
    let steps = |world: &World, seat: u8| round(world).players.iter().find(|player| player.seat == seat).unwrap().steps;
    let usual = steps(&world, 3);
    assert!((400..430).contains(&usual), "{usual}");
    // Out and in again is no way to less, for one who had more or had none.
    for (index, least) in [(1, 900), (2, 400)] {
        leaves(&mut world, index);
        assert!(!playing(&world).contains(&index));
        press(&mut world, index, acts(PHONE));
        press(&mut world, index, A);
        assert!(playing(&world).contains(&index) && steps(&world, index as u8) >= least);
    }
    // One in a race is out of that as they join.
    press(&mut world, 0, acts(FLAG));
    assert!(!playing(&world).contains(&0) && seat(&world, 0).racing.is_some());
    page(&mut world, 0);
    let events = press(&mut world, 0, A);
    assert!(events.contains(&Event::RaceLeft { seat: 0 }) && playing(&world) == [0, 1, 2, 3] && seat(&world, 0).racing.is_none());
}

/// Going out and in again is no way to be rid of it, by any way out there is.
#[test]
fn one_who_goes_out_as_the_one_who_is_it_is_it_again_on_coming_back() {
    // At a training place there is no Join, and one who was out of the match is a new guest.
    for (name, goes) in ways_out().into_iter().filter(|(name, _)| !["a training place", "out of the match"].contains(name)) {
        let mut world = on(4, 2);
        goes(&mut world);
        let (steps, next) = (round(&world).players[2].steps, round(&world).it);
        assert!(next != 2 && round(&world).owes(seat(&world, 2).who), "{name}");
        holds(&mut world, &[], 100);
        assert!(!playing(&world).contains(&2), "{name}");
        page(&mut world, 2);
        assert!(says(&world, 2).iter().any(|text| text == "You join as it"), "{name}");
        // Beside another, whom they are not to touch at once.
        beside(&mut world, 2, usize::from(next), 6.0);
        let events = press(&mut world, 2, A);
        assert!(events.contains(&Event::TagJoined { seat: 2, players: 0b1111 }), "{name}: {events:?}");
        assert_eq!(tagged(&events), [(2, None)], "{name}");
        assert_eq!((round(&world).it, round(&world).players[2].owes), (2, false), "{name}");
        assert!(round(&world).players[2].steps >= steps && round(&world).waits > WAITS - 3, "{name}");
        // The one who was it for that while is not it again at once.
        assert!(round(&world).safe(usize::from(next)) > SAFE - 3, "{name}");
        // Out as another they are no more it than they were.
        let mut world = on(4, 0);
        goes(&mut world);
        assert!(!round(&world).owes(seat(&world, 2).who), "{name}");
        page(&mut world, 2);
        assert!(tagged(&press(&mut world, 2, A)).is_empty() && round(&world).it == 0, "{name}");
    }
}

/// A member of a shared world who is back in another seat owes it as they did.
#[test]
fn who_owes_it_is_known_by_who_they_are_and_not_by_their_seat() {
    let mut world = on(3, 1);
    world.tag.as_mut().unwrap().players[1].who = 77;
    world.seats[1].as_mut().unwrap().who = 77;
    let all = |member: usize| -> [Input; SEATS] {
        std::array::from_fn(|k| if k == member { Input { member: 77, ..NONE } } else if k == 0 || k == 2 { NONE } else { Input::AWAY })
    };
    for _ in 0..3 {
        world.step_players(&all(SEATS), &mut Vec::new());
    }
    assert!(round(&world).owes(77));
    let mut events = Vec::new();
    let mut pressed = |world: &mut World, input: Input| {
        for input in [input, NONE] {
            let mut inputs = all(4);
            inputs[4] = Input { member: 77, ..input };
            world.step_players(&inputs, &mut events);
            world.check_invariants().unwrap();
        }
    };
    pressed(&mut world, NONE);
    pressed(&mut world, acts(PHONE));
    pressed(&mut world, A);
    assert_eq!((playing(&world), round(&world).it, round(&world).players.len()), (vec![0, 2, 4], 4, 3));
}

#[test]
fn out_of_a_round_takes_a_second_press_and_forgets_the_first() {
    let mut world = on(4, 0);
    // The habit of the radio's page: out with it, and away.
    press(&mut world, 1, acts(PHONE));
    assert_eq!(press(&mut world, 1, A), []);
    assert!(says(&world, 1).iter().any(|text| text == "AGAIN TO LEAVE"));
    press(&mut world, 1, acts(PHONE));
    page(&mut world, 1);
    assert_eq!(press(&mut world, 1, A), []);
    // Some seconds later the first is no more, nor after another page.
    holds(&mut world, &[], 160);
    assert_eq!(press(&mut world, 1, A), []);
    for _ in 0..3 {
        press(&mut world, 1, acts(LEDGES));
    }
    assert_eq!(press(&mut world, 1, A), []);
    assert_eq!(playing(&world), [0, 1, 2, 3]);
    assert!(press(&mut world, 1, A).contains(&Event::TagLeft { seat: 1, players: 0b1111 }));
    // And by the mouse.
    press(&mut world, 2, acts(PHONE));
    holds(&mut world, &[], 15);
    let click = Input { mouse_left: true, ..NONE };
    for word in ["LEAVE", "AGAIN TO LEAVE"] {
        assert!(playing(&world).contains(&2));
        let at = place_of(&world, 2, word);
        points(&mut world, 2, at);
        press(&mut world, 2, click);
    }
    assert_eq!(playing(&world), [0, 3]);
}

/// Who means to leave as the time is up starts no other round.
#[test]
fn no_round_is_started_in_the_first_moments_after_one() {
    let mut world = on(3, 0);
    page(&mut world, 2);
    press(&mut world, 2, A);
    world.tag.as_mut().unwrap().since = FREE + 3 * 3600 - 1;
    assert_eq!(step(&mut world, &[]), [Event::TagOver { players: 0b111 }]);
    for _ in 0..SETTLES / 2 - 1 {
        assert_eq!(press(&mut world, 2, A), []);
    }
    assert!(!round(&world).on() && seat(&world, 2).phone.is_some());
    holds(&mut world, &[], 4);
    assert!(press(&mut world, 2, A).iter().any(|event| matches!(event, Event::TagBegan { seat: 2, .. })));
}

#[test]
fn of_two_starts_on_one_step_there_is_one_round_and_all_but_the_first_face_outward() {
    let mut world = is_in(Start::Park, 6);
    page(&mut world, 1);
    page(&mut world, 4);
    // A press of `home` before it is not half of a way out of it.
    press(&mut world, 2, acts(HOME));
    assert!(seat(&world, 2).asks > 0);
    let events = step(&mut world, &[(1, A), (4, A)]);
    let began: Vec<&Event> = events.iter().filter(|event| matches!(event, Event::TagBegan { .. })).collect();
    assert!(matches!(began[..], [Event::TagBegan { seat: 1, .. }]), "{events:?}");
    assert_eq!(round(&world).by, Some(1));
    let first = seat(&world, 1).runner.pos;
    for index in 0..6 {
        let own = seat(&world, index);
        assert!(own.phone.is_none() && own.asks == 0);
        let out = (own.runner.pos - first).ground().normalized();
        assert!(index == 1 || out.dot(Vec2::from_angle(own.heading)) > 0.99, "{index}");
    }
}

/// One who is new to a round has a moment to get away, and one who was in it has not.
#[test]
fn who_comes_in_late_is_safe_at_first() {
    let mut world = on(4, 0);
    world.tag.as_mut().unwrap().players.remove(2);
    beside(&mut world, 2, 0, 6.0);
    page(&mut world, 2);
    let events = press(&mut world, 2, A);
    assert!(events.contains(&Event::TagJoined { seat: 2, players: 0b1111 }) && tagged(&events).is_empty(), "{events:?}");
    assert!(tagged(&holds(&mut world, &[], SAFE - 3)).is_empty());
    assert_eq!(tagged(&holds(&mut world, &[], 3)), [(2, Some(0))]);
    // Out and in again is no way to be safe.
    let mut world = on(4, 0);
    leaves(&mut world, 2);
    beside(&mut world, 2, 0, 6.0);
    page(&mut world, 2);
    assert_eq!(tagged(&press(&mut world, 2, A)), [(2, Some(0))]);
}

/// How often what is drawn for a seat has a mark of a kind.
fn marks(world: &World, index: usize, kind: &str, id: u32) -> usize {
    let mut d = DrawList::new();
    world.draw_seat(index as u32, &mut d);
    d.commands().iter().filter(|command| command.tag.is_some_and(|tag| tag.kind == kind && tag.id == id)).count()
}

/// The middle of the pointer of a seat, which is a box of dark under a color, and that color.
fn pointed_at(world: &World, index: usize) -> (Vec2, Color) {
    let mut d = DrawList::new();
    world.draw_seat(index as u32, &mut d);
    let boxes = d.commands().iter().filter(|command| command.tag.is_some_and(|tag| tag.kind == "pointer" && tag.id == 0));
    let boxes: Vec<(Rect, Color)> = boxes.filter_map(|command| if let Op::Rect { rect, color, .. } = &command.op { Some((*rect, *color)) } else { None }).collect();
    (vec2(boxes[0].0.x + 8.0, boxes[0].0.y + 6.0), boxes[1].1)
}

/// Turns a seat to where another is.
fn faces(world: &mut World, index: usize, other: usize) {
    let off = seat(world, other).runner.pos - seat(world, index).runner.pos;
    world.seats[index].as_mut().unwrap().heading = off.ground().angle();
}

#[test]
fn who_is_it_is_marked_for_all_and_told_to_each_from_their_side() {
    // An arrow over them has the number 1 and the ring round their feet 0.
    let (arrow, ring) = (1, 0);
    let mut world = on(4, 1);
    put(&mut world, 0, street(200.0));
    put(&mut world, 1, street(300.0));
    put(&mut world, 2, street(380.0));
    put(&mut world, 3, street(620.0));
    holds(&mut world, &[], 1);
    for index in [0, 2, 3] {
        faces(&mut world, index, 1);
        assert!(marks(&world, index, "it", arrow) > 0 && marks(&world, index, "it", ring) > 0);
        let color = pointed_at(&world, index).1;
        assert!(color.r > 200 && color.g < 100, "the color of being it, {color:?}");
    }
    // Their own is the ring alone, and nothing in a view through their eyes.
    assert!(marks(&world, 1, "it", arrow) == 0 && marks(&world, 1, "it", ring) > 0);
    let mut eyes = world.clone();
    press(&mut eyes, 1, acts(VIEW));
    assert!(seat(&eyes, 1).view == View::Eyes && marks(&eyes, 1, "it", ring) == 0);
    // The edge is for them, and for one who is near them.
    let edges: Vec<bool> = (0..4).map(|index| marks(&world, index, "it_edge", 0) > 0).collect();
    assert_eq!(edges, [false, true, true, false]);
    let has = |world: &World, index: usize, said: &str| says(world, index).iter().any(|text| text.contains(said));
    assert!(has(&world, 1, "YOU ARE IT") && has(&world, 1, "is 10m away"));
    assert!(has(&world, 2, "is it, only 10m away!") && has(&world, 3, "is it, 40m away"));
    // The pointer of the one who is it is on the nearest, in the picture before them and at the
    // side the other is to.
    faces(&mut world, 1, 2);
    assert!((pointed_at(&world, 1).0.x - 320.0).abs() < 8.0 && marks(&world, 1, "pointer", 1) == 0);
    let top = seat(&world, 2).look.top_color;
    assert_eq!(pointed_at(&world, 1).1, parkour::look::COLORS[usize::from(top)].1);
    for (turn, side) in [(1.6, 32.0), (-1.6, 608.0)] {
        world.seats[1].as_mut().unwrap().heading += turn;
        assert!((pointed_at(&world, 1).0.x - side).abs() < 1.0 && marks(&world, 1, "pointer", 1) == 1);
        world.seats[1].as_mut().unwrap().heading -= turn;
    }
    // One in the round alone is told of it.
    let mut out = world.clone();
    press(&mut out, 0, acts(FLAG));
    assert!(marks(&out, 0, "it_edge", 0) == 0 && !has(&out, 0, "is it,"));
}

/// Just after a touch: who waits, who is safe, whom the new one is sent after, and the news.
#[test]
fn a_touch_is_told_with_who_is_safe_and_who_waits() {
    let has = |world: &World, index: usize, said: &str| says(world, index).iter().any(|text| text.contains(said));
    let name = |world: &World, index: usize| parkour::look::COLORS[usize::from(seat(world, index).look.top_color)].0;
    let mut world = on(3, 0);
    put(&mut world, 0, street(200.0));
    put(&mut world, 1, street(205.0));
    put(&mut world, 2, street(270.0));
    assert_eq!(tagged(&step(&mut world, &[])), [(1, Some(0))]);
    let (was, now, far) = (name(&world, 0), name(&world, 1), name(&world, 2));
    assert!(has(&world, 1, "a touch counts in 1"));
    // Who was it is no one to go for, though they are the nearest.
    assert_eq!(round(&world).sought(1, &world.seats).unwrap().0.seat, 2);
    assert!(has(&world, 0, "you are safe for 2") && marks(&world, 0, "it_edge", 0) == 0);
    assert!(marks(&world, 2, "it_edge", 0) > 0);
    // Each has the news from their side.
    assert!(has(&world, 1, &format!("{was} tagged you")) && has(&world, 1, "You are it"));
    assert!(has(&world, 0, &format!("You tagged {now}")) && has(&world, 2, &format!("{was} tagged {now}")) && has(&world, 2, &format!("{now} is it")));
    holds(&mut world, &[], WAITS);
    assert!(has(&world, 1, &format!("{far} is 8m away")));
    // With no one else to go for, it is said for how long.
    let mut two = on(2, 0);
    beside(&mut two, 1, 0, 6.0);
    holds(&mut two, &[], WAITS + 1);
    assert!(has(&two, 1, &format!("{was} is safe for 1")));
    // And from then on the one who was it is in danger as all others are.
    beside(&mut two, 1, 0, 40.0);
    holds(&mut two, &[], WAITS);
    assert!(marks(&two, 0, "it_edge", 0) > 0 && has(&two, 0, "only 5m away!"));
}

#[test]
fn the_bar_names_the_way_to_the_page_and_a_new_top_is_a_new_name() {
    let mut world = on(3, 1);
    for index in 0..3 {
        assert!(says(&world, index).iter().any(|text| text.contains("{phone}")), "{:?}", says(&world, index));
    }
    world.seats[1].as_mut().unwrap().look.top_color = 7;
    holds(&mut world, &[], 1);
    let name = parkour::look::COLORS[7].0;
    assert!(says(&world, 0).iter().any(|text| text.starts_with(&format!("{name} is it"))));
}

/// Through one's own eyes a mark is on who is in the picture, or over them, and never beside.
#[test]
fn a_mark_in_first_person_is_on_one_who_is_near_and_in_the_picture() {
    let mut world = on(2, 1);
    let own = world.seats[0].as_mut().unwrap();
    (own.view, own.heading) = (View::Eyes, 0.0);
    for (x, y) in [(16.0, 6.0), (16.0, -6.0), (24.0, 14.0), (30.0, 14.0), (40.0, 24.0), (40.0, -12.0), (90.0, 20.0)] {
        put(&mut world, 0, street(300.0));
        put(&mut world, 1, street(300.0) + vec3(x, y, 0.0));
        world.seats[0].as_mut().unwrap().heading = 0.0;
        let body = seat(&world, 0).camera(&world.tuning).project(seat(&world, 1).runner.pos + vec3(0.0, 0.0, 8.0), (640, 360)).unwrap();
        let mark = pointed_at(&world, 0).0;
        assert!((mark.x - body.x).abs() < 30.0 && marks(&world, 0, "pointer", 1) == 0, "{x} ahead, {y} aside: {mark:?} for one at {body:?}");
    }
}

/// The table is for those who were in the round, and not for one who comes to a seat of it.
#[test]
fn the_table_is_not_shown_to_one_who_came_after_it() {
    let mut world = on(4, 0);
    beside(&mut world, 1, 0, 6.0);
    step(&mut world, &[]);
    leaves(&mut world, 3);
    world.tag.as_mut().unwrap().since = FREE + 3 * 3600 - 1;
    step(&mut world, &[]);
    // Nothing is said beside it of who was it last, and who went is.
    assert!(round(&world).news.iter().all(|news| news.what == What::Left) && !round(&world).news.is_empty());
    assert!(says(&world, 0).iter().any(|text| text == "The round is over") && !says(&world, 0).iter().any(|text| text.ends_with(" is it")));
    let wins = |world: &World, index: usize| says(world, index).iter().any(|text| text.contains(" it for "));
    assert!(wins(&world, 0) && wins(&world, 2));
    step(&mut world, &[(2, Input::AWAY)]);
    step(&mut world, &[(2, NONE)]);
    let mut inputs = [NONE; SEATS];
    inputs[4..].fill(Input::AWAY);
    world.step_players(&inputs, &mut Vec::new());
    assert!(world.seat(2).is_some() && wins(&world, 0) && !wins(&world, 2));
    assert!(!says(&world, 2).iter().any(|text| text == "The round is over"));
}

#[test]
fn it_is_ended_by_who_started_it_or_by_anyone_once_they_are_gone() {
    let has = |world: &World, index: usize| asks(world.tag.as_ref(), index, 0, 2, false).into_iter().map(|(ask, _)| ask).collect::<Vec<_>>();
    let mut world = on(3, 1);
    assert_eq!(has(&world, 0), [Ask::Leave, Ask::End]);
    assert_eq!(has(&world, 1), [Ask::Leave]);
    assert_eq!(has(&world, 5), [Ask::Join]);
    let mut gone = world.clone();
    press(&mut gone, 0, acts(FLAG));
    assert_eq!(has(&gone, 1), [Ask::Leave, Ask::End]);
    page(&mut world, 0);
    // A press on Leave is none on the other, and either asks for a second.
    press(&mut world, 0, A);
    press(&mut world, 0, DOWN);
    assert_eq!(press(&mut world, 0, A), []);
    assert!(says(&world, 0).iter().any(|text| text == "AGAIN TO END IT"));
    let events = press(&mut world, 0, A);
    assert!(events.contains(&Event::TagOver { players: 0b111 }) && !round(&world).on());
    // And there is another a moment later, by anyone.
    assert_eq!(has(&world, 1), [Ask::Start(0)]);
    holds(&mut world, &[], SETTLES);
    page(&mut world, 1);
    assert!(says(&world, 1).iter().any(|text| text == "AGAIN"));
    press(&mut world, 1, A);
    assert!(round(&world).on() && round(&world).by == Some(1) && round(&world).players.iter().all(|player| player.steps == 0));
}

#[test]
fn the_time_as_it_is_counted_from_the_fifth_second_and_the_least_of_it_wins() {
    let mut world = on(3, 0);
    // Two hundred steps, and then the next has it, and the third never.
    let steps = |world: &World| round(world).players.iter().map(|player| player.steps).collect::<Vec<_>>();
    assert_eq!(steps(&world), [1, 0, 0]);
    holds(&mut world, &[], 199);
    beside(&mut world, 1, 0, 6.0);
    assert_eq!(tagged(&step(&mut world, &[])), [(1, Some(0))]);
    put(&mut world, 1, street(400.0));
    holds(&mut world, &[], 50);
    assert_eq!(steps(&world), [201, 50, 0]);
    assert_eq!(round(&world).left(), 3 * 3600 - 251);
    let rest = round(&world).left();
    let events = holds(&mut world, &[], rest - 1);
    assert!(!events.iter().any(|event| matches!(event, Event::TagOver { .. })) && round(&world).left() == 1);
    assert_eq!(step(&mut world, &[]), [Event::TagOver { players: 0b111 }]);
    let table: Vec<(u8, u32)> = round(&world).table().iter().map(|player| (player.seat, player.steps)).collect();
    assert_eq!(table, [(2, 0), (0, 201), (1, 3 * 3600 - 201)]);
    assert_eq!(round(&world).winners().iter().map(|player| player.seat).collect::<Vec<_>>(), [2]);
    // Each sees it from their side, and no one is touched any more.
    assert!(says(&world, 2).iter().any(|text| text == "You win!") && says(&world, 0).iter().any(|text| text == "Green wins"));
    beside(&mut world, 0, 1, 0.0);
    let events = holds(&mut world, &[], SHOWN);
    assert!(tagged(&events).is_empty() && world.tag.is_some());
    step(&mut world, &[]);
    assert!(world.tag.is_none());
    // Two who had none of it win together.
    let mut world = on(4, 0);
    world.tag.as_mut().unwrap().since = FREE + 3 * 3600 - 1;
    step(&mut world, &[]);
    assert_eq!(round(&world).winners().len(), 3);
    assert!(says(&world, 1).iter().any(|text| text == "You win!") && says(&world, 0).iter().any(|text| text == "A tie"));
}

#[test]
fn one_who_falls_out_of_the_island_is_back_and_still_in_it() {
    for it in [0, 1] {
        let mut world = on(3, it);
        put(&mut world, 1, vec3(-1200.0, 0.0, -60.0));
        let events = holds(&mut world, &[], 120);
        assert!(events.contains(&Event::Returned { seat: 1 }), "{events:?}");
        assert!(playing(&world) == [0, 1, 2] && round(&world).it == it as u8);
    }
}

#[test]
fn nothing_of_it_is_kept() {
    let mut world = on(3, 1);
    // But that they had the phone out to begin it, which its hint goes by.
    assert_eq!(std::mem::take(&mut world.seats[0].as_mut().unwrap().practice), Practice { phone: 1, ..Practice::default() });
    let before = is_in(Start::Street, 3);
    assert_eq!(world.own_save(0), before.own_save(0));
    let kept = world.world_save().unwrap();
    assert!(!kept.json().contains("minutes"));
    assert!(World::load(1, Tuning::default(), &kept).unwrap().tag.is_none());
    // One who comes into a match is sent it with the rest, and a state without one is read.
    let sent = serde_json::to_string(&world).unwrap();
    assert!(serde_json::from_str::<World>(&sent).unwrap() == world);
    let old = serde_json::to_string(&before).unwrap().replace("\"tag\":null,", "");
    assert!(!old.contains("\"tag\"") && serde_json::from_str::<World>(&old).unwrap() == before);
}

#[test]
fn a_tag_is_heard_by_all_who_play_and_by_the_two_of_them_as_their_own() {
    let mut world = on(3, 0);
    beside(&mut world, 1, 0, 6.0);
    let events = step(&mut world, &[]);
    let event = events.iter().find(|event| matches!(event, Event::Tagged { .. })).unwrap();
    let heard: Vec<Option<&str>> = (0..4).map(|seat| World::sound_seat(event, seat)).collect();
    assert_eq!(heard, [Some("tag_passed"), Some("tag_you"), Some("tag"), None]);
    // Wherever they are.
    assert_eq!(World::sound_place(event), None);
}

/// Whether what is written is in the picture, on the phone if it is the phone's, and no line
/// is over another.
fn fits(world: &World, index: usize, what: &str) {
    let mut lines = texts(world, index);
    // The bar at the bottom and the ledges' key are the engine's and are as they were.
    lines.retain(|(at, ..)| at.y < 345.0);
    for (k, (at, text, wide, kind)) in lines.iter().enumerate() {
        let (from, to) = if *kind == "phone" { (452.0, 618.0) } else { (0.0, 640.0) };
        assert!(at.x >= from && at.x + wide <= to, "{what}: `{text}` is from {} to {}", at.x, at.x + wide);
        for (other, more, long, _) in &lines[..k] {
            let apart = at.x >= other.x + long || other.x >= at.x + wide || (at.y - other.y).abs() < 0.1 && text == more || (at.y - other.y).abs() >= 8.0;
            assert!(apart, "{what}: `{text}` is over `{more}`");
        }
    }
}

#[test]
fn all_that_is_said_fits_on_the_phone_and_in_the_picture() {
    let mut world = is_in(Start::Street, 8);
    // The longest name there is, for the one who starts it.
    world.seats[0].as_mut().unwrap().look.top_color = 8;
    world.seats[4].as_mut().unwrap().run = Some(drill::Run { drill: 0, ..Default::default() });
    page(&mut world, 0);
    holds(&mut world, &[], 20);
    fits(&world, 0, "with friends");
    press(&mut world, 0, A);
    world.tag.as_mut().unwrap().it = 0;
    for steps in [40, HELD, FREE] {
        let since = round_since(&world);
        holds(&mut world, &[], steps.saturating_sub(since) + 16);
        for index in 0..8 {
            fits(&world, index, &format!("at {steps}"));
        }
    }
    world.tag.as_mut().unwrap().players.iter_mut().for_each(|player| player.steps = 9000 + u32::from(player.seat));
    world.tag.as_mut().unwrap().since = 12_000;
    world.tag.as_mut().unwrap().minutes = MINUTES[2];
    for index in 0..8 {
        page(&mut world, index);
    }
    holds(&mut world, &[], 20);
    for index in 0..8 {
        fits(&world, index, "the page in a round");
        press(&mut world, index, acts(PHONE));
    }
    world.tag.as_mut().unwrap().since = FREE + 5 * 3600 - 1;
    holds(&mut world, &[], 200);
    for index in 0..8 {
        fits(&world, index, "the table");
        page(&mut world, index);
    }
    holds(&mut world, &[], 20);
    fits(&world, 1, "the page after it");
}

/// What the one who is it holds who goes for the nearest: turned to them, and ahead at a sprint.
fn chases(world: &World, index: usize) -> Input {
    let own = seat(world, index);
    let off = |player: &parkour::tag::Player| seat(world, usize::from(player.seat)).runner.pos - own.runner.pos;
    let others = round(world).playing().filter(|player| usize::from(player.seat) != index);
    let way = others.map(off).min_by(|one, other| one.length().total_cmp(&other.length())).unwrap();
    let turn = parkour::runner::wrapped(way.ground().angle() - own.heading) / Tuning::default().look_speed;
    Input { look: (turn.clamp(-300.0, 300.0) as i16, 0), a: world.tick % 40 < 4, ..UP.holding(SPRINT) }
}

/// Eight who press anything at all, from the phone and out of it, and the one who is it after
/// the others half of the time, each step checked.
#[test]
fn eight_play_with_any_buttons_and_the_state_is_whole() {
    let (mut began, mut touched, mut left, mut joined, mut over) = (0, 0, 0, 0, 0);
    for seed in 0..16 {
        let mut rng = Rng::new(seed);
        let starts_at = [Start::Home, Start::Street, Start::Medina, Start::Roof][seed as usize % 4];
        let mut world = is_in(starts_at, SEATS);
        let mut held = [(NONE, 0_u32); SEATS];
        // Now and then the time is nearly up.
        for step_at in 0..2400 {
            if step_at % 700 == 699 && let Some(round) = &mut world.tag && round.on() {
                round.since = round.since.max(FREE + round.minutes * 3600 - 40);
            }
            for (index, (input, left)) in held.iter_mut().enumerate() {
                if *left > 0 {
                    *left -= 1;
                    continue;
                }
                let acts = [PHONE, LEDGES, LEDGES, USE, FLAG, HOME, DROP, SPRINT];
                let ways = [UP, UP, UP.holding(SPRINT), UP.holding(SPRINT), LEFT, RIGHT, DOWN, A, Input { a: true, ..UP }];
                *input = if rng.chance(0.12) { NONE.holding(acts[rng.index(acts.len())]) } else { ways[rng.index(ways.len())] };
                // With the phone out, about on it, and to the page of tag more often than not.
                if let Some(phone) = world.seat(index).and_then(|own| own.phone.as_ref()) {
                    let on = [NONE.holding(LEDGES), NONE.holding(LEDGES), A, DOWN, RIGHT, NONE.holding(PHONE)];
                    let at_tag = [A, A, DOWN, LEFT, NONE.holding(PHONE), NONE.holding(LEDGES)];
                    *input = if rng.chance(0.3) { NONE } else if phone.page == Page::Tag { at_tag[rng.index(6)] } else { on[rng.index(6)] };
                }
                input.look = if rng.chance(0.3) { (rng.range_i32(-90, 90) as i16, 0) } else { (0, 0) };
                *left = rng.range_i32(1, if world.seat(index).is_some_and(|own| own.phone.is_some()) { 5 } else { 30 }) as u32;
            }
            let mut inputs: [Input; SEATS] = std::array::from_fn(|seat| held[seat].0);
            for (index, input) in inputs.iter_mut().enumerate() {
                let hunts = world.tag.as_ref().is_some_and(|round| round.is_it(index) && round.counts()) && step_at % 200 < 170;
                if hunts && world.seat(index).is_some_and(|own| own.phone.is_none() && own.menu.is_none()) {
                    *input = chases(&world, index);
                }
            }
            // One goes out of the match for a while.
            if (900..1300).contains(&step_at) {
                inputs[(seed % 8) as usize] = Input::AWAY;
            }
            let mut events = Vec::new();
            world.step_players(&inputs, &mut events);
            world.check_invariants().unwrap_or_else(|error| panic!("seed {seed}, step {step_at}: {error}"));
            for event in &events {
                match event {
                    Event::TagBegan { .. } => began += 1,
                    Event::Tagged { by: Some(_), .. } => touched += 1,
                    Event::TagLeft { .. } => left += 1,
                    Event::TagJoined { .. } => joined += 1,
                    Event::TagOver { .. } => over += 1,
                    _ => {}
                }
            }
        }
    }
    println!("{began} rounds, {touched} touches, {left} left, {joined} joined, {over} over");
    assert!(began > 20 && touched > 10 && left > 40 && joined > 5 && over > 10);
}

#[test]
fn eight_at_home_are_all_in_and_apart_and_the_round_is_small() {
    let mut world = is_in(Start::Home, SEATS);
    let events = starts(&mut world, 3);
    assert_eq!(playing(&world).len(), SEATS, "{events:?}");
    for index in 0..SEATS {
        let own = seat(&world, index).runner.pos;
        assert!((0..index).all(|other| (seat(&world, other).runner.pos - own).length() > SPREAD - 0.5));
    }
    // The round is no weight on a state that is copied at each step.
    let text = serde_json::to_string(&world.tag).unwrap();
    assert!(text.len() < 1500, "{} bytes", text.len());
}
