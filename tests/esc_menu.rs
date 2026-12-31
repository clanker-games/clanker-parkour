//! The menu Esc opens, the runner's phone (the engine's A201): that every word is on it with any
//! number of rows, and that it says what is so.

use engine::prelude::*;
use parkour::race::{Course, Run, clock};
use parkour::radio::Radio;
use parkour::{Start, Tuning, World, esc_menu};

/// How far off its place a word may be as the phone leans.
const LEANS: f32 = 3.5;

fn at(start: Start) -> World {
    let mut world = World::new(1, Tuning { start, ..Tuning::default() });
    for _ in 0..5 {
        world.step(&Input::NONE, &mut Vec::new());
    }
    world
}

/// The box of every letter on the phone, and all that is drawn checked.
fn letters(world: &World, view: &MenuView) -> Vec<Rect> {
    let mut d = DrawList::new();
    world.draw_menu(0, view, &mut d);
    d.check_vectors().unwrap();
    (d.commands().iter())
        .filter(|command| command.tag.is_some_and(|tag| tag.kind == "menu_word"))
        .filter_map(|command| match &command.op {
            Op::Polygon { points, .. } => Some(bounds(points)),
            _ => None,
        })
        .collect()
}

fn bounds(points: &[Vec2]) -> Rect {
    let (mut low, mut high) = (points[0], points[0]);
    for point in points {
        low = vec2(low.x.min(point.x), low.y.min(point.y));
        high = vec2(high.x.max(point.x), high.y.max(point.y));
    }
    Rect::new(low.x, low.y, high.x - low.x, high.y - low.y)
}

#[test]
fn every_word_is_on_its_row_or_the_phone_with_any_number_of_rows() {
    let world = at(Start::Street);
    let rows = World::MENU.rows.unwrap();
    for count in 1..=8 {
        for (title, note) in [
            ("Paused", None),
            ("Paused by player 2", Some(("Unsaved play is lost".to_string(), true))),
            ("Waiting for player 2, who may have left", Some(("A player is coming back".to_string(), false))),
        ] {
            let words = (0..count).map(|row| if row == 1 { ("Effects".to_string(), Some("100%".to_string())) } else { ("Quit to title".to_string(), None) }).collect();
            let view = menu_view(&rows, title, words, count / 2, note);
            let all = letters(&world, &view);
            // The mouse finds a row in its own rect, which does not lean.
            let last = view.rows.last().unwrap().at;
            let mut on_rows = vec![0; count];
            for at in &all {
                let place = view.rows.iter().position(|row| {
                    let [x, y, w, h] = row.at;
                    Rect::new(x, y, w, h).contains_rect(*at)
                });
                match place {
                    Some(row) => on_rows[row] += 1,
                    None => {
                        let over = at.y > 20.0 && at.bottom() < 90.0;
                        let under = at.y > last[1] + last[3] && esc_menu::WIDGET.contains_rect(Rect::new(at.x, at.y + LEANS, at.w, (at.h - LEANS * 2.0).max(1.0)));
                        assert!((over || under) && at.x > 85.0 && at.right() < 300.0, "{count} rows, {title}: a letter is off its place, {at:?}");
                    }
                }
            }
            // `Quit to title` has 11 letters, and `Effects` with `< 100% >` 13.
            let want: Vec<usize> = (0..count).map(|row| if row == 1 { 13 } else { 11 }).collect();
            assert_eq!(on_rows, want, "{count} rows, {title}");
        }
    }
}

#[test]
fn the_phone_says_where_one_is_and_what_is_on_the_radio() {
    for (start, name) in [(Start::Home, "Home"), (Start::Street, "Street"), (Start::Taghouse, "Tag house"), (Start::Underground, "Underground")] {
        assert_eq!(esc_menu::place(at(start).seat(0).unwrap()), name);
    }
    let mut world = at(Start::Street);
    let seat = world.seats[0].as_mut().unwrap();
    seat.radio = Radio { on: 5, loud: 7 };
    assert_eq!(esc_menu::on_air(seat), Some(("The Stoop".to_string(), "101.5  funk".to_string())));
    seat.radio.on = 0;
    assert_eq!(esc_menu::on_air(seat), None);
}

/// Their own times come first, a friend's better one is not theirs, and races without one fill up
/// what is left.
#[test]
fn the_best_times_are_ones_own() {
    let mut world = at(Start::Street);
    let own = world.seat(0).unwrap().who;
    let empty = esc_menu::times(&world, world.seat(0).unwrap());
    assert_eq!(empty.len(), esc_menu::SHOWN);
    assert!(empty.iter().all(|time| time.best.is_none() && !time.title.is_empty()));

    let run = |who: u32, steps: u32| Run { who, top: 0, steps, track: Default::default(), ground: Default::default(), old: false, rules: 0, style: Default::default() };
    let far = Course::Trial(7);
    world.races.take(far, run(own + 1, 600));
    world.races.take(far, run(own, 1284));
    let times = esc_menu::times(&world, world.seat(0).unwrap());
    assert_eq!((times[0].title.clone(), times[0].best.clone()), (world.races.title(far), Some("21.40".to_string())));
    assert_eq!(clock(1284), "21.40");
    assert!(times[1..].iter().all(|time| time.best.is_none()));
}
