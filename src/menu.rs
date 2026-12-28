//! What one does at home without a move: the mirror, to change what one has on, and the
//! computer, to go to a training place. A menu is one player's own, in their [`Seat`], and
//! the others run on: nothing here stops a step.
//!
//! The mouse turns the view in this game and has no place on the canvas, so a menu has a
//! pointer of its own that the same counts move. Keys and a gamepad go up and down the rows,
//! and to the sides in one.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::drill::{self, ABOUT, COUNT, buttons_named, rows};
use crate::hints::{Needs, Practice};
use crate::home::{self, Thing};
use crate::look::{FIRST, Look, Row};
use crate::pose::{self, Pose};
use crate::runner::Mode;
use crate::{DROP, Event, FLASH, HOME, HUD_INK, LEDGES, SEATS, Seat, USE, World};

/// How far the pointer goes for one count of the mouse, in pixels of the canvas.
const POINTER: f32 = 0.42;
/// How long a way is held before it goes on by itself, and how often then.
const HOLDS: u32 = 20;
const AGAIN: u32 = 5;
/// How long one who comes in has nothing kept for them before they are new here, in steps: what
/// is kept begins to come in with the first step they send. It is a look at the room as well.
const WAITS: u32 = 30;
/// And for how long what they press does nothing once the computer is open before them.
const READS: u32 = 15;
/// For how long the question whether to go home stands.
pub(crate) const ASKS: u32 = 150;

pub(crate) const GOLD: Color = Color::hex(0xe5_aa_22);
pub(crate) const DARK: Color = Color::rgba(24, 28, 40, 226);
const LINE: Color = Color::rgba(255, 244, 216, 60);
pub(crate) const DIM: Color = Color::hex(0xa8_a6_b4);
const LIT: Color = Color::rgba(229, 170, 34, 60);
pub(crate) const GREEN: Color = Color::hex(0x8f_d0_74);
const SCREEN: Color = Color::rgba(18, 44, 54, 240);

/// The panel of the mirror, its first row and how far one is from the next.
const PANEL: Rect = Rect::new(12.0, 20.0, 264.0, 318.0);
const ROWS: (f32, f32) = (56.0, 23.0);
/// Where a row's choice begins, how wide a color is, and how wide what is chosen by name.
const CHOICE: f32 = 72.0;
const SWATCH: f32 = 15.6;
const NAMED: f32 = 188.0;

/// The computer's screen, its list and what it says of one.
const DESK: Rect = Rect::new(40.0, 22.0, 560.0, 308.0);
const LIST: (f32, f32) = (66.0, 20.0);
const LIST_WIDE: f32 = 236.0;
const GO: Rect = Rect::new(324.0, 268.0, 248.0, 30.0);
/// For one who is new, whose choice it is to train or not: a button for each.
const TRAIN: Rect = Rect::new(324.0, 230.0, 248.0, 30.0);
const PLAY: Rect = GO;
/// The row of the second of them, after the list.
const PLAYS: u32 = COUNT as u32;

/// A menu that is open.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Menu {
    pub thing: Thing,
    pub row: u32,
    /// The pointer, once the mouse has moved.
    pub pointer: Option<Vec2>,
    /// Steps a way has been held.
    pub held: u32,
    pub since: u32,
    /// Whether anything was changed.
    pub changed: bool,
    /// How far one at the mirror has got from standing to running on the spot, which they do
    /// while they choose how they run.
    pub pace: f32,
    /// Whether it is the computer that was open as they came in, as they are new here, and
    /// whether what was held then is still to be let go of.
    #[serde(default, skip_serializing_if = "crate::is_usual")]
    pub greets: bool,
    #[serde(default, skip_serializing_if = "crate::is_usual")]
    pub waits: bool,
}

/// What the pointer is on.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Hit {
    Row(usize),
    Turn(usize, i32),
    Color(usize, usize),
    Go,
    Play,
}

/// What came of a step of a menu.
enum Chose {
    Nothing,
    Leave,
    Drill(u8),
}

fn row_of(k: usize) -> Rect {
    Rect::new(PANEL.x + 6.0, PANEL.y + ROWS.0 + ROWS.1 * k as f32 - 4.0, PANEL.w - 12.0, ROWS.1 - 3.0)
}

fn swatch(k: usize, color: usize) -> Rect {
    let row = row_of(k);
    Rect::new(PANEL.x + CHOICE + SWATCH * color as f32, row.y + 4.0, SWATCH - 2.6, 14.0)
}

