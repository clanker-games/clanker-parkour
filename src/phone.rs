//! The phone: out with a press anywhere, on it the radio's stations and how loud they are, on
//! a second page every race there is, to go to its first flag, and on a third tag, to start a
//! round of it or join one. It is its player's own, in their [`Seat`], and the others run on.
//! One who has it out stands, as the keys that move them go up and down the rows. What it looks
//! like and what a finger does on a touch screen is `src/thumb.rs`.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::menu::{self, ASKS, pointed, turned_to};
use crate::race::{Course, Races};
use crate::radio::{LOUDEST, STATIONS};
use crate::tag::{self, Ask, MINUTES, Round, USUAL};
use crate::thumb::{self, Finger};
use crate::{DROP, Event, HOME, HUD_INK, LEDGES, PHONE, Seat, USE, World, flags, tag_seen};

/// Steps it takes to come up into the picture.
const COMES: u32 = 12;

/// The phone, once it is up, and its screen in it.
const BODY: Rect = Rect::new(446.0, 16.0, 178.0, 326.0);
pub(crate) const SCREEN: Rect = Rect::new(BODY.x + 6.0, BODY.y + 6.0, BODY.w - 12.0, BODY.h - 12.0);
/// The first row, off, and how far one is from the next.
const ROWS: (f32, f32) = (SCREEN.y + 74.0, 25.0);
/// How loud it is, a step for each.
const LOUD: Rect = Rect::new(SCREEN.x + 12.0, SCREEN.y + 292.0, SCREEN.w - 24.0, 9.0);

pub(crate) const CASE: Color = Color::hex(0x141620);
pub(crate) const NIGHT: Color = Color::hex(0x1e_24_36);
pub(crate) const PANEL: Color = Color::hex(0x2a_32_48);
pub(crate) const LIT: Color = Color::hex(0x3a4664);
pub(crate) const DIM: Color = Color::hex(0xa8_a6_b4);
pub(crate) const GOLD: Color = Color::hex(0xe5_aa_22);
/// What is less than dim, on what is not chosen.
pub(crate) const FAINT: Color = Color::hex(0x7c_7e_92);

/// What the phone has on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Page {
    #[default]
    Radio,
    Races,
    Tag,
}

impl Page {
    /// Every page with its name, from the left.
    pub const ALL: [(Page, &'static str); 3] = [(Page::Radio, "RADIO"), (Page::Races, "RACES"), (Page::Tag, "TAG")];

    /// The one after it, round and round.
    fn next(self) -> Page {
        match self {
            Page::Radio => Page::Races,
            Page::Races => Page::Tag,
            Page::Tag => Page::Radio,
        }
    }
}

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
    /// The page that is on it, and the race that is chosen.
    #[serde(default)]
    pub page: Page,
    #[serde(default)]
    pub row: u32,
    /// Whether the way to that race is chosen, and not to be there at once.
    #[serde(default)]
    pub walks: bool,
    /// How long a round of tag is to be, by its place in [`MINUTES`], and which of what one may
    /// do about tag is chosen.
    #[serde(default)]
    pub long: u32,
    #[serde(default)]
    pub ask: u32,
    /// Steps in which one more press of it is out of the round, or ends it.
    #[serde(default)]
    pub sure: u32,
    /// Whether a way that was held as it came out is still to be let go of: one who ran, or whose
    /// thumb is on the stick, chooses nothing by it.
    #[serde(default, skip_serializing_if = "crate::is_usual")]
    pub waits: bool,
    /// The finger on it on a touch screen, how far down the list of races is there and how fast it
    /// still goes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finger: Option<Finger>,
    #[serde(default, skip_serializing_if = "crate::is_usual")]
    pub slid: f32,
    #[serde(default, skip_serializing_if = "crate::is_usual")]
    pub glide: f32,
}

/// What a click or a tap is on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Hit {
    Page(Page),
    /// The cross, or beside it.
    Away,
    Station(usize),
    Race(usize),
    /// What one may do about the chosen race, and whether it is to have the way shown.
    Go(bool),
    /// What one may do about tag, and how long a round is.
    Ask(usize),
    Long(usize),
}

