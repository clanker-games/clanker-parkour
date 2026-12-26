//! The phone for one who plays on a touch screen: the same three pages, larger and in the
//! middle of the picture, between the thumbs on the stick and on the buttons, with a list of
//! races that goes along with the finger. It is out by the button the screen has for `phone`,
//! and away by that button, by its cross or by a tap beside it. What a tap is on is a [`Hit`],
//! as a click is, and what comes of either is `src/phone.rs`'s.
//!
//! A finger does what it does as it lifts, so one that goes along the list presses nothing on it.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::phone::{CASE, DIM, FAINT, GOLD, Hit, LIT, NIGHT, PANEL, Page, Phone, round};
use crate::race::{Course, Races};
use crate::radio::{LOUDEST, STATIONS};
use crate::tag::MINUTES;
use crate::{HUD_INK, Seat, World, flags, tag_seen};

/// The phone and its screen. On a tablet, whose stick and buttons lie over the picture, they are
/// at its sides.
const BODY: Rect = Rect::new(155.0, 5.0, 330.0, 343.0);
pub(crate) const SCREEN: Rect = Rect::new(BODY.x + 6.0, BODY.y + 6.0, BODY.w - 12.0, BODY.h - 12.0);
/// Where what is on the screen begins, and how wide it is.
const LEFT: f32 = SCREEN.x + 4.0;
const WIDE: f32 = SCREEN.w - 8.0;
/// How far beside a thing a finger may be that means it, and how far beside the phone it is that
/// is none of it.
const NEAR: f32 = 2.0;
const BESIDE: f32 = 12.0;

/// The list of races, and how far one is from the next.
const LIST: Rect = Rect::new(LEFT, 51.0, WIDE, 203.0);
const EACH: f32 = 38.0;
/// How loud the radio is, all along it.
const LOUD: Rect = Rect::new(LEFT + 8.0, 304.0, WIDE - 16.0, 26.0);

/// How far a finger goes before it is no tap, how much of its speed the list keeps each step once
/// it is let go of, and the speed at which it stands.
const SLIPS: f32 = 7.0;
const KEEPS: f32 = 0.94;
const STANDS: f32 = 0.25;

/// A finger that is on the picture.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Finger {
    pub from: Vec2,
    pub at: Vec2,
    /// How far down the list was as it came.
    pub slid: f32,
    /// Whether it is no tap: it has gone along, or stopped a list that went by.
    pub drags: bool,
}

fn page_at(k: usize) -> Rect {
    Rect::new(LEFT + 90.0 * k as f32, 15.0, 87.0, 30.0)
}

/// The cross that puts it away.
fn cross() -> Rect {
    Rect::new(LEFT + WIDE - 37.0, 15.0, 37.0, 30.0)
}

/// A row of the list of races, `slid` of which are over its top.
fn race_row(k: usize, slid: f32) -> Rect {
    Rect::new(LIST.x, LIST.y + EACH * k as f32 - slid, LIST.w, EACH - 3.0)
}

/// Go there and Directions, or the first alone.
fn go_at(walks: bool, alone: bool) -> Rect {
    let own = if alone { WIDE } else if walks { 168.0 } else { WIDE - 171.0 };
    Rect::new(LEFT + if walks { WIDE - own } else { 0.0 }, 273.0, own, 42.0)
}

fn station_at(k: usize) -> Rect {
    Rect::new(LEFT, 51.0 + 29.5 * k as f32, WIDE, 27.5)
}

/// What is pressed on the page of tag, the first the lowest, and how long a round is.
pub(crate) fn press_at(k: usize) -> Rect {
    Rect::new(LEFT, 296.0 - 46.0 * k as f32, WIDE, 42.0)
}

pub(crate) fn long_at(k: usize) -> Rect {
    Rect::new(LEFT + 105.0 * k as f32, 258.0, 100.0, 32.0)
}

fn near(rect: Rect, at: Vec2) -> bool {
    Rect::new(rect.x - NEAR, rect.y - NEAR, rect.w + NEAR * 2.0, rect.h + NEAR * 2.0).contains(at)
}

/// How far the list goes down.
fn most(count: usize) -> f32 {
    (EACH * count as f32 - 3.0 - LIST.h).max(0.0)
}

impl Phone {
    /// A step of the finger on it, and where it tapped, as it lifts.
    pub(crate) fn thumbed(&mut self, input: &Input, pressed: &Input, count: usize) -> Option<Vec2> {
        let at = input.pointer.map(|(x, y)| vec2(x as f32 + 0.5, y as f32 + 0.5)).filter(|_| input.mouse_left);
        let mut tapped = None;
        match (at, &mut self.finger) {
            (Some(at), _) if pressed.mouse_left => {
                self.finger = Some(Finger { from: at, at, slid: self.slid, drags: self.glide.abs() > 1.0 });
                self.glide = 0.0;
            }
            (Some(at), Some(finger)) => {
                let by = finger.at.y - at.y;
                finger.at = at;
                finger.drags |= (at - finger.from).length() > SLIPS;
                if finger.drags && self.page == Page::Races && LIST.contains(finger.from) {
                    self.slid = finger.slid + finger.from.y - at.y;
                    self.glide = (self.glide + by) * 0.5;
                }
            }
            (None, Some(finger)) => {
                tapped = (!finger.drags).then_some(finger.from);
                self.finger = None;
            }
            (_, None) => {
                self.slid += self.glide;
                self.glide = if self.glide.abs() < STANDS { 0.0 } else { self.glide * KEEPS };
            }
        }
        let on = self.slid.clamp(0.0, most(count));
        if on != self.slid {
            (self.slid, self.glide) = (on, 0.0);
        }
        tapped
    }

