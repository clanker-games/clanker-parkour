//! One who plays on a touch screen: the phone by its button, its pages by taps and by a finger that
//! goes along, a thumb that is still on the stick, the menus at home by taps, what is said to one
//! who has no keys, and that none of it is there for who has.
//!
//! What a finger is here is what the engine's window makes of one (its A182): its place with the
//! left mouse button, and the button of an action with a place at the side of the picture.

use engine::prelude::*;
use parkour::home::{Thing, place};
use parkour::phone::Page;
use parkour::radio::LOUDEST;
use parkour::runner::Runner;
use parkour::{Event, PHONE, SEATS, Seat, Start, Tuning, World};

const NONE: Input = Input::NONE;
const UP: Input = Input { up: true, ..NONE };
/// The phone's button, whose place is at the edge of the picture.
const BUTTON: Input = Input { actions: PHONE.bit(), pointer: Some((0, 98)), ..NONE };

fn finger(at: Vec2) -> Input {
    Input { mouse_left: true, pointer: Some((at.x as i32, at.y as i32)), ..NONE }
}

fn both(one: Input, other: Input) -> Input {
    Input { up: one.up || other.up, ..other }
}

fn holds(world: &mut World, input: Input, steps: usize) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..steps {
        world.step_players(&std::array::from_fn::<_, SEATS, _>(|seat| if seat == 0 { input } else { NONE }), &mut events);
        world.check_invariants().unwrap();
    }
    events.retain(|event| !matches!(event, Event::Stepped { .. }));
    events
}

/// A finger that comes down somewhere and lifts, `with` something held by another.
fn taps_with(world: &mut World, at: Vec2, with: Input) -> Vec<Event> {
    let mut events = holds(world, both(with, finger(at)), 4);
    events.extend(holds(world, with, 1));
    events
}

fn taps(world: &mut World, at: Vec2) -> Vec<Event> {
    taps_with(world, at, NONE)
}

/// A finger that goes from one place to another in some steps, stays there and lifts.
fn drags(world: &mut World, from: Vec2, to: Vec2) {
    for k in 0..=10 {
        holds(world, finger(from + (to - from) * (k as f32 / 10.0)), 1);
    }
    holds(world, finger(to), 12);
    holds(world, NONE, 30);
}

fn own(world: &World) -> &Seat {
    world.seat(0).unwrap()
}

fn page(world: &World) -> Option<Page> {
    own(world).phone.as_ref().map(|phone| phone.page)
}

fn list(world: &World) -> DrawList {
    let mut d = DrawList::new();
    world.draw_seat(0, &mut d);
    d
}

/// The boxes that are drawn with a tag, in the order they are drawn.
fn boxes(world: &World, tag: &str, id: u32) -> Vec<Rect> {
    let is = |its: Option<Tag>| its.is_some_and(|its| its.kind == tag && its.id == id);
    list(world).commands().iter().filter(|command| is(command.tag)).filter_map(|command| if let Op::Rect { rect, .. } = command.op { Some(rect) } else { None }).collect()
}

/// The middle of the words that are drawn as they are, or none.
fn word(world: &World, word: &str) -> Option<Vec2> {
    list(world).commands().iter().find_map(|command| match &command.op {
        Op::Text { pos, text, scale, .. } if text == word => Some(*pos + vec2(4.0 * (text.len() as u32 * scale) as f32, 4.0 * *scale as f32)),
        _ => None,
    })
}

fn taps_on(world: &mut World, text: &str) -> Vec<Event> {
    let at = word(world, text).unwrap_or_else(|| panic!("no {text}"));
    taps(world, at)
}

fn street() -> World {
    let mut world = World::new(1, Tuning { start: Start::Street, ..Tuning::default() });
    holds(&mut world, NONE, 4);
    world
}