/// The arrow to a side of what is chosen by name.
fn turner(k: usize, by: i32) -> Rect {
    let row = row_of(k);
    let x = if by < 0 { PANEL.x + CHOICE } else { PANEL.x + CHOICE + NAMED - 18.0 };
    Rect::new(x, row.y + 3.0, 18.0, 16.0)
}

fn listed(k: usize) -> Rect {
    Rect::new(DESK.x + 14.0, DESK.y + LIST.0 - 30.0 + LIST.1 * k as f32, LIST_WIDE, LIST.1 - 2.0)
}

/// Moves a pointer by the mouse, and says whether it did.
pub(crate) fn pointed(pointer: &mut Option<Vec2>, input: &Input) -> bool {
    let moved = input.look != (0, 0);
    if moved {
        // It comes from the middle of the picture.
        let at = pointer.unwrap_or(vec2(320.0, 180.0));
        let to = at + vec2(f32::from(input.look.0), f32::from(input.look.1)) * POINTER;
        *pointer = Some(vec2(to.x.clamp(0.0, 639.0), to.y.clamp(0.0, 359.0)));
    }
    moved
}

/// The way that is pressed anew, or held for long enough to go on: `held` is for how long.
pub(crate) fn turned_to(held: &mut u32, input: &Input, pressed: &Input) -> (i32, i32) {
    let holds = input.up || input.down || input.left || input.right;
    *held = if holds { held.saturating_add(1) } else { 0 };
    let goes = *held > HOLDS && (*held - HOLDS).is_multiple_of(AGAIN);
    let from = if goes { input } else { pressed };
    (from.axis_x() as i32, from.axis_y() as i32)
}

impl Menu {
    fn new(thing: Thing, row: usize) -> Menu {
        Menu { thing, row: row as u32, pointer: None, held: 0, since: 0, changed: false, pace: 0.0, greets: false, waits: false }
    }

    /// The computer as it is for one who is new.
    fn greeting(row: usize) -> Menu {
        Menu { greets: true, waits: true, ..Menu::new(Thing::Computer, row) }
    }

    /// Whether what one presses is meant for it: one who ran or jumped as it opened lets go first.
    fn is_read(&mut self, input: &Input) -> bool {
        let holds = input.up || input.down || input.left || input.right || input.a || input.b || input.start || input.mouse_left || input.actions != 0;
        self.waits &= holds || self.since < READS;
        !self.waits
    }

    fn count(&self) -> usize {
        match self.thing {
            Thing::Mirror => Row::ALL.len(),
            Thing::Computer => COUNT + usize::from(self.greets),
        }
    }

    fn hit(&self) -> Option<Hit> {
        let at = self.pointer?;
        match self.thing {
            Thing::Mirror => Row::ALL.into_iter().enumerate().find_map(|(k, row)| {
                let on = row_of(k).contains(at);
                match row.colors() {
                    Some(colors) => (0..colors.len()).find(|&color| swatch(k, color).contains(at)).map(|color| Hit::Color(k, color)),
                    None => [-1, 1].into_iter().find(|by| turner(k, *by).contains(at)).map(|by| Hit::Turn(k, by)),
                }
                .or(on.then_some(Hit::Row(k)))
            }),
            Thing::Computer if self.greets && TRAIN.contains(at) => Some(Hit::Go),
            Thing::Computer if self.greets && PLAY.contains(at) => Some(Hit::Play),
            Thing::Computer if !self.greets && GO.contains(at) => Some(Hit::Go),
            Thing::Computer => (0..COUNT).find(|&k| listed(k).contains(at)).map(Hit::Row),
        }
    }

