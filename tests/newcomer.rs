//! One who has never played: the computer that is open as they come in, how it is closed, the
//! signs over what they have not used yet, what of it is kept, and that no one who has played
//! before meets any of it, however late what they kept comes in.

use engine::prelude::*;
use net::{DirectRelay, PacketHub, Rollback, RollbackLink};
use parkour::hints::Practice;
use parkour::home::{self, Thing, Used, place};
use parkour::look::{FIRST, Look};
use parkour::radio::KeptRadio;
use parkour::runner::Runner;
use parkour::{DROP, Event, HOME, Kept, PHONE, SEATS, SPRINT, Seat, Start, Tuning, USE, Welcome, World};

const A: Input = Input { a: true, ..Input::NONE };
const B: Input = Input { b: true, ..Input::NONE };
const UP: Input = Input { up: true, ..Input::NONE };
const DOWN: Input = Input { down: true, ..Input::NONE };
const RIGHT: Input = Input { right: true, ..Input::NONE };
const CLICK: Input = Input { mouse_left: true, ..Input::NONE };

fn acts(act: Act) -> Input {
    Input { actions: act.bit(), ..Input::NONE }
}

/// Steps in which the first holds `input` and no one else a thing, and what came of them for the
/// first.
fn holds(world: &mut World, input: Input, steps: usize) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..steps {
        let from = events.len();
        world.step_players(&std::array::from_fn::<_, SEATS, _>(|seat| if seat == 0 { input } else { Input::NONE }), &mut events);
        world.check_invariants().unwrap();
        check_saves(world, &events[from..]).unwrap();
    }
    events.retain(|event| !matches!(event, Event::Stepped { .. } | Event::Opened { seat: 1.., .. }));
    events
}

fn press(world: &mut World, input: Input) -> Vec<Event> {
    let mut events = holds(world, input, 1);
    events.extend(holds(world, Input::NONE, 1));
    events
}

fn own(world: &World) -> &Seat {
    world.seat(0).unwrap()
}

/// Whether the computer is open before them as it is for one who is new.
fn is_greeted(seat: &Seat) -> bool {
    seat.menu.as_ref().is_some_and(|menu| menu.greets && menu.thing == Thing::Computer)
}

fn comes_in() -> World {
    World::new(1, Tuning::default())
}

/// One who is new, with the computer open and read.
fn reads() -> World {
    let mut world = comes_in();
    holds(&mut world, Input::NONE, 60);
    assert!(is_greeted(own(&world)));
    world
}

/// Where the sign over a thing is on the canvas, if there is one.
fn sign(world: &World, thing: Thing) -> Option<Rect> {
    let mut d = DrawList::new();
    world.draw_seat(0, &mut d);
    d.commands().iter().find_map(|command| match command.op {
        Op::Rect { rect, .. } if command.tag.is_some_and(|tag| tag.kind == "sign" && tag.id == thing as u32) => Some(rect),
        _ => None,
    })
}

fn words(world: &World) -> String {
    let mut d = DrawList::new();
    world.draw_seat(0, &mut d);
    format!("{d:?}")
}

fn stands(world: &mut World, at: Vec3, heading: f32) {
    let own = world.seats[0].as_mut().unwrap();
    own.runner = Runner::new(at, heading);
    own.heading = heading;
    holds(world, Input::NONE, 4);
}

fn again(world: &World) -> World {
    let mut world = World::load(2, Tuning::default(), &world.save().unwrap()).unwrap();
    holds(&mut world, Input::NONE, 90);
    world
}

#[test]
fn the_computer_is_open_the_first_time_with_the_first_place_picked_and_one_press_goes_there() {
    let mut world = comes_in();
    assert_eq!(holds(&mut world, Input::NONE, 60), [Event::Opened { seat: 0, first: false }]);
    let menu = own(&world).menu.clone().unwrap();
    assert!(menu.greets && menu.row == 0 && menu.thing == Thing::Computer);
    let said = words(&world);
    assert!(said.contains("START TRAINING") && said.contains("JUST PLAY"));
    assert_eq!(press(&mut world, A), [Event::WentTo { seat: 0, drill: 0 }, Event::Welcomed { seat: 0 }]);
    assert!(own(&world).menu.is_none());
    // Home again, the computer is there to be opened, and is as it is for anyone.
    press(&mut world, acts(HOME));
    holds(&mut world, Input::NONE, 60);
    assert!(own(&world).menu.is_none());
    assert_eq!(press(&mut world, acts(USE)), [Event::Opened { seat: 0, first: false }]);
    assert!(!own(&world).menu.as_ref().unwrap().greets);
}