/// What of the world the phone has on it: the races, the round of tag, and how many friends
/// would play one that is started now.
pub(crate) struct Sees<'a> {
    pub races: &'a Races,
    pub tag: Option<&'a Round>,
    pub friends: usize,
}

/// The first of the races' rows, how far one is from the next, and how many there is room for.
const RACES: (f32, f32) = (SCREEN.y + 44.0, 25.0);
const SHOWN: usize = 9;

/// The name of a page at the top, to click.
fn page_at(k: usize) -> Rect {
    Rect::new(SCREEN.x + 6.0 + 52.0 * k as f32, SCREEN.y + 14.0, 50.0, 18.0)
}

/// What is pressed on the page of tag, the first the lowest, and how long a round is, over it.
pub(crate) fn press_at(k: usize) -> Rect {
    Rect::new(SCREEN.x + 6.0, SCREEN.y + 280.0 - 28.0 * k as f32, SCREEN.w - 12.0, 24.0)
}

pub(crate) fn long_at(k: usize) -> Rect {
    Rect::new(SCREEN.x + 6.0 + 52.0 * k as f32, SCREEN.y + 252.0, 50.0, 18.0)
}

fn race_row(k: usize) -> Rect {
    Rect::new(SCREEN.x + 6.0, RACES.0 + RACES.1 * k as f32, SCREEN.w - 12.0, RACES.1 - 3.0)
}

/// What one may do about the chosen race, under the rows: go there at once, on the whole of it
/// where that is all there is, or have the way shown.
fn go_at(walks: bool, alone: bool) -> Rect {
    let wide = SCREEN.w - 8.0;
    let own = if alone { wide } else if walks { 85.0 } else { wide - 88.0 };
    Rect::new(SCREEN.x + 4.0 + if walks { wide - own } else { 0.0 }, SCREEN.y + 272.0, own, 20.0)
}

/// The first race that is shown, so that the chosen one is.
fn first_shown(row: usize, count: usize) -> usize {
    row.saturating_sub(SHOWN / 2).min(count.saturating_sub(SHOWN))
}

fn row_of(k: usize) -> Rect {
    Rect::new(SCREEN.x + 6.0, ROWS.0 + ROWS.1 * k as f32, SCREEN.w - 12.0, ROWS.1 - 3.0)
}

impl Phone {
    /// What a click is on, of `count` races, the chosen of which has a way to be shown if `may`, and
    /// with a round of tag that goes on if `on`, where there are no minutes to choose.
    fn clicked(&self, at: Vec2, count: usize, (may, on): (bool, bool)) -> Option<Hit> {
        if let Some(k) = (0..Page::ALL.len()).find(|k| page_at(*k).contains(at)) {
            return Some(Hit::Page(Page::ALL[k].0));
        }
        match self.page {
            Page::Radio => (0..=STATIONS.len()).find(|k| row_of(*k).contains(at)).map(Hit::Station),
            Page::Races => {
                let first = first_shown(self.row as usize, count);
                let race = (0..SHOWN).find(|k| race_row(*k).contains(at)).map(|k| Hit::Race((first + k).min(count - 1)));
                race.or_else(|| [false, true].into_iter().find(|walks| (may || !walks) && go_at(*walks, !may).contains(at)).map(Hit::Go))
            }
            Page::Tag if press_at(0).contains(at) => Some(Hit::Ask(0)),
            Page::Tag if on => press_at(1).contains(at).then_some(Hit::Ask(1)),
            Page::Tag => (0..MINUTES.len()).find(|k| long_at(*k).contains(at)).map(Hit::Long),
        }
    }
}