    fn step(&mut self, look: &mut Look, others: &[Look], input: &Input, pressed: &Input) -> Chose {
        self.since = self.since.saturating_add(1);
        let moved = pointed(&mut self.pointer, input);
        if !self.is_read(input) {
            return Chose::Nothing;
        }
        let (x, y) = turned_to(&mut self.held, input, pressed);
        if (x, y) != (0, 0) {
            self.pointer = None;
        }
        self.row = (self.row as i32 + y).rem_euclid(self.count() as i32) as u32;
        let hit = self.hit();
        let click = pressed.mouse_left;
        let was = *look;
        let press = pressed.a || pressed.start;
        let mut chose = Chose::Nothing;
        match self.thing {
            Thing::Mirror => {
                let row = Row::ALL[self.row as usize];
                if x != 0 || press {
                    look.turn(row, if x != 0 { x } else { 1 }, others);
                }
                if let Some(hit) = hit.filter(|_| moved || click) {
                    let (Hit::Row(k) | Hit::Turn(k, _) | Hit::Color(k, _)) = hit else {
                        return Chose::Nothing;
                    };
                    self.row = k as u32;
                    match hit {
                        Hit::Turn(_, by) if click => look.turn(Row::ALL[k], by, others),
                        Hit::Color(_, color) if click => {
                            let mut next = *look;
                            next.set(Row::ALL[k], color);
                            if Row::ALL[k] != Row::TopColor || !next.is_as(others) {
                                *look = next;
                            }
                        }
                        _ => {}
                    }
                }
                self.changed |= *look != was;
                let runs = Row::ALL[self.row as usize] == Row::Run;
                self.pace = (self.pace + if runs { 0.06 } else { -0.06 }).clamp(0.0, 1.0);
            }
            Thing::Computer => {
                let same = hit == Some(Hit::Row(self.row as usize));
                if let Some(Hit::Row(k)) = hit.filter(|_| click) {
                    self.row = k as u32;
                }
                let plays = hit == Some(Hit::Play);
                if click && plays || press && self.row == PLAYS {
                    return Chose::Leave;
                }
                if press || click && (same || hit == Some(Hit::Go)) {
                    chose = Chose::Drill(if self.row == PLAYS { 0 } else { self.row as u8 });
                }
            }
        }
        if pressed.b || pressed.held(DROP) || pressed.held(USE) || pressed.held(HOME) {
            return Chose::Leave;
        }
        chose
    }
}

impl Seat {
    /// A step of what is no move: a menu that is open, or what opens one, goes on to the next
    /// drill or goes home.
    pub(crate) fn chooses(&mut self, index: usize, input: &Input, pressed: &Input, others: &[Look], needs: &Needs, events: &mut Vec<Event>) {
        let id = index as u32;
        self.asks = self.asks.saturating_sub(1);
        self.welcomes(id, events);
        let at_computer = self.menu.as_ref().is_some_and(|menu| menu.thing == Thing::Computer && !menu.greets);
        if at_computer && pressed.held(LEDGES) && self.has_hints_gone(needs) {
            self.practice = Practice::default();
            events.push(Event::HintsBack { seat: id });
        }
        if let Some(menu) = &mut self.menu {
            let was = self.look;
            let chose = menu.step(&mut self.look, others, input, pressed);
            for row in Row::ALL.into_iter().filter(|row| self.look.get(*row) != was.get(*row)) {
                self.chosen.set(row, self.look.get(row));
                self.dressed = true;
            }
            match chose {
                Chose::Nothing => return,
                Chose::Leave => {}
                Chose::Drill(drill) => {
                    self.used.uses(Thing::Computer);
                    self.go_to(drill, index);
                    events.push(Event::WentTo { seat: id, drill: u32::from(drill) });
                }
            }
            if let Some(menu) = self.menu.take() {
                if menu.changed {
                    events.push(Event::Dressed { seat: id });
                }
                if menu.greets {
                    self.met = true;
                    events.push(Event::Welcomed { seat: id });
                }
            }
            self.hush = true;
            return;
        }
        if pressed.held(USE) {
            let done = self.run.as_ref().map(|run| (run.drill, run.done.is_some()));
            match done {
                Some((drill, true)) if usize::from(drill) + 1 < COUNT => {
                    self.go_to(drill + 1, index);
                    events.push(Event::WentTo { seat: id, drill: u32::from(drill) + 1 });
                }
                Some((_, true)) => self.go_home(index, events),
                Some((_, false)) => self.once_more(index, 0),
                None => {
                    if let Some(thing) = self.near() {
                        self.menu = Some(Menu::new(thing, if thing == Thing::Computer { self.next() } else { 0 }));
                        events.push(Event::Opened { seat: id, first: self.used.uses(thing) });
                    }
                }
            }
        }
        if pressed.held(HOME) {
            if self.run.is_some() || self.asks > 0 {
                self.go_home(index, events);
            } else if !home::inside(self.runner.pos) {
                self.asks = ASKS;
            }
        }
    }

