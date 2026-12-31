//! Home: the mirror and the computer, each by keys, by the mouse and by a gamepad, with friends
//! who run on meanwhile, what stays for next time, and the way home.

use engine::prelude::*;
use parkour::hints::Practice;
use parkour::home::{self, Thing, Used};
use parkour::look::{COLORS, FIRST, Look, Piece, Row, name};
use parkour::pose::Style;
use parkour::radio::KeptRadio;
use parkour::runner::Runner;
use parkour::{Event, HOME, PHONE, SEATS, SPRINT, Seat, Start, Tuning, USE, Welcome, World};

fn acts(act: Act) -> Input {
    Input { actions: act.bit(), ..Input::NONE }
}

fn step(world: &mut World, inputs: &[Input; SEATS]) -> Vec<Event> {
    let mut events = Vec::new();
    world.step_players(inputs, &mut events);
    world.check_invariants().unwrap();
    events
}

/// What seat `index` holds, and what all others do.
fn one(index: usize, input: Input, others: Input) -> [Input; SEATS] {
    std::array::from_fn(|seat| if seat == index { input } else { others })
}

/// Pressed by the first, and let go of, while the others hold what they hold.
fn press(world: &mut World, input: Input, others: Input) -> Vec<Event> {
    let mut events = step(world, &one(0, input, others));
    events.extend(step(world, &one(0, Input::NONE, others)));
    events
}

fn seat(world: &World, index: usize) -> &Seat {
    world.seat(index).unwrap()
}

fn stands(world: &mut World, index: usize, thing: Thing) {
    let (at, heading) = thing.stand();
    let own = world.seats[index].as_mut().unwrap();
    own.runner = Runner::new(at, heading);
    own.heading = heading;
}

/// With no computer open before those who come in, which `tests/newcomer.rs` is about.
fn no_welcome() -> Tuning {
    Tuning { welcome: Welcome::Never, ..Tuning::default() }
}

/// Four at home whom all see, the first at the mirror or the computer.
fn at(thing: Thing) -> World {
    let mut world = World::new(1, no_welcome());
    step(&mut world, &[Input { up: true, ..Input::NONE }; SEATS]);
    stands(&mut world, 0, thing);
    for _ in 0..4 {
        step(&mut world, &[Input::NONE; SEATS]);
    }
    world
}

const LEFT: Input = Input { left: true, ..Input::NONE };
const RIGHT: Input = Input { right: true, ..Input::NONE };
const DOWN: Input = Input { down: true, ..Input::NONE };
const UP: Input = Input { up: true, ..Input::NONE };
const A: Input = Input { a: true, ..Input::NONE };

/// Moves the mouse until the pointer of the first is at a place of the canvas.
fn points(world: &mut World, to: Vec2) {
    for _ in 0..400 {
        let from = seat(world, 0).menu.as_ref().unwrap().pointer.unwrap_or(vec2(320.0, 180.0));
        let off = to - from;
        if off.length() < 1.0 {
            return;
        }
        let count = |by: f32| if by.abs() < 0.5 { 0 } else { (by * 2.0).clamp(-90.0, 90.0) as i16 };
        step(world, &one(0, Input { look: (count(off.x), count(off.y)), ..Input::NONE }, Input::NONE));
    }
    panic!("the pointer does not get to {to:?}");
}

#[test]
fn everyone_starts_at_home_on_their_feet_and_finds_the_way_out() {
    assert_eq!(Tuning::default().start, Start::Home);
    let mut world = World::new(1, no_welcome());
    for index in 0..SEATS {
        assert!(home::inside(seat(&world, index).runner.pos));
    }
    // Straight on is out of the door.
    for _ in 0..90 {
        step(&mut world, &[Input { up: true, ..Input::NONE }; SEATS]);
    }
    for index in 0..SEATS {
        assert!(!home::inside(seat(&world, index).runner.pos), "player {index} is still in");
    }
}

#[test]
fn an_outfit_is_picked_with_keys_and_friends_see_it() {
    let mut world = at(Thing::Mirror);
    let was = seat(&world, 0).look;
    assert_eq!(press(&mut world, acts(USE), Input::NONE), [Event::Opened { seat: 0, first: true }]);
    press(&mut world, RIGHT, Input::NONE);
    assert_eq!(seat(&world, 0).look.top, was.top + 1);
    press(&mut world, LEFT, Input::NONE);
    assert_eq!(seat(&world, 0).look, was);
    // On to the color of the shoes, and a step on.
    let row = Row::ALL.iter().position(|row| *row == Row::Shoes).unwrap();
    for _ in 0..row {
        press(&mut world, DOWN, Input::NONE);
    }
    press(&mut world, RIGHT, Input::NONE);
    let now = seat(&world, 0).look;
    assert_ne!(now.shoes, was.shoes);
    let drawn = |world: &World| {
        let mut d = DrawList::new();
        world.draw_seat(1, &mut d);
        format!("{d:?}")
    };
    let before = drawn(&world);
    let shoe = name(Piece::Shoe, 0, usize::from(now.shoes));
    assert!(before.contains(shoe), "a friend does not see {shoe}");
    let events = press(&mut world, acts(USE), Input::NONE);
    assert_eq!(events, [Event::Dressed { seat: 0 }]);
    assert!(events.iter().all(World::saves) && seat(&world, 0).menu.is_none());
}

