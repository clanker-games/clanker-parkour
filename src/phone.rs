//! The phone: out with a press anywhere, on it the radio's stations and how loud they are, and on
//! a second page every race there is, to go to its first flag. It is its player's own, in their
//! [`Seat`], and the others run on. One who has it out stands, as the keys that move them go up
//! and down the rows.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::menu::{self, pointed, turned_to};
use crate::race::Races;
use crate::radio::{LOUDEST, STATIONS};
use crate::{DROP, Event, HOME, HUD_INK, LEDGES, PHONE, Seat, USE, World, flags};

/// Steps it takes to come up into the picture.
const COMES: u32 = 12;

/// The phone, once it is up, and its screen in it.
const BODY: Rect = Rect::new(446.0, 16.0, 178.0, 326.0);
const SCREEN: Rect = Rect::new(BODY.x + 6.0, BODY.y + 6.0, BODY.w - 12.0, BODY.h - 12.0);
/// The first row, off, and how far one is from the next.
const ROWS: (f32, f32) = (SCREEN.y + 74.0, 25.0);
/// How loud it is, a step for each.
const LOUD: Rect = Rect::new(SCREEN.x + 12.0, SCREEN.y + 292.0, SCREEN.w - 24.0, 9.0);

const CASE: Color = Color::hex(0x141620);
const NIGHT: Color = Color::hex(0x1e_24_36);
const PANEL: Color = Color::hex(0x2a_32_48);
const LIT: Color = Color::hex(0x3a4664);
const DIM: Color = Color::hex(0xa8_a6_b4);
const GOLD: Color = Color::hex(0xe5_aa_22);

/// A phone that is out.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Phone {
    /// Steps it has been out.
    pub since: u32,
    /// The pointer, once the mouse has moved.
    pub pointer: Option<Vec2>,
    /// Steps a way has been held.
    pub held: u32,
    /// Whether it is on what it was as it came out.
    pub changed: bool,
    /// Whether the races are on it, and the one of them that is chosen.
    #[serde(default)]
    pub races: bool,
    #[serde(default)]
    pub row: u32,
}

/// The first of the races' rows, how far one is from the next, and how many there is room for.
const RACES: (f32, f32) = (SCREEN.y + 44.0, 25.0);
const SHOWN: usize = 10;
/// The two pages' names at the top, to click.
const PAGES: [Rect; 2] = [Rect::new(SCREEN.x + 6.0, SCREEN.y + 14.0, 76.0, 18.0), Rect::new(SCREEN.x + 84.0, SCREEN.y + 14.0, 76.0, 18.0)];

fn race_row(k: usize) -> Rect {
    Rect::new(SCREEN.x + 6.0, RACES.0 + RACES.1 * k as f32, SCREEN.w - 12.0, RACES.1 - 3.0)
}

/// The first race that is shown, so that the chosen one is.
fn first_shown(row: usize, count: usize) -> usize {
    row.saturating_sub(SHOWN / 2).min(count.saturating_sub(SHOWN))
}

fn row_of(k: usize) -> Rect {
    Rect::new(SCREEN.x + 6.0, ROWS.0 + ROWS.1 * k as f32, SCREEN.w - 12.0, ROWS.1 - 3.0)
}

impl Seat {
    /// A step of the phone: out, on another station or louder, or away again. Whether it is out
    /// or was a moment ago, when no button is for anything else.
    pub(crate) fn phones(&mut self, index: usize, input: &Input, pressed: &Input, races: &Races, events: &mut Vec<Event>) -> bool {
        let id = index as u32;
        let Some(phone) = &mut self.phone else {
            if pressed.held(PHONE) && self.menu.is_none() {
                self.phone = Some(Phone { since: 0, pointer: None, held: 0, changed: false, races: false, row: 0 });
                events.push(Event::PhoneOut { seat: id });
                return true;
            }
            return false;
        };
        phone.since = phone.since.saturating_add(1);
        let moved = pointed(&mut phone.pointer, input);
        let (x, y) = turned_to(&mut phone.held, input, pressed);
        if (x, y) != (0, 0) {
            phone.pointer = None;
        }
        let clicked = phone.pointer.filter(|_| pressed.mouse_left);
        let page = clicked.and_then(|at| PAGES.iter().position(|page| page.contains(at)));
        if pressed.held(LEDGES) || page.is_some_and(|page| (page == 1) != phone.races) {
            phone.races = !phone.races;
            events.push(Event::Dialed { seat: id, station: u32::from(self.radio.on) });
            return true;
        }
        let mut goes = None;
        if phone.races {
            let all = races.all();
            let was = phone.row;
            phone.row = (phone.row as i32 + y).rem_euclid(all.len() as i32) as u32;
            let first = first_shown(phone.row as usize, all.len());
            if let Some(at) = clicked && let Some(k) = (0..SHOWN).find(|k| race_row(*k).contains(at)) {
                let row = (first + k).min(all.len() - 1) as u32;
                if row == phone.row {
                    goes = Some(all[row as usize]);
                }
                phone.row = row;
            }
            if pressed.a {
                goes = Some(all[phone.row as usize]);
            }
            if phone.row != was {
                events.push(Event::Dialed { seat: id, station: u32::from(self.radio.on) });
            }
        } else {
            self.dials(index, (x, y), moved, input, pressed, events);
        }
        let Some(phone) = &self.phone else {
            return true;
        };
        let away = [PHONE, USE, HOME, DROP].into_iter().any(|act| pressed.held(act));
        if pressed.a || pressed.b || pressed.start || away || goes.is_some() {
            events.push(Event::PhoneAway { seat: id });
            if phone.changed {
                events.push(Event::Tuned { seat: id, station: u32::from(self.radio.on) });
            }
            self.phone = None;
            self.hush = true;
            if let Some(course) = goes {
                self.run = None;
                self.on_the_mark(course, races, events, index);
            }
        }
        true
    }