impl Seat {
    /// A step of the phone: out, on another station or louder, or away again. Whether it is out
    /// or was a moment ago, when no button is for anything else.
    pub(crate) fn phones(&mut self, index: usize, input: &Input, pressed: &Input, sees: &Sees, asked: &mut Vec<(usize, Ask)>, events: &mut Vec<Event>) -> bool {
        let id = index as u32;
        if self.phone.is_none() && !pressed.held(PHONE) {
            return false;
        }
        let (all, by_touch) = (sees.races.all(), self.touches);
        let chosen = self.phone.as_ref().and_then(|phone| all.get(phone.row as usize));
        let may = (thumb::may_ask(self, sees.races, chosen.copied()), sees.tag.is_some_and(Round::on));
        let Some(phone) = &mut self.phone else {
            if pressed.held(PHONE) && self.menu.is_none() {
                // While friends play tag, and for another round, that is what one takes it out for.
                // One who follows dots has that race on it, to take them up.
                let led = self.guide.as_ref().and_then(|guide| all.iter().position(|course| *course == guide.to));
                let page = if sees.tag.is_some() { Page::Tag } else if led.is_some() { Page::Races } else { Page::Radio };
                let long = sees.tag.map_or(USUAL, Round::long);
                let waits = input.up || input.down || input.left || input.right;
                let row = led.unwrap_or(0) as u32;
                let mut phone = Phone { since: 0, pointer: None, held: 0, changed: false, page, row, walks: led.is_some(), long, ask: 0, sure: 0, waits, finger: None, slid: 0.0, glide: 0.0 };
                if by_touch {
                    phone.shows_chosen(all.len(), true);
                }
                self.phone = Some(phone);
                events.push(Event::PhoneOut { seat: id });
                return true;
            }
            return false;
        };
        phone.since = phone.since.saturating_add(1);
        phone.waits &= input.up || input.down || input.left || input.right;
        let (x, y) = if phone.waits { (0, 0) } else { turned_to(&mut phone.held, input, pressed) };
        let (moved, hit) = if by_touch {
            phone.pointer = None;
            let tapped = phone.thumbed(input, pressed, all.len());
            (false, tapped.and_then(|at| phone.tapped(at, all.len(), may)))
        } else {
            let moved = pointed(&mut phone.pointer, input, false);
            if (x, y) != (0, 0) {
                phone.pointer = None;
            }
            let clicked = phone.pointer.filter(|_| pressed.mouse_left);
            (moved, clicked.and_then(|at| phone.clicked(at, all.len(), may)))
        };
        let page = if let Some(Hit::Page(page)) = hit { Some(page).filter(|page| *page != phone.page) } else { None };
        let page = if pressed.held(LEDGES) { Some(phone.page.next()) } else { page };
        if let Some(page) = page {
            (phone.page, phone.sure, phone.glide) = (page, 0, 0.0);
            events.push(Event::Dialed { seat: id, station: u32::from(self.radio.on) });
            return true;
        }
        let races = sees.races;
        let mut goes = None;
        // On the page of tag what is pressed may be dim, and then the phone stays out.
        let mut goes_by_a = pressed.a;
        if phone.page == Page::Tag {
            let trains = self.run.is_some();
            let ask = phone.tags(index, (x, y), hit, pressed.a, sees, trains, events);
            goes_by_a = ask.is_some();
            asked.extend(ask.map(|ask| (index, ask)));
        } else if phone.page == Page::Races {
            goes = self.picks(index, (x, y), hit, pressed.a, races, events);
        } else {
            self.dials(index, (x, y), hit, (moved, input, pressed), events);
        }
        let away = [PHONE, USE, HOME, DROP].into_iter().any(|act| pressed.held(act));
        if goes_by_a || pressed.b || pressed.start || away || goes.is_some() || hit == Some(Hit::Away) {
            self.puts_away(index, events);
            match goes {
                Some((course, true)) => self.asks_the_way(course, races, index, events),
                Some((course, false)) => {
                    self.run = None;
                    self.on_the_mark(course, races, events, index);
                }
                None => {}
            }
        }
        true
    }

    /// A step of the page of races, and the one that was picked, with whether it is to be run to.
    fn picks(&mut self, index: usize, (x, y): (i32, i32), hit: Option<Hit>, a: bool, races: &Races, events: &mut Vec<Event>) -> Option<(Course, bool)> {
        let all = races.all();
        let (row, walks) = self.phone.as_ref().map(|phone| (phone.row, phone.walks))?;
        let (mut next, mut goes) = ((row as i32 + y).rem_euclid(all.len() as i32) as u32, a);
        if let Some(Hit::Race(on)) = hit {
            // A second click on it is there at once. A second tap is not: there is a button for each.
            goes |= on as u32 == next && !self.touches;
            next = on as u32;
        }
        // It stays on what it was from one race to the next, but where one has no choice.
        let may = |row: u32| self.may_ask(races, all[row as usize]);
        let mut to = if x == 0 { walks } else { x > 0 };
        if let Some(Hit::Go(walks)) = hit {
            (to, goes) = (walks, true);
        }
        if (next, to && may(next)) != (row, walks && may(row)) {
            events.push(Event::Dialed { seat: index as u32, station: u32::from(self.radio.on) });
        }
        let walks = to && may(next);
        if let Some(phone) = &mut self.phone {
            (phone.row, phone.walks) = (next, to);
            if self.touches && y != 0 {
                phone.shows_chosen(all.len(), false);
            }
        }
        goes.then(|| (all[next as usize], walks))
    }