#[test]
fn how_one_runs_is_picked_at_the_mirror_and_seen_there_and_by_friends() {
    let mut world = at(Thing::Mirror);
    assert_eq!(seat(&world, 0).look.style(), Style::Athletic);
    press(&mut world, acts(USE), Input::NONE);
    let drawn = |world: &World, by: u32| {
        let mut d = DrawList::new();
        world.draw_seat(by, &mut d);
        d.commands().iter().filter(|one| format!("{one:?}").contains("\"runner\"")).map(|one| format!("{one:?}")).collect::<Vec<_>>()
    };
    // It is the last row. There they run on the spot, before their own eyes alone.
    press(&mut world, UP, Input::NONE);
    assert_eq!(Row::ALL[seat(&world, 0).menu.as_ref().unwrap().row as usize], Row::Run);
    for _ in 0..30 {
        step(&mut world, &one(0, Input::NONE, Input::NONE));
    }
    assert_eq!(seat(&world, 0).menu.as_ref().unwrap().pace, 1.0);
    let (own, stood) = (drawn(&world, 0), seat(&world, 0).gait.shown);
    press(&mut world, RIGHT, Input::NONE);
    assert_eq!((seat(&world, 0).look.style(), seat(&world, 0).chosen.style()), (Style::Light, Style::Light));
    assert_ne!(drawn(&world, 0), own);
    let hips = (seat(&world, 0).gait.shown.hips - stood.hips).length();
    assert!(hips < 0.1, "a friend sees them stand, and not go {hips}");
    assert_eq!(press(&mut world, acts(USE), Input::NONE), [Event::Dressed { seat: 0 }]);
    // Out of the door, and it is how they run in the state that every friend has.
    for _ in 0..40 {
        step(&mut world, &one(0, UP, Input::NONE));
    }
    assert_eq!((seat(&world, 0).gait.style, seat(&world, 1).gait.style), (Style::Light, Style::Athletic));
}

/// What v0.5 kept says nothing of how one runs.
#[test]
fn an_outfit_from_before_there_was_a_choice_of_runs_opens_with_the_first() {
    let text = r#"{"look":{"skin":4,"hair":1,"dye":0,"hat":2,"hat_color":4,"top":1,"top_color":9,"legs":0,"legs_color":10,"shoes":3},"learnt":["run"]}"#;
    let world = World::load(1, Tuning::default(), &serde_json::from_str(text).unwrap()).unwrap();
    let look = seat(&world, 0).chosen;
    assert_eq!((look.top_color, look.shoes, look.run, look.style()), (9, 3, 0, Style::Athletic));
    // And what is kept now has it.
    let own = Look { run: 1, ..look };
    let mut world = world;
    world.seats[0].as_mut().unwrap().chosen = own;
    let again = World::load(1, Tuning::default(), &world.save().unwrap()).unwrap();
    assert_eq!((seat(&again, 0).chosen, seat(&again, 0).look.style()), (own, Style::Light));
}

#[test]
fn an_outfit_is_picked_with_the_mouse() {
    let mut world = at(Thing::Mirror);
    press(&mut world, acts(USE), Input::NONE);
    let own = seat(&world, 0).look;
    // Along the colors of the legs.
    let click = Input { mouse_left: true, ..Input::NONE };
    let mut seen = Vec::new();
    for x in 0..12 {
        points(&mut world, vec2(91.0 + 15.6 * x as f32, 158.0));
        press(&mut world, click, Input::NONE);
        seen.push(seat(&world, 0).look.legs_color);
    }
    assert_eq!(seen, (0..COLORS.len() as u8).collect::<Vec<_>>());
    assert_eq!(seat(&world, 0).look.top, own.top);
}

#[test]
fn no_two_friends_have_a_top_of_one_color() {
    let mut world = at(Thing::Mirror);
    press(&mut world, acts(USE), Input::NONE);
    press(&mut world, DOWN, Input::NONE);
    let theirs: Vec<u8> = (1..SEATS).map(|index| seat(&world, index).look.top_color).collect();
    for _ in 0..COLORS.len() * 2 {
        press(&mut world, RIGHT, Input::NONE);
        assert!(!theirs.contains(&seat(&world, 0).look.top_color));
    }
    // One who comes in what a friend has on is given another color, and the friend keeps theirs.
    let mut world = World::new(1, Tuning::default());
    for index in 0..SEATS {
        world.seats[index].as_mut().unwrap().look = FIRST[0];
    }
    step(&mut world, &[Input { up: true, ..Input::NONE }; SEATS]);
    assert_eq!(seat(&world, 0).look, FIRST[0]);
}