/// With the phone of the first out and up, by its button.
fn out() -> World {
    let mut world = street();
    assert_eq!(holds(&mut world, BUTTON, 5), [Event::PhoneOut { seat: 0 }]);
    holds(&mut world, NONE, 15);
    assert_eq!(page(&world), Some(Page::Radio));
    world
}

fn on(page: &str) -> World {
    let mut world = out();
    taps_on(&mut world, page);
    world
}

#[test]
fn its_button_brings_it_out_and_the_button_the_cross_b_and_a_tap_beside_it_put_it_away() {
    let away = |world: &mut World, events: Vec<Event>| {
        assert_eq!(events, [Event::PhoneAway { seat: 0 }]);
        assert!(own(world).phone.is_none());
        // What put it away is no jump and no way to go.
        let at = own(world).runner.pos;
        assert_eq!(holds(world, NONE, 20), []);
        assert!((own(world).runner.pos - at).length() < 0.5);
    };
    let mut world = out();
    let events = holds(&mut world, BUTTON, 30);
    away(&mut world, events);
    let mut world = out();
    let events = holds(&mut world, Input { b: true, ..NONE }, 30);
    away(&mut world, events);
    // Beside it, at a side and in the bars, whose taps are at the picture's edge.
    for at in [vec2(60.0, 120.0), vec2(600.0, 300.0), vec2(0.0, 200.0), vec2(639.0, 10.0)] {
        let mut world = out();
        let events = taps(&mut world, at);
        away(&mut world, events);
    }
    // The cross is the last thing at the top, right of the pages.
    let mut world = out();
    let tag = word(&world, "TAG").unwrap();
    let events = taps(&mut world, tag + vec2(82.0, 0.0));
    away(&mut world, events);
    // Between two things, or just beside the phone, is no way out.
    let mut world = on("RACES");
    for at in [vec2(320.0, 330.0), vec2(150.0, 200.0), vec2(490.0, 200.0)] {
        assert_eq!(taps(&mut world, at), [], "{at:?}");
        assert_eq!(page(&world), Some(Page::Races));
    }
}

#[test]
fn a_tap_picks_a_station_and_a_finger_along_the_bar_how_loud_it_is() {
    let mut world = out();
    for on in [6u32, 1, 0, 3] {
        let row = boxes(&world, "station", on)[0];
        // The whole row is the station, to both ends.
        let x = if on % 2 == 0 { row.x + 4.0 } else { row.x + row.w - 4.0 };
        let events = taps(&mut world, vec2(x, row.center().y));
        assert_eq!(events, [Event::Dialed { seat: 0, station: on }]);
        assert_eq!(u32::from(own(&world).radio.on), on);
    }
    let bar = |world: &World, k: u32| boxes(world, "volume", k)[0].center();
    let (low, high) = (bar(&world, 1), bar(&world, u32::from(LOUDEST) - 1));
    taps(&mut world, low);
    assert!((1..=2).contains(&own(&world).radio.loud), "{:?}", own(&world).radio);
    // Along it and out of it at the end, over a station too: it is still the bar's.
    drags(&mut world, low, high + vec2(40.0, -60.0));
    assert_eq!((own(&world).radio.loud, own(&world).radio.on), (LOUDEST, 3));
    drags(&mut world, high, low - vec2(60.0, 0.0));
    assert_eq!(own(&world).radio.loud, 0);
    assert_eq!(page(&world), Some(Page::Radio));
}