    /// Puts the phone back in the pocket. What is held as it goes is no press for a move.
    pub(crate) fn puts_away(&mut self, index: usize, events: &mut Vec<Event>) {
        let id = index as u32;
        events.push(Event::PhoneAway { seat: id });
        if self.phone.take().is_some_and(|phone| phone.changed) {
            events.push(Event::Tuned { seat: id, station: u32::from(self.radio.on) });
        }
        self.hush = true;
    }

    /// A step of the radio's page.
    fn dials(&mut self, index: usize, (x, y): (i32, i32), hit: Option<Hit>, (moved, input, pressed): (bool, &Input, &Input), events: &mut Vec<Event>) {
        let Some(phone) = &mut self.phone else {
            return;
        };
        let id = index as u32;
        let was = self.radio;
        let rows = STATIONS.len() as i32 + 1;
        self.radio.on = (i32::from(self.radio.on) + y).rem_euclid(rows) as u8;
        self.radio.loud = (i32::from(self.radio.loud) + x).clamp(0, i32::from(LOUDEST)) as u8;
        if let Some(Hit::Station(k)) = hit {
            self.radio.on = k as u8;
        }
        if let Some(loud) = phone.louder() {
            self.radio.loud = loud;
        }
        if let Some(at) = phone.pointer.filter(|_| pressed.mouse_left || moved && input.mouse_left) {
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

impl Phone {
    /// A step of the page of tag, and what was asked for on it. To go out of a round or to end it
    /// is asked for twice, as `home` is.
    #[allow(clippy::too_many_arguments)]
    fn tags(&mut self, index: usize, (x, y): (i32, i32), hit: Option<Hit>, a: bool, sees: &Sees, trains: bool, events: &mut Vec<Event>) -> Option<Ask> {
        let asks = tag::asks(sees.tag, index, self.long, sees.friends, trains);
        let was = (self.long, self.ask);
        self.ask = (self.ask.min(asks.len() as u32 - 1) as i32 + y).rem_euclid(asks.len() as i32) as u32;
        let mut chosen = if a { Some(self.ask as usize) } else { None };
        if let Some(Hit::Ask(k)) = hit.filter(|hit| matches!(hit, Hit::Ask(k) if *k < asks.len())) {
            self.ask = k as u32;
            chosen = Some(k);
        }
        if matches!(asks[0].0, Ask::Start(_)) {
            let most = MINUTES.len() as i32 - 1;
            self.long = (self.long as i32 + x).clamp(0, most) as u32;
            if let Some(Hit::Long(k)) = hit {
                self.long = k as u32;
            }
        }
        if (self.long, self.ask) != was {
            events.push(Event::Dialed { seat: index as u32, station: 0 });
        }
        let twice = |ask: Ask| matches!(ask, Ask::Leave | Ask::End);
        let sure = self.sure > 0;
        self.sure = if self.ask == was.1 && twice(asks[self.ask as usize].0) { self.sure.saturating_sub(1) } else { 0 };
        let (ask, _) = chosen.map(|k| asks[k]).filter(|(_, can)| *can)?;
        if twice(ask) && !(sure && self.ask == was.1) {
            self.sure = ASKS;
            return None;
        }
        Some(ask)
    }
}

/// A box with round corners.
pub(crate) fn round(d: &mut DrawList, rect: Rect, by: f32, color: Color) {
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
    if seat.touches {
        thumb::draw(world, index, seat, phone, down, d);
        return;
    }
    let at = |rect: Rect| Rect::new(rect.x, rect.y + down.y, rect.w, rect.h);
    let say = |d: &mut DrawList, x: f32, y: f32, text: &str, color: Color| {
        d.text(vec2(x, y) + down, text, color).tag("phone", 1);
    };
    round(d, at(BODY), 12.0, CASE);
    round(d, at(SCREEN), 8.0, NIGHT);
    d.rect(at(Rect::new(SCREEN.x + SCREEN.w / 2.0 - 18.0, SCREEN.y + 4.0, 36.0, 4.0)), CASE).tag("phone", 0);

    for (k, (page, name)) in Page::ALL.into_iter().enumerate() {
        let (here, place) = (page == phone.page, page_at(k));
        round(d, at(place), 4.0, if here { LIT } else { PANEL });
        say(d, place.x + (place.w - name.len() as f32 * 8.0) / 2.0, place.y + 5.0, name, if here { HUD_INK } else { DIM });
    }
    if phone.page == Page::Tag {
        tag_seen::page(world, index, phone, &tag_seen::SMALL, down, d);
        if let Some(at) = phone.pointer {
            menu::pointer(d, at);
        }
        return;
    }
    if phone.page == Page::Races {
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
            say(d, row.x + 7.0, row.y + 13.0, &said, if here { GOLD } else { FAINT });
        }
        let (may, led) = (seat.may_ask(&world.races, all[phone.row as usize]), seat.is_led_to(all[phone.row as usize]));
        for (walks, word) in [(false, "Go there"), (true, if led { "Dots off" } else { "Directions" })].into_iter().filter(|(walks, _)| may || !walks) {
            let (rect, here) = (go_at(walks, !may), walks == (phone.walks && may));
            let over = phone.pointer.is_some_and(|at| rect.contains(at));
            round(d, at(rect), 4.0, if here { GOLD } else if over { LIT } else { PANEL });
            say(d, rect.x + (rect.w - word.len() as f32 * 8.0) / 2.0, rect.y + 6.0, word, if here { Color::hex(0x1a_1c_2c) } else { HUD_INK });
        }
        let count = format!("{} of {}", phone.row + 1, all.len());
        say(d, SCREEN.x + (SCREEN.w - count.len() as f32 * 8.0) / 2.0, SCREEN.y + 299.0, &count, FAINT);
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
        say(d, row.x + 54.0, row.y + 12.0, plays, if here { color } else { FAINT });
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

/// What takes the phone out, in what is said over the picture: the key, or the button on a touch
/// screen, which has no name.
pub(crate) fn called(seat: &Seat) -> &'static str {
    if seat.touches { "The phone button" } else { "{phone}" }
}

/// What is pressed to begin a race again, and to be on its mark: `use`, or on a touch screen, which
/// has no button for it, what the phone has.
pub(crate) fn races(seat: &Seat) -> &'static str {
    if seat.touches { "Go there on the phone" } else { "{use}" }
}

/// What the buttons do with the phone out.
pub fn hints(world: &World, index: usize) -> Vec<Hint> {
    let away = Hint::key("{phone}", "put it away");
    match world.seat(index).and_then(|seat| seat.phone.as_ref()).map(|phone| phone.page) {
        Some(Page::Races) => {
            let mut hints = vec![Hint::key("^v", "race")];
            let chosen = world.seat(index).and_then(|seat| Some((seat, seat.phone.as_ref()?)));
            if let Some((seat, phone)) = chosen {
                let course = world.races.all()[phone.row as usize];
                let (may, led) = (seat.may_ask(&world.races, course), seat.is_led_to(course));
                let word = |walks: bool| if !walks { "go there" } else if led { "dots off" } else { "directions" };
                let walks = phone.walks && may;
                hints.push(Hint::key(crate::buttons::A, word(walks)));
                hints.extend(may.then(|| Hint::key("<>", word(!walks))));
            }
            hints.extend([Hint::key("{ledges}", "tag"), away]);
            hints
        }
        Some(Page::Tag) => {
            let mut hints = tag_seen::hints(world, index);
            hints.extend([Hint::key("{ledges}", "radio"), away]);
            hints
        }
        _ => vec![Hint::key("^v", "station"), Hint::key("<>", "volume"), Hint::key("{ledges}", "races"), away],
    }
}
