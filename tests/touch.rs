//! That the game is not played by touch, `docs/touch.md`, and that a finger on a laptop's screen,
//! which is a click with no place, does nothing and locks no one out.

use engine::prelude::*;
use parkour::{Event, PHONE, SEATS, Seat, Start, Tuning, World};

const NONE: Input = Input::NONE;
const UP: Input = Input { up: true, ..NONE };
const TAP: Input = Input { mouse_left: true, ..NONE };

fn holds(world: &mut World, input: Input, steps: usize) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..steps {
        world.step_players(&std::array::from_fn::<_, SEATS, _>(|seat| if seat == 0 { input } else { NONE }), &mut events);
        world.check_invariants().unwrap();
    }
    events.retain(|event| !matches!(event, Event::Stepped { .. }));
    events
}

fn own(world: &World) -> &Seat {
    world.seat(0).unwrap()
}

#[test]
fn a_touch_screen_gets_no_controls_and_the_page_says_nothing_of_touch() {
    assert!(!World::TOUCH.draws_controller());
    assert!(!World::TOUCH.ready());
}

#[test]
fn a_stray_tap_does_nothing_and_the_keys_go_on() {
    // In a run.
    let mut world = World::new(1, Tuning { start: Start::Street, ..Tuning::default() });
    let mut same = world.clone();
    holds(&mut world, UP, 30);
    let events = holds(&mut world, Input { up: true, ..TAP }, 6);
    holds(&mut world, UP, 30);
    holds(&mut same, UP, 66);
    assert_eq!(events, []);
    assert_eq!(own(&world), own(&same));

    // With the phone out.
    holds(&mut world, NONE, 2);
    holds(&mut world, NONE.holding(PHONE), 1);
    let phone = own(&world).phone.clone().unwrap();
    assert_eq!(holds(&mut world, TAP, 6), []);
    assert_eq!(own(&world).phone.as_ref().map(|now| (now.page, now.row)), Some((phone.page, phone.row)));
    holds(&mut world, NONE, 1);
    assert_eq!(holds(&mut world, NONE.holding(PHONE), 1), [Event::PhoneAway { seat: 0 }]);

    // Before the computer that is open for one who is new.
    let mut world = World::new(1, Tuning::default());
    holds(&mut world, NONE, 60);
    assert_eq!(holds(&mut world, TAP, 6), []);
    assert!(own(&world).menu.as_ref().is_some_and(|menu| menu.greets));
    holds(&mut world, NONE, 1);
    assert_eq!(holds(&mut world, Input { b: true, ..NONE }, 1), [Event::Welcomed { seat: 0 }]);
}