#[test]
fn every_race_is_got_to_by_a_finger_and_a_tap_on_it_only_chooses_it() {
    let mut world = on("RACES");
    let count = world.races.all().len();
    assert!(count >= 22);
    for to in (0..count as u32).chain([0]) {
        // The list goes along until the row is on it.
        for _ in 0..12 {
            let rows = boxes(&world, "race_row", to);
            if rows.first().is_some_and(|row| (56.0..214.0).contains(&row.y)) {
                break;
            }
            let down = own(&world).phone.as_ref().unwrap().slid < 38.0 * to as f32 - 80.0;
            let (from, by) = (vec2(300.0, 150.0), vec2(0.0, if down { -76.0 } else { 76.0 }));
            let was = own(&world).phone.as_ref().unwrap().row;
            drags(&mut world, from, from + by);
            // And it chooses nothing.
            assert_eq!(own(&world).phone.as_ref().unwrap().row, was);
        }
        let row = boxes(&world, "race_row", to)[0];
        taps(&mut world, row.center());
        assert_eq!(own(&world).phone.as_ref().map(|phone| phone.row), Some(to));
        // It stays where it is under the finger, and once more is no more.
        assert_eq!(boxes(&world, "race_row", to)[0], row);
        taps(&mut world, row.center());
        assert_eq!(page(&world), Some(Page::Races));
        let title = world.races.title(world.races.all()[to as usize]);
        assert!(word(&world, &format!("{} of {count}: {title}", to + 1)).is_some());
    }
}

#[test]
fn a_list_that_is_let_go_of_goes_on_and_a_finger_stops_it_and_chooses_nothing() {
    let mut world = on("RACES");
    let slid = |world: &World| own(world).phone.as_ref().unwrap().slid;
    for k in 0..6 {
        holds(&mut world, finger(vec2(300.0, 220.0 - 22.0 * k as f32)), 1);
    }
    holds(&mut world, NONE, 2);
    let from = slid(&world);
    holds(&mut world, NONE, 6);
    assert!(slid(&world) > from + 30.0, "{from} to {}", slid(&world));
    taps(&mut world, vec2(300.0, 150.0));
    let there = slid(&world);
    holds(&mut world, NONE, 20);
    assert_eq!((slid(&world), own(&world).phone.as_ref().unwrap().row), (there, 0));
    // It stops at both of its ends.
    for (by, over) in [(60.0, false), (-60.0, true)] {
        for _ in 0..12 {
            for k in 0..3 {
                holds(&mut world, finger(vec2(300.0, 150.0 + by * k as f32 / 2.0)), 1);
            }
            holds(&mut world, NONE, 1);
        }
        holds(&mut world, NONE, 120);
        let last = 38.0 * world.races.all().len() as f32 - 3.0 - 203.0;
        assert_eq!(slid(&world), if over { last } else { 0.0 });
    }
}

#[test]
fn go_there_is_on_the_mark_and_one_runs_with_the_stick_alone() {
    let mut world = on("RACES");
    let second = boxes(&world, "race_row", 1)[0].center();
    taps(&mut world, second);
    let events = taps_on(&mut world, "Go there");
    assert_eq!(events, [Event::PhoneAway { seat: 0 }, Event::OnTheMark { seat: 0 }]);
    let race = world.races.all()[1];
    assert_eq!(own(&world).racing.as_ref().and_then(|racing| racing.course), Some(race));
    holds(&mut world, UP, 30);
    assert!(own(&world).racing.as_ref().is_some_and(|racing| racing.since.is_some()));
    // In the middle of it a tap on the picture is nothing.
    let was = own(&world).heading;
    let events = taps_with(&mut world, vec2(320.0, 180.0), UP);
    assert_eq!((events, own(&world).heading, page(&world)), (vec![], was, None));
}

#[test]
fn directions_lead_there_and_the_phone_comes_out_on_them_to_take_them_up() {
    let mut world = on("RACES");
    let row = boxes(&world, "race_row", 3)[0].center();
    taps(&mut world, row);
    taps_on(&mut world, "Directions");
    let to = world.races.all()[3];
    assert!(own(&world).is_led_to(to) && page(&world).is_none());
    // What is said of it names no key.
    assert!(word(&world, "The phone button to turn them off").is_some());
    holds(&mut world, BUTTON, 3);
    holds(&mut world, NONE, 15);
    assert_eq!(page(&world), Some(Page::Races));
    assert!(boxes(&world, "race_row", 3)[0].y > 50.0);
    taps_on(&mut world, "Dots off");
    assert!(own(&world).guide.is_none() && page(&world).is_none());
}