    /// Has the chosen race on the list: in the middle of it, or just on it.
    pub(crate) fn shows_chosen(&mut self, count: usize, middle: bool) {
        let top = EACH * self.row as f32;
        let over = LIST.h - EACH;
        let to = if middle { top - over / 2.0 } else { self.slid.clamp(top - over, top) };
        (self.slid, self.glide) = (to.clamp(0.0, most(count)), 0.0);
    }

    /// What a tap is on, of `count` races, the chosen of which has a way to be shown if `may`, and
    /// with a round of tag that goes on if `on`, where there are no minutes to choose.
    pub(crate) fn tapped(&self, at: Vec2, count: usize, (may, on): (bool, bool)) -> Option<Hit> {
        if near(cross(), at) || !Rect::new(BODY.x - BESIDE, BODY.y - BESIDE, BODY.w + BESIDE * 2.0, BODY.h + BESIDE * 2.0).contains(at) {
            return Some(Hit::Away);
        }
        if let Some(k) = (0..Page::ALL.len()).find(|k| near(page_at(*k), at)) {
            return Some(Hit::Page(Page::ALL[k].0));
        }
        match self.page {
            Page::Radio => (0..=STATIONS.len()).find(|k| near(station_at(*k), at)).map(Hit::Station),
            Page::Races if LIST.contains(at) => Some(((at.y - LIST.y + self.slid) / EACH) as usize).filter(|k| *k < count).map(Hit::Race),
            Page::Races => [false, true].into_iter().find(|walks| (may || !walks) && near(go_at(*walks, !may), at)).map(Hit::Go),
            Page::Tag if near(press_at(0), at) => Some(Hit::Ask(0)),
            Page::Tag if on => near(press_at(1), at).then_some(Hit::Ask(1)),
            Page::Tag => (0..MINUTES.len()).find(|k| near(long_at(*k), at)).map(Hit::Long),
        }
    }

    /// How loud a finger on the bar, or one that began there, has it.
    pub(crate) fn louder(&self) -> Option<u8> {
        let zone = Rect::new(LOUD.x - 10.0, LOUD.y - 11.0, LOUD.w + 20.0, LOUD.h + 21.0);
        let finger = self.finger.filter(|finger| self.page == Page::Radio && zone.contains(finger.from))?;
        let share = ((finger.at.x - LOUD.x) / LOUD.w).clamp(0.0, 1.0);
        Some((share * f32::from(LOUDEST)).round() as u8)
    }
}

/// Draws it, `down` under where it comes to.
pub(crate) fn draw(world: &World, index: usize, seat: &Seat, phone: &Phone, down: Vec2, d: &mut DrawList) {
    let at = |rect: Rect| Rect::new(rect.x, rect.y + down.y, rect.w, rect.h);
    round(d, at(BODY), 14.0, CASE);
    round(d, at(SCREEN), 9.0, NIGHT);
    match phone.page {
        Page::Radio => radio(world, seat, down, d),
        Page::Races => races(world, seat, phone, down, d),
        Page::Tag => tag_seen::page(world, index, phone, &tag_seen::LARGE, down, d),
    }
    for (k, (page, name)) in Page::ALL.into_iter().enumerate() {
        let (here, place) = (page == phone.page, page_at(k));
        round(d, at(place), 5.0, if here { LIT } else { PANEL });
        word(d, at(place), name, 2, if here { HUD_INK } else { DIM });
    }
    let place = at(cross());
    round(d, place, 5.0, PANEL);
    let (x, y) = (place.x + place.w / 2.0, place.y + place.h / 2.0);
    for to in [1.0, -1.0] {
        d.stroke(&[vec2(x - 6.0, y - 6.0 * to), vec2(x + 6.0, y + 6.0 * to)], 3.0, HUD_INK).tag("phone", 3);
    }
}

/// A word in the middle of a box.
pub(crate) fn word(d: &mut DrawList, rect: Rect, text: &str, scale: u32, color: Color) {
    let (each, high) = (8.0 * scale as f32, 7.0 * scale as f32);
    let at = vec2(rect.x + (rect.w - each * text.chars().count() as f32) / 2.0, rect.y + ((rect.h - high) / 2.0).floor());
    d.text_scaled(at, text, scale, color).tag("phone", 1);
}