#[test]
fn just_play_closes_it_by_any_way_out_and_it_does_not_come_again() {
    let ways: [&[Input]; 6] = [&[B], &[acts(USE)], &[acts(DROP)], &[acts(HOME)], &[UP, A], &[DOWN; 12]];
    for way in ways {
        let mut world = reads();
        let mut events = Vec::new();
        for input in way {
            events.extend(press(&mut world, *input));
        }
        if way.len() == 12 {
            // Down the whole list to it, and Enter.
            events.extend(press(&mut world, Input { start: true, ..Input::NONE }));
        }
        assert_eq!(events, [Event::Welcomed { seat: 0 }], "{way:?}");
        assert!(own(&world).menu.is_none() && own(&world).run.is_none() && home::inside(own(&world).runner.pos));
        // They can walk at once, now and next time.
        for mut world in [again(&world), world] {
            assert!(own(&world).menu.is_none());
            holds(&mut world, UP, 90);
            assert!(!home::inside(own(&world).runner.pos));
        }
    }
}

#[test]
fn it_is_chosen_with_the_mouse_too() {
    let points = |world: &mut World, to: Vec2| {
        for _ in 0..200 {
            let off = to - own(world).menu.as_ref().unwrap().pointer.unwrap_or(vec2(320.0, 180.0));
            let count = |by: f32| if by.abs() < 0.5 { 0 } else { (by * 2.0).clamp(-90.0, 90.0) as i16 };
            holds(world, Input { look: (count(off.x), count(off.y)), ..Input::NONE }, 1);
        }
    };
    for (at, chose) in [
        (vec2(440.0, 283.0), vec![Event::Welcomed { seat: 0 }]),
        (vec2(440.0, 245.0), vec![Event::WentTo { seat: 0, drill: 0 }, Event::Welcomed { seat: 0 }]),
    ] {
        let mut world = reads();
        points(&mut world, at);
        assert_eq!(press(&mut world, CLICK), chose);
        // With the other of the two picked by keys, the one that is clicked is what is done.
        let mut world = reads();
        press(&mut world, UP);
        points(&mut world, at);
        assert_eq!(press(&mut world, CLICK), chose);
    }
}

/// Who runs, jumps or clicks as they come in has not chosen a thing.
#[test]
fn what_is_held_as_it_opens_chooses_nothing_until_it_is_let_go_of() {
    let runs = Input { up: true, actions: SPRINT.bit(), ..Input::NONE };
    for held in [A, B, UP, DOWN, RIGHT, CLICK, runs, acts(USE), acts(HOME), acts(DROP)] {
        let mut world = comes_in();
        holds(&mut world, held, 200);
        let menu = own(&world).menu.clone().unwrap_or_else(|| panic!("{held:?} closed it"));
        assert!(menu.greets && menu.row == 0, "{held:?} went to row {}", menu.row);
        holds(&mut world, Input::NONE, 1);
        assert_eq!(press(&mut world, B), [Event::Welcomed { seat: 0 }]);
    }
    // And one press after another as it opens does nothing while it cannot have been read.
    let mut world = comes_in();
    holds(&mut world, Input::NONE, 28);
    for _ in 0..6 {
        press(&mut world, A);
    }
    assert!(is_greeted(own(&world)));
}

#[test]
fn it_waits_for_the_phone_and_is_not_for_one_who_starts_elsewhere() {
    let mut world = comes_in();
    press(&mut world, acts(PHONE));
    holds(&mut world, Input::NONE, 60);
    assert!(own(&world).phone.is_some() && own(&world).menu.is_none());
    press(&mut world, acts(PHONE));
    holds(&mut world, Input::NONE, 40);
    assert!(is_greeted(own(&world)));
    for (name, start) in Start::ALL {
        let mut world = World::new(1, Tuning { start, ..Tuning::default() });
        holds(&mut world, Input::NONE, 60);
        assert_eq!(own(&world).menu.is_some(), start == Start::Home, "{name}");
        assert!(sign(&world, Thing::Mirror).is_none(), "{name}");
    }
}