    /// The first training place they have not been through yet.
    fn next(&self) -> usize {
        (0..COUNT).find(|k| self.learnt >> k & 1 == 0).unwrap_or(0)
    }

    /// Opens the computer before one who has just come in and has nothing kept for them. One who
    /// is out of the door by then, or found a menu, needs none.
    fn welcomes(&mut self, id: u32, events: &mut Vec<Event>) {
        let Some(steps) = self.fresh else {
            return;
        };
        if self.menu.is_some() || self.run.is_some() || !home::inside(self.runner.pos) {
            self.fresh = None;
        } else if !self.own.is_coming() {
            self.fresh = Some(steps + 1).filter(|steps| *steps < WAITS);
            if self.fresh.is_none() {
                self.menu = Some(Menu::greeting(self.next()));
                events.push(Event::Opened { seat: id, first: false });
            }
        }
    }

    /// What was kept for them says that they have been here before. It may have come from the
    /// cloud a while after they did: a computer that is open and that they have not touched shuts.
    pub(crate) fn is_known(&mut self) {
        self.fresh = None;
        if self.menu.as_ref().is_some_and(|menu| menu.greets && menu.row == 0 && menu.pointer.is_none()) {
            self.menu = None;
            self.hush = true;
        }
    }

    /// Whether they know what this is, so that it needs no sign: they used it, or have what one
    /// gets there from before that was kept.
    pub fn knows(&self, thing: Thing) -> bool {
        self.used.has(thing)
            || match thing {
                Thing::Mirror => self.dressed && !FIRST.contains(&self.chosen),
                Thing::Computer => self.learnt != 0,
            }
    }

    /// What at home is in reach of one who stands.
    pub fn near(&self) -> Option<Thing> {
        (self.run.is_none() && self.runner.mode == Mode::Ground).then(|| Thing::near(self.runner.pos)).flatten()
    }

    /// Goes home: from a training place to the computer, and from anywhere else to where
    /// everyone starts.
    fn go_home(&mut self, index: usize, events: &mut Vec<Event>) {
        let (at, heading) = if self.run.take().is_some() {
            let (at, heading) = Thing::Computer.stand();
            (at + vec3(0.0, (index as f32 - 1.5) * 4.0, 0.0), heading)
        } else {
            home::slot(index)
        };
        self.put(at, heading);
        self.no_race();
        (self.flash, self.asks) = (FLASH, 0);
        events.push(Event::WentHome { seat: index as u32 });
    }
}

/// Where the eye is for one at the mirror, and the way their body is turned: before them
/// and a little to the side, so that the panel is beside them, and they turn slowly.
pub fn before_the_mirror(seat: &Seat) -> Option<(Camera3, f32)> {
    let menu = seat.menu.as_ref().filter(|menu| menu.thing == Thing::Mirror)?;
    let at = seat.runner.shown();
    // The room is to the front of the house, where y goes.
    let toward = vec2(-0.45, 0.89).normalized();
    let right = -toward.perpendicular();
    let eye = (at.ground() + toward * 25.0).at_height(at.z + 11.0);
    let aim = (at.ground() + right * -5.6).at_height(at.z + 8.0);
    let turn = toward.angle() + 0.9 * trig::sin(menu.since as f32 * 0.016);
    Some((Camera3::look(eye, aim).angle(0.86), turn))
}

/// How one at the mirror is held before their own eyes: they run on the spot while they choose
/// how, and stand as `stood` has them for the rest.
pub fn held_before_the_mirror(seat: &Seat, stood: &Pose) -> Pose {
    const SPEED: f32 = 50.0;
    let Some(menu) = seat.menu.as_ref().filter(|menu| menu.pace > 0.0) else {
        return *stood;
    };
    let phase = (menu.since as f32 * SPEED * DT / pose::stride(SPEED)).rem_euclid(1.0);
    stood.toward(&pose::going(seat.look.style(), SPEED, phase, 0.0, 0.0), pose::ease(0.0, 1.0, menu.pace))
}

fn frame(d: &mut DrawList, rect: Rect, color: Color) {
    d.rect(rect, color).tag("menu", 0);
    d.rect_outline(rect, LINE).tag("menu", 0);
}

fn say(d: &mut DrawList, x: f32, y: f32, text: &str, color: Color) {
    d.text(vec2(x, y), text, color).tag("menu", 0);
}