fn radio(world: &World, seat: &Seat, down: Vec2, d: &mut DrawList) {
    let at = |rect: Rect| Rect::new(rect.x, rect.y + down.y, rect.w, rect.h);
    let stations = std::iter::once(("Off", "", DIM)).chain(STATIONS.iter().map(|one| (one.title, one.plays, one.color)));
    for (k, (title, plays, color)) in stations.enumerate() {
        let (row, here) = (at(station_at(k)), k == usize::from(seat.radio.on));
        d.rect(row, if here { LIT } else { PANEL }).tag("station", k as u32);
        d.rect(Rect::new(row.x, row.y, 5.0, row.h), if here { color } else { NIGHT }).tag("station", k as u32);
        let high = if plays.is_empty() { 7.0 } else { 2.0 };
        d.text_scaled(vec2(row.x + 14.0, row.y + high), title, 2, if here { HUD_INK } else { DIM }).tag("phone", 1);
        d.text(vec2(row.x + 14.0, row.y + 18.0), plays, if here { color } else { FAINT }).tag("phone", 1);
        if here && k > 0 {
            // Bars that go up and down while it plays.
            for bar in 0..5u32 {
                let beat = trig::sin(world.tick as f32 * (0.13 + 0.031 * bar as f32) + bar as f32 * 1.9).abs();
                let high = 3.0 + 18.0 * beat * seat.radio.level().clamp(0.15, 1.0);
                d.rect(Rect::new(row.x + row.w - 44.0 + 7.0 * bar as f32, row.y + 24.0 - high, 5.0, high), color).tag("phone", 2);
            }
        }
    }
    d.text(vec2(LOUD.x, LOUD.y - 11.0) + down, "Volume", DIM).tag("phone", 1);
    let each = LOUD.w / f32::from(LOUDEST);
    for k in 0..LOUDEST {
        let step = Rect::new(LOUD.x + each * f32::from(k), LOUD.y, each - 3.0, LOUD.h);
        d.rect(at(step), if k < seat.radio.loud { GOLD } else { PANEL }).tag("volume", u32::from(k));
    }
}

fn races(world: &World, seat: &Seat, phone: &Phone, down: Vec2, d: &mut DrawList) {
    let at = |rect: Rect| Rect::new(rect.x, rect.y + down.y, rect.w, rect.h);
    let all: Vec<Course> = world.races.all();
    let slid = phone.slid.min(most(all.len())).round();
    for (k, course) in all.iter().enumerate() {
        let row = race_row(k, slid);
        if row.y + row.h <= LIST.y || row.y >= LIST.y + LIST.h {
            continue;
        }
        let here = k == phone.row as usize;
        let (paint, title, said) = flags::row(world, seat, *course);
        let row = at(row);
        d.rect(row, if here { LIT } else { PANEL }).tag("race_row", k as u32);
        d.rect(Rect::new(row.x, row.y, 5.0, row.h), paint).tag("race_row", k as u32);
        let title: String = title.chars().take(18).collect();
        d.text_scaled(vec2(row.x + 12.0, row.y + 5.0), title, 2, if here { HUD_INK } else { DIM }).tag("phone", 1);
        d.text(vec2(row.x + 12.0, row.y + 24.0), said, if here { GOLD } else { FAINT }).tag("phone", 1);
    }
    // What of the rows is over the list's ends goes under the screen again.
    let end = LIST.y + LIST.h;
    d.rect(at(Rect::new(LEFT, SCREEN.y + 4.0, WIDE, LIST.y - SCREEN.y - 4.0)), NIGHT).tag("phone", 0);
    d.rect(at(Rect::new(LEFT, end, WIDE, EACH)), NIGHT).tag("phone", 0);
    // How far down it is.
    let long = LIST.h * (LIST.h / (EACH * all.len() as f32)).min(1.0);
    let from = (LIST.h - long) * if most(all.len()) > 0.0 { slid / most(all.len()) } else { 0.0 };
    if long < LIST.h {
        d.rect(at(Rect::new(LIST.x + LIST.w - 3.0, LIST.y + from, 3.0, long)), FAINT).tag("phone", 2);
    }
    let Some(chosen) = all.get(phone.row as usize) else {
        return;
    };
    // Its name by the buttons, as its row may be off the list.
    let (_, title, _) = flags::row(world, seat, *chosen);
    let said: String = format!("{} of {}: {title}", phone.row + 1, all.len()).chars().take(38).collect();
    word(d, at(Rect::new(LEFT, end, WIDE, 18.0)), &said, 1, GOLD);
    let (may, led) = (may_ask(seat, &world.races, Some(*chosen)), seat.is_led_to(*chosen));
    for (walks, text) in [(false, "Go there"), (true, if led { "Dots off" } else { "Directions" })].into_iter().filter(|(walks, _)| may || !walks) {
        // The one that `a` presses is gold, though a tap is on either.
        let (rect, here) = (at(go_at(walks, !may)), walks == (phone.walks && may));
        round(d, rect, 6.0, if here { GOLD } else { LIT });
        word(d, rect, text, 2, if here { Color::hex(0x1a_1c_2c) } else { HUD_INK });
    }
}

/// Whether a race has a way to be shown.
pub(crate) fn may_ask(seat: &Seat, races: &Races, course: Option<Course>) -> bool {
    course.is_some_and(|course| seat.may_ask(races, course))
}
