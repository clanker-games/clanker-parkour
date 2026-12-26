//! The phone and its radio: out and away, its stations and how loud by the keys and by the
//! mouse, that one who has it out stands and the others do not, and that it is kept.

use engine::prelude::*;
use parkour::radio::{KeptRadio, LOUDEST, Radio, STATIONS};
use parkour::{Event, HOME, Kept, PHONE, Seat, Start, Tuning, USE, World};

const NONE: Input = Input::NONE;
const UP: Input = Input { up: true, ..NONE };
const DOWN: Input = Input { down: true, ..NONE };
const LEFT: Input = Input { left: true, ..NONE };
const RIGHT: Input = Input { right: true, ..NONE };

fn acts(act: Act) -> Input {
    NONE.holding(act)
}

fn step(world: &mut World, first: Input, others: Input) -> Vec<Event> {
    let mut events = Vec::new();
    world.step_players(&[first, others, others, others], &mut events);
    world.check_invariants().unwrap();
    events
}

/// Pressed by the first and let go of. The steps of feet are left out.
fn press(world: &mut World, input: Input) -> Vec<Event> {
    let mut events = step(world, input, NONE);
    events.extend(step(world, NONE, NONE));
    events.retain(|event| !matches!(event, Event::Stepped { .. }));
    events
}

fn own(world: &World) -> &Seat {
    world.seat(0).unwrap()
}

/// In the street, with the phone of the first out.
fn out() -> World {
    let mut world = World::new(1, Tuning { start: Start::Street, ..Tuning::default() });
    for _ in 0..4 {
        step(&mut world, NONE, NONE);
    }
    assert_eq!(press(&mut world, acts(PHONE)), [Event::PhoneOut { seat: 0 }]);
    assert!(own(&world).phone.is_some());
    world
}

/// Moves the mouse until the pointer of the first is at a place of the canvas.
fn points(world: &mut World, to: Vec2) {
    for _ in 0..400 {
        let from = own(world).phone.as_ref().unwrap().pointer.unwrap_or(vec2(320.0, 180.0));
        let off = to - from;
        if off.length() < 1.0 {
            return;
        }
        let count = |by: f32| if by.abs() < 0.5 { 0 } else { (by * 2.0).clamp(-90.0, 90.0) as i16 };
        step(world, Input { look: (count(off.x), count(off.y)), ..NONE }, NONE);
    }
    panic!("the pointer does not get to {to:?}");
}

/// The middle of the first box that is drawn with a tag.
fn drawn(world: &World, tag: &str, id: u32) -> Vec2 {
    let mut d = DrawList::new();
    world.draw_seat(0, &mut d);
    let shown = d.commands().iter().find_map(|command| match command.op {
        Op::Rect { rect, .. } if command.tag.is_some_and(|its| its.kind == tag && its.id == id) => Some(rect.center()),
        _ => None,
    });
    shown.unwrap_or_else(|| panic!("no {tag} {id}"))
}

#[test]
fn up_and_down_go_through_the_stations_and_round() {
    let mut world = out();
    // The first is on for one who never touched it.
    assert_eq!(own(&world).radio, Radio { on: 1, loud: 7 });
    assert_eq!(press(&mut world, UP), [Event::Dialed { seat: 0, station: 0 }]);
    for (k, station) in STATIONS.iter().enumerate() {
        let on = k as u32 + 1;
        assert_eq!(press(&mut world, DOWN), [Event::Dialed { seat: 0, station: on }]);
        assert_eq!(own(&world).radio.station(), Some(station));
    }
    press(&mut world, DOWN);
    assert_eq!(own(&world).radio.station(), None);
    press(&mut world, UP);
    assert_eq!(own(&world).radio.station(), STATIONS.last());
}

#[test]
fn left_and_right_are_how_loud_it_is_and_it_stops_at_both_ends() {
    let mut world = out();
    press(&mut world, DOWN);
    let first = own(&world).radio.level();
    press(&mut world, RIGHT);
    assert!(own(&world).radio.level() > first);
    for _ in 0..12 {
        press(&mut world, RIGHT);
    }
    assert_eq!((own(&world).radio.loud, own(&world).radio.level()), (LOUDEST, 1.0));
    assert_eq!(press(&mut world, RIGHT), []);
    for _ in 0..12 {
        press(&mut world, LEFT);
    }
    assert_eq!((own(&world).radio.loud, own(&world).radio.level()), (0, 0.0));
}

#[test]
fn the_mouse_picks_a_station_and_how_loud_and_turns_no_view() {
    let mut world = out();
    let heading = own(&world).heading;
    for _ in 0..12 {
        step(&mut world, NONE, NONE);
    }
    // The row it is on is lit, so its place is read there and the others from it.
    let first = drawn(&world, "station", 1);
    press(&mut world, DOWN);
    let each = drawn(&world, "station", 2) - first;
    let click = Input { mouse_left: true, ..NONE };
    for on in [6, 3, 0] {
        points(&mut world, first + each * (on as f32 - 1.0));
        press(&mut world, click);
        assert_eq!(own(&world).radio.on, on);
    }
    let loud = |world: &World, k: u32| drawn(world, "volume", k);
    let to = loud(&world, 2);
    points(&mut world, to);
    press(&mut world, click);
    assert!((2..=3).contains(&own(&world).radio.loud), "{:?}", own(&world).radio);
    let to = loud(&world, 9) + vec2(6.0, 0.0);
    points(&mut world, to);
    press(&mut world, click);
    assert_eq!(own(&world).radio.loud, LOUDEST);
    assert_eq!(own(&world).heading, heading);
}