/// A small arrow head to the left or the right.
fn head(d: &mut DrawList, rect: Rect, by: i32, color: Color) {
    let (x, y) = (rect.x + rect.w / 2.0, rect.y + rect.h / 2.0);
    let out = by as f32 * 4.0;
    d.triangle(vec2(x - out, y - 5.0), vec2(x - out, y + 5.0), vec2(x + out, y), color).tag("menu", 0);
}

/// Draws the menu of a seat over the scene, if one is open.
pub fn draw(world: &World, index: usize, d: &mut DrawList) {
    let Some(seat) = world.seat(index) else {
        return;
    };
    let Some(menu) = &seat.menu else {
        return;
    };
    match menu.thing {
        Thing::Mirror => mirror(world, seat, index, menu, d),
        Thing::Computer => computer(world, seat, menu, d),
    }
    if let Some(at) = menu.pointer {
        pointer(d, at);
    }
}

/// A small hand of its own: an arrow with a dark edge.
pub(crate) fn pointer(d: &mut DrawList, at: Vec2) {
    for (grow, color) in [(1.6, Color::hex(0x18_1c_28)), (0.0, HUD_INK)] {
        d.triangle(at + vec2(-grow, -grow * 1.6), at + vec2(-grow, 13.0 + grow), at + vec2(9.5 + grow, 9.0 + grow), color).tag("menu", 0);
    }
}

fn mirror(world: &World, seat: &Seat, index: usize, menu: &Menu, d: &mut DrawList) {
    let others = world.others(index);
    frame(d, PANEL, DARK);
    d.text_scaled(vec2(PANEL.x + 12.0, PANEL.y + 12.0), "MIRROR", 2, HUD_INK).tag("menu", 0);
    say(d, PANEL.x + 12.0, PANEL.y + 34.0, "What do you feel like today?", DIM);
    for (k, row) in Row::ALL.into_iter().enumerate() {
        let (rect, here) = (row_of(k), k == menu.row as usize);
        if here {
            d.rect(rect, LIT).tag("menu", 0);
            d.rect(Rect::new(rect.x, rect.y, 2.0, rect.h), GOLD).tag("menu", 0);
        }
        say(d, PANEL.x + 14.0, rect.y + 7.0, row.title(), if here { GOLD } else { DIM });
        let own = seat.look.get(row);
        let Some(colors) = row.colors() else {
            let name = row.names()[own];
            let x = PANEL.x + CHOICE + (NAMED - name.len() as f32 * 8.0) / 2.0;
            say(d, x, rect.y + 7.0, name, HUD_INK);
            for by in [-1, 1] {
                head(d, turner(k, by), by, if here { GOLD } else { DIM });
            }
            continue;
        };
        for (color, &(_, paint)) in colors.iter().enumerate() {
            let at = swatch(k, color);
            if color == own {
                d.rect(Rect::new(at.x - 2.0, at.y - 2.0, at.w + 4.0, at.h + 4.0), HUD_INK).tag("menu", 0);
                d.rect(Rect::new(at.x - 1.0, at.y - 1.0, at.w + 2.0, at.h + 2.0), Color::hex(0x18_1c_28)).tag("menu", 0);
            }
            d.rect(at, paint).tag("swatch", color as u32);
            d.rect_outline(at, LINE).tag("menu", 0);
            // A friend's own is not to be had.
            let mut would = seat.look;
            would.set(row, color);
            if row == Row::TopColor && would.is_as(&others) {
                d.rect(at, Color::rgba(24, 28, 40, 170)).tag("menu", 0);
                d.line(vec2(at.x + 2.0, at.y + 2.0), vec2(at.x + at.w - 3.0, at.y + at.h - 3.0), HUD_INK).tag("menu", 0);
                d.line(vec2(at.x + at.w - 3.0, at.y + 2.0), vec2(at.x + 2.0, at.y + at.h - 3.0), HUD_INK).tag("menu", 0);
            }
        }
    }
    let row = Row::ALL[menu.row as usize];
    let said = match row.colors() {
        Some(colors) => colors[seat.look.get(row)].0.to_string(),
        None => format!("{} of {}", seat.look.get(row) + 1, row.count()),
    };
    say(d, PANEL.x + PANEL.w - 12.0 - said.len() as f32 * 8.0, PANEL.y + 34.0 - 16.0, &said, GOLD);
}