#[test]
fn a_thumb_that_stays_on_the_stick_chooses_nothing_and_another_finger_taps_as_ever() {
    let mut world = street();
    holds(&mut world, UP, 30);
    let events = holds(&mut world, both(UP, BUTTON), 4);
    assert_eq!(events, [Event::PhoneOut { seat: 0 }]);
    // Long enough for a way that is held to go on by itself.
    let radio = own(&world).radio;
    assert_eq!(holds(&mut world, UP, 90), []);
    assert_eq!(own(&world).radio, radio);
    let at = word(&world, "RACES").unwrap();
    taps_with(&mut world, at, UP);
    assert_eq!(page(&world), Some(Page::Races));
    let third = boxes(&world, "race_row", 2)[0].center();
    taps_with(&mut world, third, UP);
    let row = |world: &World| own(world).phone.as_ref().unwrap().row;
    holds(&mut world, UP, 60);
    assert_eq!(row(&world), 2);
    // Let go of and pressed again it goes up the list, which shows where.
    holds(&mut world, NONE, 2);
    holds(&mut world, UP, 1);
    assert_eq!(row(&world), 1);
    // Down past what is shown, too.
    for _ in 0..12 {
        holds(&mut world, Input { down: true, ..NONE }, 1);
        holds(&mut world, NONE, 1);
    }
    let at = boxes(&world, "race_row", 13)[0];
    assert!(row(&world) == 13 && at.y >= 51.0 && at.y + at.h <= 254.0, "{at:?}");
}

#[test]
fn tag_is_started_joined_and_left_by_taps() {
    let mut world = World::new(1, Tuning { start: Start::Street, ..Tuning::default() });
    // Two who are here.
    for steps in [20, 4] {
        for _ in 0..steps {
            let inputs: [Input; SEATS] = std::array::from_fn(|seat| if seat < 2 && steps == 20 { UP } else { NONE });
            world.step_players(&inputs, &mut Vec::new());
        }
    }
    holds(&mut world, BUTTON, 3);
    holds(&mut world, NONE, 15);
    taps_on(&mut world, "TAG");
    taps_on(&mut world, "5");
    assert_eq!(own(&world).phone.as_ref().map(|phone| phone.long), Some(2));
    taps_on(&mut world, "START");
    let round = world.tag.as_ref().unwrap();
    assert!(round.on() && round.plays(0) && round.plays(1) && round.long() == 2);
    assert!(page(&world).is_none());
    // It comes out on tag now, and to leave is asked for twice.
    holds(&mut world, BUTTON, 3);
    holds(&mut world, NONE, 15);
    assert_eq!(page(&world), Some(Page::Tag));
    taps_on(&mut world, "LEAVE");
    assert!(world.tag.as_ref().unwrap().plays(0));
    taps_on(&mut world, "AGAIN TO LEAVE");
    assert!(world.tag.as_ref().is_none_or(|round| !round.plays(0) || !round.on()));
}

#[test]
fn one_who_is_new_plays_or_trains_by_a_tap() {
    let comes_in = || {
        let mut world = World::new(1, Tuning::default());
        holds(&mut world, NONE, 60);
        assert!(own(&world).menu.as_ref().is_some_and(|menu| menu.greets));
        world
    };
    let mut world = comes_in();
    let events = taps_on(&mut world, "JUST PLAY");
    assert_eq!(events, [Event::Welcomed { seat: 0 }]);
    assert!(own(&world).menu.is_none() && own(&world).run.is_none());
    let mut world = comes_in();
    taps_on(&mut world, "Climbing");
    assert_eq!(own(&world).menu.as_ref().map(|menu| menu.row), Some(2));
    // The finger is gone, and leaves no pointer.
    assert_eq!(own(&world).menu.as_ref().map(|menu| menu.pointer), Some(None));
    taps_on(&mut world, "START TRAINING");
    assert_eq!(own(&world).drill(), Some(2));
    // A race on the phone is a way out of there, where no button goes home.
    holds(&mut world, BUTTON, 3);
    holds(&mut world, NONE, 15);
    taps_on(&mut world, "RACES");
    taps_on(&mut world, "Go there");
    assert_eq!(own(&world).drill(), None);
}