/// `welcome` in `tuning.toml`: never for scripts, always to see what a new player does.
#[test]
fn a_run_may_be_without_it_and_one_who_has_played_may_look_at_it() {
    let kept = Kept { look: Look { top: 3, ..FIRST[1] }, learnt: vec!["drill_run".into()], radio: KeptRadio::default(), used: Used { mirror: true, computer: true }, dressed: true, met: true, practice: Practice::default() };
    for (welcome, new, old) in [(Welcome::New, true, false), (Welcome::Always, true, true), (Welcome::Never, false, false)] {
        let tuning = Tuning { welcome, ..Tuning::default() };
        let mut world = World::new(1, tuning.clone());
        holds(&mut world, Input::NONE, 60);
        assert_eq!(is_greeted(own(&world)), new);
        let mut world = World::load(1, tuning, &Save::of(&kept)).unwrap();
        holds(&mut world, Input::NONE, 60);
        assert_eq!(is_greeted(own(&world)), old);
    }
    assert_eq!(Tuning::default().welcome, Welcome::New);
}

#[test]
fn a_sign_is_over_each_until_it_is_used_and_is_gone_for_good_then() {
    let mut world = reads();
    assert_eq!([sign(&world, Thing::Computer), sign(&world, Thing::Mirror)], [None, None]);
    press(&mut world, B);
    // Both are behind one who starts: each has its name at the side to turn to.
    let (computer, mirror) = (sign(&world, Thing::Computer).unwrap(), sign(&world, Thing::Mirror).unwrap());
    assert!(computer.x > 500.0 && mirror.x < 60.0, "{computer:?} {mirror:?}");
    // From the door both are in the picture, over what they are of.
    stands(&mut world, place(vec3(8.0, 14.0, 0.5)), -std::f32::consts::FRAC_PI_2);
    let camera = own(&world).camera(&world.tuning);
    for thing in Thing::ALL {
        let (at, sign) = (camera.project(thing.middle(), World::CANVAS_SIZE).unwrap(), sign(&world, thing).unwrap());
        assert!((sign.x + sign.w / 2.0 - at.x).abs() < 1.0 && sign.y + sign.h < at.y && at.y - sign.y < 40.0, "{thing:?} {sign:?} {at:?}");
    }
    // It is for their eyes alone: a friend who knows the place has none.
    for (thing, other) in [(Thing::Mirror, Thing::Computer), (Thing::Computer, Thing::Mirror)] {
        let mut world = world.clone();
        let (at, heading) = thing.stand();
        stands(&mut world, at, heading);
        assert_eq!(sign(&world, thing), None, "what to press is said there");
        assert_eq!(press(&mut world, acts(USE)), [Event::Opened { seat: 0, first: true }]);
        assert_eq!(press(&mut world, acts(USE)), []);
        assert_eq!(press(&mut world, acts(USE)), [Event::Opened { seat: 0, first: false }]);
        press(&mut world, acts(USE));
        for mut world in [again(&world), world] {
            stands(&mut world, place(vec3(8.0, 14.0, 0.5)), -std::f32::consts::FRAC_PI_2);
            assert_eq!((sign(&world, thing), sign(&world, other).is_some()), (None, true));
            // Nor are there any out of the house.
            holds(&mut world, DOWN, 60);
            assert_eq!((home::inside(own(&world).runner.pos), sign(&world, other)), (false, None));
        }
    }
    // Who trained at once knows the computer.
    let mut world = reads();
    press(&mut world, A);
    press(&mut world, acts(HOME));
    stands(&mut world, place(vec3(8.0, 14.0, 0.5)), -std::f32::consts::FRAC_PI_2);
    assert_eq!((sign(&world, Thing::Computer), sign(&world, Thing::Mirror).is_some()), (None, true));
}