    /// A step of the radio's page.
    fn dials(&mut self, index: usize, (x, y): (i32, i32), moved: bool, input: &Input, pressed: &Input, events: &mut Vec<Event>) {
        let Some(phone) = &mut self.phone else {
            return;
        };
        let id = index as u32;
        let was = self.radio;
        let rows = STATIONS.len() as i32 + 1;
        self.radio.on = (i32::from(self.radio.on) + y).rem_euclid(rows) as u8;
        self.radio.loud = (i32::from(self.radio.loud) + x).clamp(0, i32::from(LOUDEST)) as u8;
        if let Some(at) = phone.pointer.filter(|_| pressed.mouse_left || moved && input.mouse_left) {
            if pressed.mouse_left && let Some(k) = (0..rows as usize).find(|k| row_of(*k).contains(at)) {
                self.radio.on = k as u8;
            }
            // Anywhere along the bar, and as the button is held.
            let bar = Rect::new(LOUD.x - 6.0, LOUD.y - 7.0, LOUD.w + 12.0, LOUD.h + 14.0);
            if bar.contains(at) {
                let share = ((at.x - LOUD.x) / LOUD.w).clamp(0.0, 1.0);
                self.radio.loud = (share * f32::from(LOUDEST)).round() as u8;
            }
        }
        if self.radio != was {
            phone.changed = true;
            events.push(Event::Dialed { seat: id, station: u32::from(self.radio.on) });
        }
    }
}

/// A box with round corners.
fn round(d: &mut DrawList, rect: Rect, by: f32, color: Color) {
    let Rect { x, y, w, h } = rect;
    d.rect(Rect::new(x + by, y, w - by * 2.0, h), color).tag("phone", 0);
    d.rect(Rect::new(x, y + by, by, h - by * 2.0), color).tag("phone", 0);
    d.rect(Rect::new(x + w - by, y + by, by, h - by * 2.0), color).tag("phone", 0);
    for (cx, cy) in [(x + by, y + by), (x + w - by, y + by), (x + by, y + h - by), (x + w - by, y + h - by)] {
        d.ellipse(vec2(cx, cy), by, by, color).tag("phone", 0);
    }
}