#[test]
fn one_in_a_menu_stands_and_the_others_run_on() {
    for thing in Thing::ALL {
        let mut world = at(thing);
        let on = Input { up: true, actions: SPRINT.bit(), ..Input::NONE };
        let from: Vec<Vec3> = (0..SEATS).map(|index| seat(&world, index).runner.pos).collect();
        press(&mut world, acts(USE), on);
        for _ in 0..30 {
            press(&mut world, DOWN, on);
        }
        assert!((seat(&world, 0).runner.pos - from[0]).length() < 0.5);
        for (index, from) in from.iter().enumerate().skip(1) {
            assert!((seat(&world, index).runner.pos - *from).length() > 30.0);
        }
    }
}

/// The launcher's time played stands still for one in a menu, and for them alone.
#[test]
fn a_menu_is_no_time_played_and_the_others_play_on() {
    let plays = |world: &World| -> Vec<u32> { (0..SEATS as u32).filter(|seat| world.in_play(*seat)).collect() };
    let all: Vec<u32> = (0..SEATS as u32).collect();
    let b = Input { b: true, ..Input::NONE };
    for thing in Thing::ALL {
        let mut world = at(thing);
        assert_eq!(plays(&world), all);
        press(&mut world, acts(USE), UP);
        assert_eq!((seat(&world, 0).menu.as_ref().unwrap().thing, plays(&world)), (thing, all[1..].to_vec()));
        press(&mut world, b, UP);
        assert_eq!(plays(&world), all);
        // The phone is play.
        press(&mut world, acts(PHONE), UP);
        assert!(seat(&world, 0).phone.is_some());
        assert_eq!(plays(&world), all);
    }
    // To a training place, which is play.
    let mut world = at(Thing::Computer);
    press(&mut world, acts(USE), Input::NONE);
    press(&mut world, A, Input::NONE);
    assert_eq!((seat(&world, 0).drill(), plays(&world)), (Some(0), all.clone()));

    // One who is new, whom the computer is open before, and one who comes in later.
    let mut world = World::new(1, Tuning::default());
    let with = |input: Input| one(1, Input::AWAY, input);
    step(&mut world, &with(Input::NONE));
    assert!(world.in_play(0) && !world.in_play(1), "no one is in the second's place");
    for _ in 0..60 {
        step(&mut world, &with(Input::NONE));
    }
    assert!(seat(&world, 0).menu.as_ref().unwrap().greets && plays(&world).is_empty());
    step(&mut world, &with(b));
    step(&mut world, &[Input::NONE; SEATS]);
    assert_eq!(plays(&world), all);
}

#[test]
fn what_closes_a_menu_is_no_move() {
    // A press of jump goes to a training place, and is held on.
    let mut world = at(Thing::Computer);
    press(&mut world, acts(USE), Input::NONE);
    let mut jumped = false;
    for _ in 0..40 {
        jumped |= step(&mut world, &one(0, A, Input::NONE)).iter().any(|event| matches!(event, Event::Jumped { .. }));
    }
    assert_eq!((seat(&world, 0).drill(), jumped), (Some(0), false));
    step(&mut world, &[Input::NONE; SEATS]);
    let events = step(&mut world, &one(0, A, Input::NONE));
    assert!(matches!(events[..], [Event::Practised { seat: 0, .. }, Event::Jumped { seat: 0, .. }]), "{events:?}");
}

#[test]
fn a_training_place_is_picked_with_the_mouse_and_a_friend_may_come_too() {
    let mut world = at(Thing::Computer);
    press(&mut world, acts(USE), Input::NONE);
    // The fifth of the list, then the button.
    points(&mut world, vec2(120.0, 147.0));
    press(&mut world, Input { mouse_left: true, ..Input::NONE }, Input::NONE);
    assert_eq!(seat(&world, 0).menu.as_ref().unwrap().row, 4);
    points(&mut world, vec2(440.0, 283.0));
    let events = press(&mut world, Input { mouse_left: true, ..Input::NONE }, Input::NONE);
    assert_eq!(events, [Event::WentTo { seat: 0, drill: 4 }]);
    // The second goes there as well, and both are drawn in it.
    let held = |input: Input| one(1, input, Input::NONE);
    stands(&mut world, 1, Thing::Computer);
    step(&mut world, &held(Input::NONE));
    for input in [acts(USE), DOWN, DOWN, DOWN, DOWN, A] {
        step(&mut world, &held(input));
        step(&mut world, &held(Input::NONE));
    }
    assert_eq!((seat(&world, 0).drill(), seat(&world, 1).drill()), (Some(4), Some(4)));
    let sees = |by: u32, whom: usize| {
        let mut d = DrawList::new();
        world.draw_seat(by, &mut d);
        let look = seat(&world, whom).look;
        format!("{d:?}").contains(name(Piece::Chest, usize::from(look.top), usize::from(look.top_color)))
    };
    assert!(sees(0, 1) && sees(1, 0) && !sees(0, 2) && !sees(0, 3));
    assert!(sees(2, 3) && !sees(2, 1));
}