#[test]
fn the_mirror_is_worked_by_taps_once_it_is_open() {
    let mut world = World::new(1, Tuning { welcome: parkour::Welcome::Never, ..Tuning::default() });
    let (at, heading) = Thing::Mirror.stand();
    let seat = world.seats[0].as_mut().unwrap();
    (seat.runner, seat.heading) = (Runner::new(at, heading), heading);
    assert!(place(vec3(0.0, 0.0, 0.0)).is_finite());
    holds(&mut world, NONE, 10);
    // No button of a touch screen opens it: a key does here.
    holds(&mut world, NONE.holding(parkour::USE), 1);
    holds(&mut world, NONE, 5);
    let was = own(&world).look;
    let swatch = boxes(&world, "swatch", 4)[0].center();
    taps(&mut world, swatch);
    assert_ne!(own(&world).look, was);
    assert!(own(&world).touches);
    holds(&mut world, Input { b: true, ..NONE }, 1);
    assert!(own(&world).menu.is_none());
}

#[test]
fn who_plays_by_touch_is_told_of_no_key_and_who_has_keys_has_the_phone_as_it_was() {
    let marks = |world: &World| {
        let said = |command: &Command| if let Op::Text { text, .. } = &command.op { Some(text.clone()) } else { None };
        let all: Vec<String> = list(world).commands().iter().filter_map(said).collect();
        World::ACTIONS.iter().filter(|action| all.iter().any(|text| text.contains(&action.mark()))).count()
    };
    let mut world = street();
    assert!(marks(&world) > 2);
    holds(&mut world, BUTTON, 3);
    holds(&mut world, NONE, 15);
    assert_eq!(marks(&world), 0);
    holds(&mut world, BUTTON, 3);
    holds(&mut world, NONE, 30);
    assert_eq!(marks(&world), 0);
    // At a flag, on its mark and in the race.
    holds(&mut world, BUTTON, 3);
    holds(&mut world, NONE, 15);
    taps_on(&mut world, "RACES");
    taps_on(&mut world, "Go there");
    holds(&mut world, NONE, 30);
    assert_eq!(marks(&world), 0);
    holds(&mut world, UP, 60);
    assert_eq!(marks(&world), 0);

    // A key, or the mouse, and it is the phone at the side, with what the keys do.
    let small = |world: &World| boxes(world, "station", 1)[0].x > 440.0;
    let mut world = out();
    assert!(!small(&world));
    holds(&mut world, Input { look: (3, 0), ..NONE }, 1);
    assert!(small(&world) && marks(&world) > 0);
    let mut world = street();
    holds(&mut world, NONE.holding(PHONE), 1);
    holds(&mut world, NONE, 15);
    assert!(small(&world) && !own(&world).touches);
}

#[test]
fn a_finger_in_the_middle_of_the_list_is_in_a_copy_of_the_state() {
    let mut world = on("RACES");
    for k in 0..4 {
        holds(&mut world, finger(vec2(300.0, 200.0 - 20.0 * k as f32)), 1);
    }
    let text = serde_json::to_string(&world).unwrap();
    let mut again: World = serde_json::from_str(&text).unwrap();
    assert_eq!(again, world);
    for world in [&mut world, &mut again] {
        holds(world, finger(vec2(300.0, 100.0)), 2);
        holds(world, NONE, 40);
    }
    assert_eq!(again, world);
}