fn computer(world: &World, seat: &Seat, menu: &Menu, d: &mut DrawList) {
    frame(d, DESK, SCREEN);
    d.rect(Rect::new(DESK.x, DESK.y, DESK.w, 26.0), Color::rgba(67, 134, 152, 150)).tag("menu", 0);
    say(d, DESK.x + 14.0, DESK.y + 9.0, if menu.greets { "WELCOME! LEARN THE MOVES HERE, OR JUST PLAY" } else { "TRAINING" }, HUD_INK);
    let done = seat.learnt.count_ones() as usize;
    let said = if done == COUNT { "all of them done".to_string() } else { format!("{done} of {COUNT} done") };
    say(d, DESK.x + DESK.w - 14.0 - said.len() as f32 * 8.0, DESK.y + 9.0, &said, if done > 0 { GREEN } else { DIM });
    let friends = |drill: usize| -> Vec<Color> {
        (world.seats.iter().flatten()).filter(|other| other.here && other.drill() == Some(drill as u8)).map(|other| crate::look::COLORS[other.look.get(Row::TopColor)].1).collect()
    };
    for (k, (title, _)) in ABOUT.into_iter().enumerate() {
        let (rect, here) = (listed(k), k == menu.row as usize);
        if here {
            d.rect(rect, LIT).tag("menu", 0);
            d.rect(Rect::new(rect.x, rect.y, 2.0, rect.h), GOLD).tag("menu", 0);
        }
        let y = rect.y + 5.0;
        // A box, ticked once it is done.
        d.rect_outline(Rect::new(rect.x + 8.0, y - 1.0, 10.0, 10.0), if here { GOLD } else { DIM }).tag("menu", 0);
        if seat.learnt >> k & 1 == 1 {
            d.stroke(&[vec2(rect.x + 10.0, y + 3.5), vec2(rect.x + 12.5, y + 6.5), vec2(rect.x + 18.5, y - 2.0)], 2.0, GREEN).tag("tick", k as u32);
        }
        say(d, rect.x + 28.0, y, title, if here { GOLD } else { HUD_INK });
        for (n, color) in friends(k).into_iter().enumerate() {
            d.rect(Rect::new(rect.x + rect.w - 12.0 - 11.0 * n as f32, y, 8.0, 8.0), color).tag("friend", k as u32);
        }
    }
    let k = menu.row as usize;
    let x = GO.x;
    d.rect(Rect::new(x - 14.0, DESK.y + 38.0, 1.0, DESK.h - 52.0), LINE).tag("menu", 0);
    if menu.greets {
        let plays = menu.row == PLAYS;
        button(d, TRAIN, if plays { "" } else { "{a}" }, "START TRAINING", !plays, menu.hit() == Some(Hit::Go));
        button(d, PLAY, "{b}", "JUST PLAY", plays, menu.hit() == Some(Hit::Play));
        if plays {
            d.text_scaled(vec2(x, DESK.y + 42.0), "Just play", 2, HUD_INK).tag("menu", 0);
            for (n, line) in rows(OUT_THERE, 30).iter().enumerate() {
                say(d, x, DESK.y + 72.0 + 12.0 * n as f32, line, HUD_INK);
            }
            return;
        }
    }
    d.text_scaled(vec2(x, DESK.y + 42.0), ABOUT[k].0, 2, HUD_INK).tag("menu", 0);
    let mut y = DESK.y + 72.0;
    for line in rows(ABOUT[k].1, 30) {
        say(d, x, y, &line, HUD_INK);
        y += 12.0;
    }
    y += 10.0;
    let count = drill::LESSONS[k].steps.len();
    say(d, x, y, &format!("{count} things to try"), DIM);
    let there = friends(k).len();
    if there > 0 {
        let who = if there == 1 { "A friend is there now".to_string() } else { format!("{there} friends are there now") };
        say(d, x, y + 14.0, &who, GOLD);
    } else if seat.learnt >> k & 1 == 1 {
        say(d, x, y + 14.0, "Done, and there to do again", GREEN);
    }
    if menu.greets {
        return;
    }
    let lit = menu.hit() == Some(Hit::Go);
    d.rect(GO, if lit { Color::hex(0xf4_c0_48) } else { GOLD }).tag("menu", 1);
    let word = "GO THERE";
    d.text(vec2(GO.x + (GO.w - word.len() as f32 * 8.0) / 2.0, GO.y + 11.0), word, Color::hex(0x1a_1c_2c)).tag("menu", 1);
}