/// What v0.5 and before kept, which says nothing of any of this.
#[test]
fn whoever_kept_something_before_there_was_a_welcome_is_not_new() {
    let look = |top: u8| format!(r#"{{"skin":2,"hair":0,"dye":1,"hat":1,"hat_color":7,"top":{top},"top_color":0,"legs":0,"legs_color":8,"shoes":7}}"#);
    // One who learnt, one who dressed, and one who only turned the radio.
    for (text, computer, mirror) in [
        (format!(r#"{{"look":{},"learnt":["drill_run"]}}"#, look(0)), true, false),
        (format!(r#"{{"look":{},"learnt":[]}}"#, look(4)), false, true),
        (format!(r#"{{"look":{},"learnt":[],"radio":{{"station":"funk","loud":3}}}}"#, look(0)), false, false),
    ] {
        let mut world = World::load(1, Tuning::default(), &serde_json::from_str(&text).unwrap()).unwrap();
        holds(&mut world, Input::NONE, 90);
        assert!(own(&world).menu.is_none(), "{text}");
        assert_eq!((own(&world).knows(Thing::Computer), own(&world).knows(Thing::Mirror)), (computer, mirror), "{text}");
        // And all of it is in what is kept from now on.
        let (was, now) = (own(&world), again(&world));
        assert_eq!((was.look, was.learnt, was.radio), (own(&now).look, own(&now).learnt, own(&now).radio));
    }
}

/// In a match with friends v0.5 kept something for all of them as soon as one did a thing worth
/// keeping. One who has played so and found nothing is met as new, and then no more.
#[test]
fn one_for_whom_nothing_is_kept_but_what_everyone_begins_with_is_new() {
    for first in FIRST {
        let look = serde_json::to_string(&first).unwrap();
        let save = serde_json::from_str(&format!(r#"{{"look":{look},"learnt":[]}}"#)).unwrap();
        let mut world = World::load(1, Tuning::default(), &save).unwrap();
        holds(&mut world, Input::NONE, 60);
        assert!(is_greeted(own(&world)) && own(&world).look == first);
        // Until they close it, whatever is written meanwhile says no more than that.
        assert!(is_greeted(own(&again(&world))));
        press(&mut world, B);
        assert!(own(&again(&world)).menu.is_none());
    }
}

/// One who has only said that they will just play has what their place begins in, in each match
/// another, as before: else all who never dressed would look alike.
#[test]
fn what_no_one_chose_is_not_kept_as_an_outfit() {
    let mut world = reads();
    press(&mut world, B);
    let kept: Kept = world.save().unwrap().read().unwrap();
    assert!(!kept.dressed);
    let mut world = comes_in();
    for part in own_parts(&Save::of(&kept)) {
        let inputs: [Input; SEATS] = std::array::from_fn(|seat| Input { own: (seat == 3).then_some(part), ..Input::NONE });
        world.step_players(&inputs, &mut Vec::new());
    }
    assert_eq!(world.seat(3).unwrap().look, FIRST[3]);
    // Of two devices, a new one's takes nothing from what was chosen on the other.
    let chosen = Kept { look: Look { top_color: 9, ..FIRST[1] }, learnt: vec!["drill_run".into()], radio: KeptRadio { station: "funk".into(), loud: 3 }, used: Used { mirror: true, computer: true }, dressed: true, met: true, practice: Practice::default() };
    assert_eq!(World::own_of_two(&Save::of(&kept), &Save::of(&chosen)), Save::of(&chosen));
    assert_eq!(World::own_of_two(&Save::of(&chosen), &Save::of(&kept)), Save::of(&chosen));
}

/// Signed in on a new device: what is kept is in the cloud, and comes in when it does.
#[test]
fn it_shuts_by_itself_when_it_turns_out_that_they_have_played_before() {
    let kept = Kept { look: Look { top: 3, ..FIRST[1] }, learnt: Vec::new(), radio: KeptRadio::default(), used: Used::default(), dressed: true, met: true, practice: Practice::default() };
    let brings = |world: &mut World| {
        for part in own_parts(&Save::of(&kept)) {
            holds(world, Input { own: Some(part), ..Input::NONE }, 1);
        }
    };
    let mut world = reads();
    brings(&mut world);
    assert!(own(&world).menu.is_none() && own(&world).look.top == 3);
    // But not under the hands of one who is choosing.
    let mut world = reads();
    press(&mut world, DOWN);
    brings(&mut world);
    assert!(is_greeted(own(&world)) && own(&world).look.top == 3);
    assert_eq!(press(&mut world, A), [Event::WentTo { seat: 0, drill: 1 }, Event::Welcomed { seat: 0 }]);
}

/// Four in a match over a late link: two who are new, and two who bring what they kept. Those
/// see no computer at any step, and run on while the others read. What a new one's client then
/// writes is theirs, and with it they are new no more.
#[test]
fn in_a_match_it_opens_for_those_who_are_new_alone_and_holds_up_no_one() {
    const END: u64 = 240;
    let hub = PacketHub::new(SEATS as u32, 23, (2, 6), 100);
    let old = |seat: u32| Save::of(&Kept { look: Look { top_color: 8 + seat as u8, ..FIRST[2] }, learnt: vec!["drill_run".into()], radio: KeptRadio::default(), used: Used::default(), dressed: true, met: true, practice: Practice::default() });
    let mut friends: Vec<_> = (0..4)
        .map(|seat| {
            let mut relay = DirectRelay::new(SEATS as u32, seat, 7, hub.packets(seat));
            (4..SEATS as u32).for_each(|seat| relay.absent(seat));
            let mut rollback = Rollback::new(SEATS as u32, seat, World::ROLLBACK_DELAY, 12);
            (4..SEATS as u32).for_each(|seat| rollback.unseated(seat));
            let mut link: RollbackLink<World, _> = RollbackLink::new(rollback, relay, comes_in());
            if seat % 2 == 1 {
                link.bring(&old(seat));
            }
            (link, None, 0)
        })
        .collect();
    for _ in 0..END * 6 {
        hub.tick();
        for (seat, (link, wrote, greeted)) in friends.iter_mut().enumerate() {
            link.poll(&mut Vec::new(), &mut Vec::new()).unwrap();
            let frame = link.frame();
            if frame < END {
                let input = match seat {
                    0 if (120..124).contains(&frame) => B,
                    2 if (140..144).contains(&frame) => A,
                    1 | 3 => UP,
                    _ => Input::NONE,
                };
                link.step(input, &mut Vec::new(), &mut Vec::new());
                *greeted += usize::from(is_greeted(link.state().seat(seat).unwrap()));
            }
            if let Some(save) = link.take_own() {
                *wrote = Some(save);
            }
        }
    }
    let world = friends[0].0.settled_state().clone();
    for (seat, (link, wrote, greeted)) in friends.iter().enumerate() {
        assert_eq!((link.rollback().desync(), link.rollback().settled() >= END), (None, true));
        assert!(*link.settled_state() == world);
        let theirs = world.seat(seat).unwrap();
        if seat % 2 == 1 {
            assert_eq!((*greeted, home::inside(theirs.runner.pos)), (0, false), "player {seat}");
            // Their client may write what they came with again, after what a friend did, and no more.
            assert!(wrote.as_ref().is_none_or(|save| *save == old(seat as u32)));
            continue;
        }
        assert!((60..140).contains(greeted), "player {seat} had it for {greeted} steps");
        assert_eq!(theirs.drill(), (seat == 2).then_some(0));
        // The next match, which they bring it to, has none.
        let kept: Kept = wrote.as_ref().unwrap().read().unwrap();
        assert_eq!((kept.dressed, kept.used.computer), (false, seat == 2));
        let mut next = comes_in();
        for part in own_parts(wrote.as_ref().unwrap()) {
            holds(&mut next, Input { own: Some(part), ..Input::NONE }, 1);
            assert!(!is_greeted(own(&next)));
        }
        holds(&mut next, Input::NONE, 90);
        assert!(own(&next).menu.is_none());
    }
}

/// One whose place was left by another is new there by what is theirs.
#[test]
fn one_who_comes_into_a_match_that_is_on_is_met_as_well() {
    let mut world = comes_in();
    let with = |second: Input| std::array::from_fn::<_, SEATS, _>(|seat| if seat == 1 { second } else { Input::NONE });
    for _ in 0..60 {
        world.step_players(&with(Input::AWAY), &mut Vec::new());
    }
    assert!(world.seat(1).is_none());
    for _ in 0..60 {
        world.step_players(&with(Input::NONE), &mut Vec::new());
    }
    assert!(is_greeted(world.seat(1).unwrap()));
}

/// No player's screen says more than fits, whichever row is picked.
#[test]
fn every_row_of_it_is_drawn_and_no_button_covers_what_is_said() {
    let mut world = reads();
    for _ in 0..=parkour::drill::COUNT {
        let mut d = DrawList::new();
        world.draw_seat(0, &mut d);
        engine::parts::check_gpu::<World>(&d).unwrap();
        for command in d.commands() {
            if let Op::Text { pos, text, .. } = &command.op
                && command.tag.is_some_and(|tag| tag.kind == "menu" && tag.id == 0)
                && pos.x > 320.0
            {
                assert!(pos.y < 222.0, "{text:?} is at {pos:?}, under a button");
            }
        }
        press(&mut world, DOWN);
    }
    assert_eq!(own(&world).menu.as_ref().unwrap().row, 0);
}