/// Draws the phone of a seat over the scene, if it is out.
pub fn draw(world: &World, index: usize, d: &mut DrawList) {
    let Some(seat) = world.seat(index) else {
        return;
    };
    let Some(phone) = &seat.phone else {
        return;
    };
    // Up from under the picture, quick at first.
    let left = 1.0 - (phone.since as f32 / COMES as f32).min(1.0);
    let down = vec2(0.0, 350.0 * left * left);
    let at = |rect: Rect| Rect::new(rect.x, rect.y + down.y, rect.w, rect.h);
    let say = |d: &mut DrawList, x: f32, y: f32, text: &str, color: Color| {
        d.text(vec2(x, y) + down, text, color).tag("phone", 1);
    };
    round(d, at(BODY), 12.0, CASE);
    round(d, at(SCREEN), 8.0, NIGHT);
    d.rect(at(Rect::new(SCREEN.x + SCREEN.w / 2.0 - 18.0, SCREEN.y + 4.0, 36.0, 4.0)), CASE).tag("phone", 0);

    for (k, (page, name)) in PAGES.into_iter().zip(["RADIO", "RACES"]).enumerate() {
        let here = (k == 1) == phone.races;
        round(d, at(page), 4.0, if here { LIT } else { PANEL });
        say(d, page.x + (page.w - 40.0) / 2.0, page.y + 5.0, name, if here { HUD_INK } else { DIM });
    }
    if phone.races {
        let all = world.races.all();
        let first = first_shown(phone.row as usize, all.len());
        for (k, course) in all.iter().enumerate().skip(first).take(SHOWN) {
            let (row, here) = (race_row(k - first), k == phone.row as usize);
            let over = phone.pointer.is_some_and(|at| row.contains(at));
            let (paint, title, said) = flags::row(world, seat, *course);
            d.rect(at(row), if here { LIT } else if over { PANEL } else { NIGHT }).tag("race_row", k as u32);
            d.rect(at(Rect::new(row.x, row.y, 3.0, row.h)), paint).tag("race_row", k as u32);
            let title: String = title.chars().take(18).collect();
            say(d, row.x + 7.0, row.y + 3.0, &title, if here { HUD_INK } else { DIM });
            say(d, row.x + 7.0, row.y + 13.0, &said, if here { GOLD } else { Color::hex(0x7c_7e_92) });
        }
        say(d, SCREEN.x + 12.0, SCREEN.y + 299.0, &format!("{} of {}", phone.row + 1, all.len()), DIM);
        if let Some(at) = phone.pointer {
            menu::pointer(d, at);
        }
        return;
    }

    // What is on.
    let on = seat.radio.station();
    let x = SCREEN.x + 12.0;
    let head = Rect::new(SCREEN.x + 6.0, SCREEN.y + 34.0, SCREEN.w - 12.0, 37.0);
    round(d, at(head), 5.0, PANEL);
    match on {
        Some(station) => {
            say(d, x, head.y + 8.0, station.title, HUD_INK);
            say(d, x, head.y + 21.0, station.plays, station.color);
            // Bars that go up and down while it plays.
            for k in 0..5u32 {
                let beat = trig::sin(world.tick as f32 * (0.13 + 0.031 * k as f32) + k as f32 * 1.9).abs();
                let high = 3.0 + 17.0 * beat * seat.radio.level().clamp(0.15, 1.0);
                let bar = Rect::new(head.x + head.w - 34.0 + 6.0 * k as f32, head.y + 30.0 - high, 4.0, high);
                d.rect(at(bar), station.color).tag("phone", 2);
            }
        }
        None => say(d, x, head.y + 14.0, "nothing on", DIM),
    }

    let names = std::iter::once(("", "Off", "", DIM)).chain(STATIONS.iter().map(|one| (one.dial, one.title, one.plays, one.color)));
    for (k, (dial, title, plays, color)) in names.enumerate() {
        let (row, here) = (row_of(k), k == usize::from(seat.radio.on));
        let over = phone.pointer.is_some_and(|at| row.contains(at));
        if here || over {
            d.rect(at(row), if here { LIT } else { PANEL }).tag("station", k as u32);
        }
        if here {
            d.rect(at(Rect::new(row.x, row.y, 3.0, row.h)), color).tag("station", k as u32);
        }
        if k == 0 {
            say(d, row.x + 54.0, row.y + 7.0, title, if here { HUD_INK } else { DIM });
            continue;
        }
        say(d, row.x + 48.0 - dial.len() as f32 * 8.0, row.y + 7.0, dial, color);
        say(d, row.x + 54.0, row.y + 2.0, title, if here { HUD_INK } else { DIM });
        say(d, row.x + 54.0, row.y + 12.0, plays, if here { color } else { Color::hex(0x7c_7e_92) });
    }

    say(d, LOUD.x, LOUD.y - 12.0, "Volume", DIM);
    let each = LOUD.w / f32::from(LOUDEST);
    for k in 0..LOUDEST {
        let step = Rect::new(LOUD.x + each * f32::from(k), LOUD.y, each - 2.0, LOUD.h);
        d.rect(at(step), if k < seat.radio.loud { GOLD } else { PANEL }).tag("volume", u32::from(k));
    }
    if let Some(at) = phone.pointer {
        menu::pointer(d, at);
    }
}

/// What the buttons do with the phone out.
pub fn hints(seat: &Seat) -> Vec<Hint> {
    if seat.phone.as_ref().is_some_and(|phone| phone.races) {
        return vec![Hint::key("^v", "race"), Hint::key(crate::buttons::A, "go there"), Hint::key("{ledges}", "radio"), Hint::key("{phone}", "put it away")];
    }
    vec![Hint::key("^v", "station"), Hint::key("<>", "volume"), Hint::key("{ledges}", "races"), Hint::key("{phone}", "put it away")]
}