/// What is said of going straight out.
const OUT_THERE: &str = "The whole city is out of the door. This computer stays here at home, under the beds, for whenever you want it, and the mirror across the room is for outfits.";

/// A button with what to press for it at its left, if anything is, filled for the one that is picked.
fn button(d: &mut DrawList, rect: Rect, key: &str, word: &str, picked: bool, lit: bool) {
    let ink = if picked || lit { Color::hex(0x1a_1c_2c) } else { HUD_INK };
    d.rect(rect, if lit { Color::hex(0xf4_c0_48) } else if picked { GOLD } else { Color::rgba(255, 244, 216, 26) }).tag("menu", 1);
    d.rect_outline(rect, if picked || lit { GOLD } else { DIM }).tag("menu", 1);
    d.text(vec2(rect.x + (rect.w - word.len() as f32 * 8.0) / 2.0, rect.y + 11.0), word, ink).tag("menu", 1);
    if key.is_empty() {
        return;
    }
    let cap = Rect::new(rect.x + 8.0, rect.y + 6.0, 10.0 + buttons_named().shown_len(key) as f32 * 8.0, rect.h - 12.0);
    d.rect(cap, Color::rgba(24, 28, 40, 226)).tag("menu", 1);
    d.text(vec2(cap.x + 5.0, rect.y + 11.0), key, HUD_INK).tag("menu", 1);
}

/// What the buttons do in a menu. `gone` is whether some hints of the island are, so that the
/// computer has them back.
pub fn hints(menu: &Menu, gone: bool) -> Vec<Hint> {
    let mut hints = vec![Hint::key("^v", "choose")];
    if menu.greets {
        if menu.row != PLAYS {
            hints.push(Hint::key(buttons::A, "start training"));
        }
        hints.extend([Hint::key(buttons::B, "just play"), Hint::note("or point and click")]);
        return hints;
    }
    match menu.thing {
        Thing::Mirror => hints.push(Hint::key("<>", "change")),
        Thing::Computer => hints.push(Hint::key(buttons::A, "go there")),
    }
    hints.push(Hint::note("or point and click"));
    if gone && menu.thing == Thing::Computer {
        hints.push(Hint::key("{ledges}", "show all hints again"));
    }
    hints.push(Hint::key("{use}", "done"));
    hints
}

/// A sign over what one has not used yet at home, for their eyes alone, from anywhere in the
/// room: at `tick` of the game it goes up and down a little. Where it is out of the picture its
/// name is at the side one turns to for it, `row` of them down.
fn sign(d: &mut DrawList, thing: Thing, camera: &Camera3, tick: u32, row: usize) {
    const HIGH: f32 = 17.0;
    let word = match thing {
        Thing::Mirror => "OUTFITS",
        Thing::Computer => "TRAINING",
    };
    let wide = word.len() as f32 * 8.0 + 14.0;
    let plate = |d: &mut DrawList, x: f32, y: f32, wide: f32| {
        d.rect(Rect::new(x - 1.0, y - 1.0, wide + 2.0, HIGH + 2.0), DARK).tag("sign", thing as u32);
        d.rect(Rect::new(x, y, wide, HIGH), GOLD).tag("sign", thing as u32);
    };
    let points = |d: &mut DrawList, at: Vec2, to: Vec2| {
        let aside = to.perpendicular() * 5.0;
        d.triangle(at + aside, at - aside, at + to * 7.0, GOLD).tag("sign", thing as u32);
    };
    let ink = Color::hex(0x1a_1c_2c);
    let half = wide / 2.0;
    let seen = camera.project(thing.middle(), crate::CANVAS_SIZE).filter(|at| (half + 8.0..632.0 - half).contains(&at.x) && (34.0..322.0).contains(&at.y));
    if let Some(at) = seen {
        let y = at.y - 26.0 + 2.0 * trig::sin(tick as f32 * 0.07);
        plate(d, at.x - half, y, wide);
        points(d, vec2(at.x, y + HIGH), vec2(0.0, 1.0));
        d.text(vec2(at.x - half + 7.0, y + 5.0), word, ink).tag("sign", thing as u32);
        return;
    }
    let (ahead, to) = ((camera.at - camera.from).ground(), (thing.middle() - camera.from).ground());
    let side = if ahead.perpendicular().dot(to) < 0.0 { -1.0 } else { 1.0 };
    let (long, y) = (wide + 8.0, 150.0 + 26.0 * row as f32);
    let x = if side < 0.0 { 14.0 } else { 626.0 - long };
    plate(d, x, y, long);
    points(d, vec2(if side < 0.0 { x } else { x + long }, y + HIGH / 2.0), vec2(side, 0.0));
    d.text(vec2(x + 11.0, y + 5.0), word, ink).tag("sign", thing as u32);
}