#[test]
fn a_way_that_is_held_as_it_comes_out_is_none_of_its_own_until_it_is_let_go_of() {
    let mut world = World::new(1, Tuning { start: Start::Street, ..Tuning::default() });
    for _ in 0..10 {
        step(&mut world, UP, NONE);
    }
    step(&mut world, UP.holding(PHONE), NONE);
    let on = own(&world).radio;
    for _ in 0..60 {
        assert!(step(&mut world, UP, NONE).iter().all(|event| !matches!(event, Event::Dialed { .. })));
    }
    assert_eq!(own(&world).radio, on);
    step(&mut world, NONE, NONE);
    assert_eq!(press(&mut world, UP), [Event::Dialed { seat: 0, station: 0 }]);
}

#[test]
fn the_mouse_picks_how_long_a_round_of_tag_is() {
    use parkour::phone::Page;
    let mut world = out();
    for _ in 0..12 {
        step(&mut world, NONE, NONE);
    }
    let word = |world: &World, word: &str| {
        let mut d = DrawList::new();
        world.draw_seat(0, &mut d);
        let at = d.commands().iter().find_map(|command| match &command.op {
            Op::Text { pos, text, .. } if text == word => Some(*pos + vec2(4.0, 4.0)),
            _ => None,
        });
        at.unwrap_or_else(|| panic!("no {word}"))
    };
    let click = Input { mouse_left: true, ..NONE };
    let at = word(&world, "TAG");
    points(&mut world, at);
    press(&mut world, click);
    assert_eq!(own(&world).phone.as_ref().map(|phone| phone.page), Some(Page::Tag));
    for (k, minutes) in ["2", "3", "5"].into_iter().enumerate() {
        let at = word(&world, minutes);
        points(&mut world, at);
        press(&mut world, click);
        assert_eq!(own(&world).phone.as_ref().map(|phone| phone.long), Some(k as u32));
    }
}

#[test]
fn one_who_has_it_out_stands_and_the_others_run_on() {
    let mut world = out();
    let from: Vec<Vec3> = (0..2).map(|k| world.seat(k).unwrap().runner.pos).collect();
    for _ in 0..60 {
        step(&mut world, UP, UP);
    }
    let went = |world: &World, k: usize| (world.seat(k).unwrap().runner.pos - from[k]).length();
    assert!(went(&world, 0) < 1.0 && went(&world, 1) > 20.0, "{} and {}", went(&world, 0), went(&world, 1));
    assert!(world.seat(1).unwrap().phone.is_none());
}

#[test]
fn every_button_puts_it_away_and_does_nothing_else() {
    for button in [acts(PHONE), Input { a: true, ..NONE }, Input { b: true, ..NONE }, acts(USE), acts(HOME)] {
        let mut world = out();
        step(&mut world, NONE, NONE);
        // Held on, it is still no jump.
        let mut events = Vec::new();
        for _ in 0..30 {
            events.extend(step(&mut world, button, NONE));
        }
        assert_eq!(events, [Event::PhoneAway { seat: 0 }]);
        assert!(own(&world).phone.is_none());
        // And one can move again.
        let from = own(&world).runner.pos;
        step(&mut world, NONE, NONE);
        for _ in 0..60 {
            step(&mut world, UP, NONE);
        }
        assert!((own(&world).runner.pos - from).length() > 20.0);
    }
}

#[test]
fn it_plays_on_with_the_phone_away_and_is_kept() {
    let mut world = out();
    press(&mut world, DOWN);
    press(&mut world, LEFT);
    let events = press(&mut world, acts(PHONE));
    assert_eq!(events, [Event::PhoneAway { seat: 0 }, Event::Tuned { seat: 0, station: 2 }]);
    let on = Radio { on: 2, loud: 6 };
    assert_eq!(own(&world).radio, on);
    assert!(engine::sound::sounding(&world, 0).iter().any(|voice| voice.name == STATIONS[1].sound));
    let save = world.save().unwrap();
    let again = World::load(2, Tuning::default(), &save).unwrap();
    assert_eq!((own(&again).radio, own(&again).phone.is_none()), (on, true));

    // A station there no longer is, and a level there is not.
    let mut kept: Kept = save.read().unwrap();
    kept.radio = KeptRadio { station: "polka".into(), loud: 200 };
    let again = World::load(2, Tuning::default(), &Save::of(&kept)).unwrap();
    assert_eq!(own(&again).radio, Radio { on: 0, loud: LOUDEST });
    again.check_invariants().unwrap();
}

/// Of a game before there was a radio.
#[test]
fn what_was_kept_without_a_radio_is_read() {
    #[derive(serde::Serialize)]
    struct Before {
        look: parkour::look::Look,
        learnt: Vec<String>,
    }
    let before = Before { look: parkour::look::FIRST[1], learnt: vec![] };
    let world = World::load(1, Tuning::default(), &Save::of(&before)).unwrap();
    assert_eq!(own(&world).radio, Radio::default());
}
