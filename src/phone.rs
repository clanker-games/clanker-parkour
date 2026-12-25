//! The phone: out with a press anywhere, on it the radio's stations and how loud they are. It is
//! its player's own, in their [`Seat`], and the others run on. One who has it out stands, as the
//! keys that move them go up and down the stations.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::menu::{self, pointed, turned_to};
use crate::radio::{LOUDEST, STATIONS};
use crate::{DROP, Event, HOME, HUD_INK, PHONE, Seat, USE, World};

/// Steps it takes to come up into the picture.
const COMES: u32 = 12;

/// The phone, once it is up, and its screen in it.
const BODY: Rect = Rect::new(446.0, 16.0, 178.0, 326.0);
const SCREEN: Rect = Rect::new(BODY.x + 6.0, BODY.y + 6.0, BODY.w - 12.0, BODY.h - 12.0);
/// The first row, off, and how far one is from the next.
const ROWS: (f32, f32) = (SCREEN.y + 74.0, 29.0);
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
}

fn row_of(k: usize) -> Rect {
    Rect::new(SCREEN.x + 6.0, ROWS.0 + ROWS.1 * k as f32, SCREEN.w - 12.0, ROWS.1 - 3.0)
}

impl Seat {
    /// A step of the phone: out, on another station or louder, or away again. Whether it is out
    /// or was a moment ago, when no button is for anything else.
    pub(crate) fn phones(&mut self, index: usize, input: &Input, pressed: &Input, events: &mut Vec<Event>) -> bool {
        let id = index as u32;
        let Some(phone) = &mut self.phone else {
            if pressed.held(PHONE) && self.menu.is_none() {
                self.phone = Some(Phone { since: 0, pointer: None, held: 0, changed: false });
                events.push(Event::PhoneOut { seat: id });
                return true;
            }
            return false;
        };
        phone.since = phone.since.saturating_add(1);
        let was = self.radio;
        let moved = pointed(&mut phone.pointer, input);
        let (x, y) = turned_to(&mut phone.held, input, pressed);
        if (x, y) != (0, 0) {
            phone.pointer = None;
        }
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
        let away = [PHONE, USE, HOME, DROP].into_iter().any(|act| pressed.held(act));
        if pressed.a || pressed.b || pressed.start || away {
            events.push(Event::PhoneAway { seat: id });
            if phone.changed {
                events.push(Event::Tuned { seat: id, station: u32::from(self.radio.on) });
            }
            self.phone = None;
            self.hush = true;
        }
        true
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

    // What is on.
    let on = seat.radio.station();
    let x = SCREEN.x + 12.0;
    let head = Rect::new(SCREEN.x + 6.0, SCREEN.y + 14.0, SCREEN.w - 12.0, 54.0);
    round(d, at(head), 5.0, PANEL);
    say(d, x, head.y + 8.0, "RADIO", DIM);
    match on {
        Some(station) => {
            say(d, SCREEN.x + SCREEN.w - 12.0 - station.dial.len() as f32 * 8.0, head.y + 8.0, station.dial, station.color);
            say(d, x, head.y + 24.0, station.title, HUD_INK);
            say(d, x, head.y + 38.0, station.plays, station.color);
            // Bars that go up and down while it plays.
            for k in 0..5u32 {
                let beat = trig::sin(world.tick as f32 * (0.13 + 0.031 * k as f32) + k as f32 * 1.9).abs();
                let high = 3.0 + 17.0 * beat * seat.radio.level().clamp(0.15, 1.0);
                let bar = Rect::new(head.x + head.w - 34.0 + 6.0 * k as f32, head.y + 46.0 - high, 4.0, high);
                d.rect(at(bar), station.color).tag("phone", 2);
            }
        }
        None => say(d, x, head.y + 30.0, "nothing on", DIM),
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
            say(d, row.x + 54.0, row.y + 9.0, title, if here { HUD_INK } else { DIM });
            continue;
        }
        say(d, row.x + 48.0 - dial.len() as f32 * 8.0, row.y + 9.0, dial, color);
        say(d, row.x + 54.0, row.y + 4.0, title, if here { HUD_INK } else { DIM });
        say(d, row.x + 54.0, row.y + 15.0, plays, if here { color } else { Color::hex(0x7c_7e_92) });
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
pub fn hints() -> Vec<Hint> {
    vec![Hint::key("^v", "station"), Hint::key("<>", "volume"), Hint::note("or point and click"), Hint::key("{phone}", "put it away")]
}