#[test]
fn home_takes_two_presses_out_in_the_town() {
    let mut world = World::new(1, Tuning { start: Start::Park, ..Tuning::default() });
    step(&mut world, &[Input::NONE; SEATS]);
    assert_eq!(press(&mut world, acts(HOME), Input::NONE), []);
    assert!(!home::inside(seat(&world, 0).runner.pos));
    assert_eq!(press(&mut world, acts(HOME), Input::NONE), [Event::WentHome { seat: 0 }]);
    assert!(home::inside(seat(&world, 0).runner.pos));
    // And at home it does nothing.
    assert_eq!(press(&mut world, acts(HOME), Input::NONE), []);
    assert_eq!(press(&mut world, acts(HOME), Input::NONE), []);
}

#[test]
fn what_one_has_on_and_has_learnt_is_there_next_time() {
    let mut world = World::new(1, Tuning::default());
    let look = Look { top: 3, top_color: 9, hat: 2, run: 1, ..FIRST[2] };
    let own = world.seats[0].as_mut().unwrap();
    (own.look, own.chosen, own.dressed, own.learnt) = (look, look, true, 0b101);
    let save = world.save().unwrap();
    let again = World::load(2, Tuning::default(), &save).unwrap();
    assert_eq!((seat(&again, 0).look, seat(&again, 0).learnt), (look, 0b101));
    // One from a later game that has more to wear is not refused, and has nothing on that there is not.
    let mut kept: parkour::Kept = save.read().unwrap();
    (kept.look.top, kept.look.skin) = (200, 200);
    kept.learnt.push("drill_of_tomorrow".into());
    let again = World::load(2, Tuning::default(), &Save::of(&kept)).unwrap();
    assert!(seat(&again, 0).look.is_whole());
    again.check_invariants().unwrap();
}

/// Two devices of one player's: the look of the last to change it, and what was learnt on either.
#[test]
fn what_was_learnt_on_two_devices_is_all_kept() {
    let kept = |top_color, learnt| Save::of(&parkour::Kept { look: Look { top_color, ..FIRST[1] }, learnt: parkour::drill::names(learnt), radio: KeptRadio::default(), used: Used::default(), dressed: true, met: true, practice: Practice::default() });
    assert_eq!(World::own_of_two(&kept(5, 0b0100), &kept(7, 0b0011)), kept(5, 0b0111));
}

/// A friend's client may send anything as what they kept.
#[test]
fn what_a_friend_brings_is_held_to_what_there_is() {
    let mut world = World::new(1, Tuning::default());
    step(&mut world, &[Input { up: true, ..Input::NONE }; SEATS]);
    let before = seat(&world, 1).look;
    let mut brings = |text: &str| {
        for own in own_parts(&serde_json::from_str::<Save>(text).unwrap()) {
            let input = Input { own: Some(own), ..Input::NONE };
            step(&mut world, &one(1, input, Input::NONE));
        }
        (seat(&world, 1).look, seat(&world, 1).learnt)
    };
    for text in ["7", "{}", r#"{"look":"a crown"}"#, "[[[[1]]]]"] {
        assert_eq!(brings(text), (before, 0), "{text}");
    }
    let (look, learnt) = brings(
        r#"{"look":{"skin":255,"hair":255,"dye":255,"hat":255,"hat_color":255,"top":255,"top_color":0,"legs":255,"legs_color":255,"shoes":255},"learnt":["no such place"]}"#,
    );
    assert!(look.is_whole() && learnt == 0);
}

#[test]
fn all_there_is_to_wear_is_in_the_assets_and_is_drawn() {
    let assets = engine::assets::Assets::of::<World>().unwrap();
    let mut world = World::new(1, Tuning::default());
    for row in Row::ALL {
        for other in Row::ALL {
            for which in 0..row.count() {
                let look = &mut world.seats[0].as_mut().unwrap().look;
                *look = FIRST[which % SEATS];
                look.set(other, which % other.count());
                look.set(row, which);
                assert!(look.is_whole());
                let mut d = DrawList::new();
                world.draw_seat(0, &mut d);
                d.check_names(assets).unwrap_or_else(|why| panic!("{look:?}: {why}", look = world.seat(0).unwrap().look));
            }
        }
    }
}