/// What is said over the picture of one who is in no menu: the signs over what they have not
/// used yet at home, what to do at a drill, and whether to go home.
pub fn told(seat: &Seat, camera: &Camera3, tick: u32, d: &mut DrawList) {
    let middle = |d: &mut DrawList, y: f32, text: &str, color: Color| {
        let wide = buttons_named().shown_len(text) as f32 * 8.0;
        d.rect(Rect::new(320.0 - wide / 2.0 - 8.0, y - 5.0, wide + 16.0, 18.0), DARK).tag("told", 0);
        d.text(vec2(320.0 - wide / 2.0, y), text, color).tag("told", 0);
    };
    if let Some(run) = &seat.run {
        card(seat, run, d);
        return;
    }
    if seat.asks > 0 {
        middle(d, 300.0, "{home} again to go home", GOLD);
    }
    if !home::inside(seat.runner.pos) {
        return;
    }
    let near = seat.near();
    for (row, thing) in Thing::ALL.into_iter().enumerate() {
        if near != Some(thing) && seat.phone.is_none() && !seat.knows(thing) {
            sign(d, thing, camera, tick, row);
        }
    }
    match near {
        Some(Thing::Mirror) => middle(d, 300.0, "{use} to change what you wear", GOLD),
        Some(Thing::Computer) => middle(d, 300.0, "{use} to pick a training place", GOLD),
        None => {}
    }
}

/// How many letters a line of the card has.
const CARD: usize = 52;

fn card(seat: &Seat, run: &drill::Run, d: &mut DrawList) {
    let k = usize::from(run.drill);
    let wide = CARD as f32 * 8.0 + 24.0;
    let x = 320.0 - wide / 2.0;
    let mut lines: Vec<(String, Color)> = Vec::new();
    let count = drill::LESSONS[k].steps.len();
    let right = if run.done.is_some() {
        let done = seat.learnt.count_ones();
        lines.push((if done as usize == COUNT { "That was the last of them. All done!".into() } else { format!("Done! That makes {done} of {COUNT}.") }, GREEN));
        let on = if k + 1 < COUNT { format!("{{use}} for the next, {}. {{home}} goes home.", ABOUT[k + 1].0.to_lowercase()) } else { "{use} or {home} goes home.".into() };
        lines.push((on, HUD_INK));
        format!("{count} of {count}")
    } else {
        if let Some(now) = run.lessons.now(run.lesson()) {
            lines.extend(rows(now.step.text, CARD).into_iter().map(|line| (line, HUD_INK)));
        }
        if run.said > 0 && run.missed != 0 {
            let words: Vec<&str> = (drill::did::WORDS.iter()).filter(|(bit, _)| run.missed & bit != 0).map(|(_, word)| *word).collect();
            lines.push((format!("Once more, with {}.", words.join(" and ")), GOLD));
        }
        format!("{} of {count}", run.at() + 1)
    };
    d.rect(Rect::new(x, 8.0, wide, 26.0 + lines.len() as f32 * 12.0), DARK).tag("told", 0);
    d.rect(Rect::new(x, 8.0, 3.0, 26.0 + lines.len() as f32 * 12.0), GOLD).tag("told", 0);
    d.text(vec2(x + 12.0, 14.0), ABOUT[k].0.to_uppercase(), GOLD).tag("told", 0);
    d.text(vec2(x + wide - 12.0 - right.len() as f32 * 8.0, 14.0), right, DIM).tag("told", 0);
    for (n, (line, color)) in lines.into_iter().enumerate() {
        d.text(vec2(x + 12.0, 28.0 + 12.0 * n as f32), line, color).tag("told", 0);
    }
}

/// The looks of the others who are here.
impl World {
    pub fn others(&self, index: usize) -> Vec<Look> {
        (0..SEATS).filter(|other| *other != index).filter_map(|other| self.seat(other)).filter(|other| other.here).map(|other| other.look).collect()
    }
}
