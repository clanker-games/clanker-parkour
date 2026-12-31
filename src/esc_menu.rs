//! The menu Esc opens (the engine's A201), as the owner picked it on 2026-12-31: the runner's own
//! phone, nearer than when they look at it in the game. Its rows are the phone's apps, what is on
//! the radio is under them, and beside it are their best times. `src/menu.rs` is other menus, the
//! mirror's and the computer's.

use engine::prelude::*;
use engine::{Added, FIGTREE, FIGTREE_BOLD, Face};

use crate::areas::Area;
use crate::drill::ABOUT;
use crate::flags;
use crate::home;
use crate::race::{Course, called, clock};
use crate::{Seat, World};

const CASE: Color = Color::hex(0x141620);
const NIGHT: Color = Color::hex(0x1e2436);
const PANEL: Color = Color::hex(0x2a3248);
const DIM: Color = Color::hex(0xa8a6b4);
const PALE: Color = Color::hex(0xd8d6e0);
const GOLD: Color = Color::hex(0xe5aa22);
const INK: Color = Color::hex(0xfff4d8);
const DARK: Color = Color::hex(0x1a1c2c);
const TEAL: Color = Color::hex(0x438698);
const ORANGE: Color = Color::hex(0xe06f35);
const BRICK: Color = Color::hex(0xab5a4c);
const BLUE: Color = Color::hex(0x3d72c4);
const GREEN: Color = Color::hex(0x86a855);
const GRAY: Color = Color::hex(0x6d7480);
const WARNS: Color = Color::hex(0xff8678);
const SHADOW: Color = Color::rgba(0, 0, 0, 110);
const CARD: Color = Color::rgba(20, 22, 32, 235);

/// The phone as it is before it leans, and its glass.
const PHONE: Rect = Rect::new(75.0, 7.0, 235.0, 346.0);
const GLASS: Rect = Rect::new(82.0, 14.0, 221.0, 332.0);
/// How far it leans, in radians, about its middle. The rows lean with it, by less than what is
/// free over and under a row's words, so a word is always where the mouse finds its row.
const LEANS: f32 = -0.02618;
const MIDDLE: Vec2 = Vec2 { x: 192.5, y: 180.0 };
/// The title, and the most room there is for it.
const TITLE: Vec2 = Vec2 { x: 97.0, y: 43.0 };
const TITLE_SIZE: f32 = 36.0;
const TITLE_WIDE: f32 = 191.0;
/// Under the rows: what is on the radio, or what the menu has to say.
pub const WIDGET: Rect = Rect::new(91.0, 271.0, 203.0, 62.0);

/// The panel of times, which does not lean, and how many it has room for.
pub const TIMES: Rect = Rect::new(362.0, 75.0, 235.0, 209.0);
pub const SHOWN: usize = 4;

/// The colors of the engine's own panels, and where the rows are.
pub const LOOK: MenuLook = MenuLook {
    font: MenuFont::Smooth,
    back: 0x1e2436,
    row: 0x2a3248,
    chosen: 0x3a4664,
    edge: 0xe5aa22,
    ink: 0xfff4d8,
    dim: 0xa8a6b4,
    warn: 0xff8678,
    rows: Some(MenuRows { at: (91.0, 90.0), wide: 203.0, pitch: 43.0, gap: 5.0, foot: 268.0 }),
};

/// The outline of a rect with round corners.
fn rounded(rect: Rect, radius: f32) -> Vec<Vec2> {
    const STEPS: u32 = 8;
    let r = radius.min(rect.w / 2.0).min(rect.h / 2.0);
    let quarter = std::f32::consts::FRAC_PI_2;
    let corners = [
        (rect.right() - r, rect.y + r),
        (rect.right() - r, rect.bottom() - r),
        (rect.x + r, rect.bottom() - r),
        (rect.x + r, rect.y + r),
    ];
    let mut points = Vec::new();
    for (corner, (x, y)) in corners.into_iter().enumerate() {
        for step in 0..=STEPS {
            let turn = quarter * (corner as f32 - 1.0 + step as f32 / STEPS as f32);
            points.push(vec2(x, y) + Vec2::from_angle(turn) * r);
        }
    }
    points
}

/// Draws on the phone, which leans.
struct Leaning<'a> {
    d: &'a mut DrawList,
}

impl Leaning<'_> {
    fn at(point: Vec2) -> Vec2 {
        let (sin, cos) = trig::sin_cos(LEANS);
        let off = point - MIDDLE;
        MIDDLE + vec2(off.x * cos - off.y * sin, off.x * sin + off.y * cos)
    }

    fn poly(&mut self, points: &[Vec2], color: Color) -> Added<'_> {
        let points: Vec<Vec2> = points.iter().map(|point| Leaning::at(*point)).collect();
        self.d.polygon(&points, color)
    }

    fn round(&mut self, rect: Rect, radius: f32, color: Color) {
        self.poly(&rounded(rect, radius), color);
    }

    fn rect(&mut self, rect: Rect, color: Color) {
        self.poly(&[vec2(rect.x, rect.y), vec2(rect.right(), rect.y), vec2(rect.right(), rect.bottom()), vec2(rect.x, rect.bottom())], color);
    }

    fn disc(&mut self, at: Vec2, radius: f32, color: Color) {
        self.d.ellipse(Leaning::at(at), radius, radius, color);
    }

    fn stroke(&mut self, points: &[Vec2], wide: f32, color: Color) {
        let points: Vec<Vec2> = points.iter().map(|point| Leaning::at(*point)).collect();
        self.d.stroke(&points, wide, color);
    }

    /// `words` from `at` or, with `right`, up to it.
    fn words(&mut self, at: Vec2, words: &str, size: f32, color: Color, (bold, right): (bool, bool)) {
        let at = if right { at - vec2(width(words, size, bold), 0.0) } else { at };
        let mut straight = DrawList::new();
        if bold {
            straight.bold_words(at, words, size, color);
        } else {
            straight.words(at, words, size, color);
        }
        for command in straight.commands() {
            if let Op::Polygon { points, .. } = &command.op {
                self.poly(points, color).tag("menu_word", 0);
            }
        }
    }
}

fn width(words: &str, size: f32, bold: bool) -> f32 {
    let face: &Face = if bold { &FIGTREE_BOLD } else { &FIGTREE };
    face.width(words, size)
}

/// The largest size up to `size` at which `words` are no wider than `room`.
fn fitted(words: &str, size: f32, room: f32, bold: bool) -> f32 {
    size * (room / width(words, size, bold).max(1.0)).min(1.0)
}

/// `NIGHT DRIVE` as `Night Drive`.
fn quiet(title: &str) -> String {
    let mut first = true;
    let mut said = String::new();
    for letter in title.chars() {
        said.push(if first { letter } else { letter.to_ascii_lowercase() });
        first = !letter.is_alphanumeric();
    }
    said
}

/// Where a player is, as the phone says it at its top: their training place, home, or the place of
/// the city.
pub fn place(seat: &Seat) -> &'static str {
    let at = seat.runner.pos;
    match &seat.run {
        Some(run) => ABOUT[usize::from(run.drill)].0,
        None if Area::at_place(at).is_none() && home::inside(at) => "Home",
        None => called(at),
    }
}

/// A line of the times: the race, its color, and their own best at it if they have run it.
#[derive(Clone, Debug, PartialEq)]
pub struct Time {
    pub title: String,
    pub color: Color,
    pub best: Option<String>,
}

/// The races a player has a time at, the one they are in first and the planted before the island's
/// own, and then others to try, as many as there is room for.
pub fn times(world: &World, seat: &Seat) -> Vec<Time> {
    let races = &world.races;
    let own = |course: Course| races.runs(course).iter().find(|run| run.who == seat.who);
    let now = seat.racing.as_ref().and_then(|racing| racing.course);
    let mut all = races.all();
    all.retain(|course| !races.is_lost(*course));
    all.sort_by_key(|course| (Some(*course) != now, own(*course).is_none()));
    let paints = [GOLD, ORANGE, BRICK, GREEN];
    (all.into_iter().take(SHOWN).zip(paints))
        .map(|(course, paint)| Time {
            title: races.title(course),
            color: races.top(course).map_or(paint, |top| flags::color(Some(top))),
            best: own(course).map(|run| if run.old { format!("{}, old", clock(run.steps)) } else { clock(run.steps) }),
        })
        .collect()
}

/// What is on the radio: the station, and where it is on the dial with what it plays.
pub fn on_air(seat: &Seat) -> Option<(String, String)> {
    seat.radio.station().map(|station| (quiet(station.title), format!("{}  {}", station.dial, station.plays)))
}

/// The color of a row's app.
fn app(words: &str) -> Color {
    match words {
        "Resume" | "Back" => ORANGE,
        "World" | "Music" => TEAL,
        "Sound" => BLUE,
        "Effects" => GREEN,
        "Exit" | "Leave" | "Quit to title" | "Sure?" => BRICK,
        _ => GRAY,
    }
}

/// The picture of a row's app in a square of `side` about `at`, on `ground`.
fn icon(d: &mut Leaning, words: &str, at: Vec2, side: f32, (ink, ground): (Color, Color)) {
    // The picture is drawn in a square of 52, as the pick was.
    let u = side / 52.0;
    let p = |x: f32, y: f32| at + vec2(x, y) * u;
    let bar = |x: f32, y: f32, w: f32, h: f32| Rect::new(at.x + x * u, at.y + y * u, w * u, h * u);
    let ring = |d: &mut Leaning, wide: f32, high: f32| {
        let round: Vec<Vec2> = (0..=24).map(|k| Vec2::from_angle(std::f32::consts::TAU * k as f32 / 24.0)).map(|way| p(way.x * wide, way.y * high)).collect();
        d.stroke(&round, 4.0 * u, ink);
    };
    match words {
        "Resume" => {
            d.poly(&[p(-10.0, -15.0), p(16.0, 0.0), p(-10.0, 15.0)], ink);
        }
        "World" => {
            ring(d, 15.0, 15.0);
            ring(d, 6.5, 15.0);
            d.rect(bar(-15.0, -2.0, 30.0, 4.0), ink);
        }
        "Settings" => {
            for (row, knob) in [8.0, -7.0, 4.0].into_iter().enumerate() {
                let y = -11.0 + row as f32 * 11.0;
                d.rect(bar(-16.0, y - 2.0, 32.0, 4.0), ink);
                d.disc(p(knob, y), 5.5 * u, ink);
            }
        }
        "Sound" => {
            d.poly(&[p(-16.0, -6.0), p(-9.0, -6.0), p(1.0, -15.0), p(1.0, 15.0), p(-9.0, 6.0), p(-16.0, 6.0)], ink);
            for far in [8.0, 16.0] {
                let arc: Vec<Vec2> = (-4..=4).map(|k| Vec2::from_angle(0.75 * k as f32 / 4.0) * far).map(|way| p(way.x + 1.0, way.y)).collect();
                d.stroke(&arc, 4.0 * u, ink);
            }
        }
        "Music" => {
            d.rect(bar(-7.0, -15.0, 4.0, 26.0), ink);
            d.rect(bar(10.0, -15.0, 4.0, 22.0), ink);
            d.rect(bar(-7.0, -15.0, 21.0, 7.0), ink);
            d.disc(p(-9.0, 11.0), 6.0 * u, ink);
            d.disc(p(8.0, 7.0), 6.0 * u, ink);
        }
        "Effects" => {
            let star: Vec<Vec2> = (0..8).map(|k| Vec2::from_angle(std::f32::consts::FRAC_PI_4 * k as f32) * if k % 2 == 0 { 18.0 } else { 5.5 }).map(|way| p(way.x, way.y)).collect();
            d.poly(&star, ink);
        }
        "Controls" => {
            d.round(bar(-6.0, -17.0, 12.0, 34.0), 3.0 * u, ink);
            d.round(bar(-17.0, -6.0, 34.0, 12.0), 3.0 * u, ink);
            d.disc(at, 3.5 * u, ground);
        }
        "Back" => {
            d.stroke(&[p(14.0, 0.0), p(-13.0, 0.0)], 6.0 * u, ink);
            d.stroke(&[p(-3.0, -11.0), p(-14.0, 0.0), p(-3.0, 11.0)], 6.0 * u, ink);
        }
        "Exit" | "Leave" | "Quit to title" | "Sure?" => {
            d.stroke(&[p(-10.0, -10.0), p(10.0, 10.0)], 6.0 * u, ink);
            d.stroke(&[p(10.0, -10.0), p(-10.0, 10.0)], 6.0 * u, ink);
        }
        _ => d.disc(at, 9.0 * u, ink),
    }
}

/// The phone's own things: its case, its glass and its battery.
fn case(d: &mut Leaning) {
    d.round(Rect::new(PHONE.x + 5.0, PHONE.y + 7.0, PHONE.w, PHONE.h), 24.0, SHADOW);
    d.round(PHONE, 24.0, CASE);
    d.round(GLASS, 18.0, NIGHT);
    d.round(Rect::new(MIDDLE.x - 26.0, PHONE.y + 12.0, 52.0, 7.0), 3.5, CASE);
    let battery = Rect::new(PHONE.right() - 43.0, PHONE.y + 21.0, 21.0, 10.0);
    d.round(battery, 2.5, DIM);
    d.round(Rect::new(battery.x + 1.5, battery.y + 1.5, 13.0, 7.0), 1.5, GREEN);
    d.rect(Rect::new(battery.right() + 0.5, battery.y + 3.0, 2.0, 4.0), DIM);
}

/// The title on one line, or on two when one would be small.
fn title(d: &mut Leaning, title: &str) {
    let one = fitted(title, TITLE_SIZE, TITLE_WIDE, true);
    let two = |part: &str| fitted(part, 21.0, TITLE_WIDE, true);
    let cuts = title.match_indices(' ').map(|(at, _)| (&title[..at], &title[at + 1..]));
    // The break that leaves the longer line shortest.
    let cut = cuts.map(|(a, b)| (two(a).min(two(b)), a, b)).max_by(|a, b| a.0.total_cmp(&b.0));
    let middle = TITLE.y + TITLE_SIZE / 2.0;
    match cut {
        Some((size, a, b)) if one < 18.0 && size > one => {
            d.words(vec2(TITLE.x, middle - size), a, size, INK, (true, false));
            d.words(vec2(TITLE.x, middle), b, size, INK, (true, false));
        }
        _ => d.words(vec2(TITLE.x, middle - one / 2.0), title, one, INK, (true, false)),
    }
}

fn row(d: &mut Leaning, row: &MenuRow) {
    let [x, y, w, h] = row.at;
    let words = row.words.as_str();
    let (ground, ink) = if row.chosen { (GOLD, DARK) } else { (PANEL, INK) };
    let middle = y + h / 2.0;
    d.round(Rect::new(x, y, w, h), 9.0, ground);

    let side = h * 0.69;
    let from = x + (h - side) / 2.0;
    let box_ground = if row.chosen { DARK } else { app(words) };
    d.round(Rect::new(from, middle - side / 2.0, side, side), side / 4.0, box_ground);
    icon(d, words, vec2(from + side / 2.0, middle), side, (if row.chosen { GOLD } else { INK }, box_ground));

    let (left, right) = (from + side + 10.0, x + w - 10.0);
    let size = (h * 0.68).min(23.0);
    let mut room = right - left;
    if let Some(value) = &row.value {
        let value = format!("< {value} >");
        let size = size * 0.8;
        d.words(vec2(right, middle - size / 2.0), &value, size, ink, (true, true));
        room -= width(&value, size, true) + 6.0;
    }
    let size = fitted(words, size, room, true);
    d.words(vec2(left, middle - size / 2.0), words, size, ink, (true, false));
}

/// What is on the radio, its bars as high as in the phone in the game, or what the menu says.
fn widget(d: &mut Leaning, seat: &Seat, tick: u32, note: Option<&(String, bool)>) {
    let (left, middle) = (WIDGET.x + 12.0, WIDGET.y + WIDGET.h / 2.0);
    d.round(WIDGET, 9.0, PANEL);
    if let Some((note, warns)) = note {
        let color = if *warns { WARNS } else { GREEN };
        d.disc(vec2(left + 8.0, middle), 8.0, color);
        let mark = vec2(left + 8.0, middle);
        if *warns {
            d.stroke(&[mark + vec2(0.0, -4.0), mark + vec2(0.0, 0.8)], 2.2, PANEL);
            d.disc(mark + vec2(0.0, 4.2), 1.3, PANEL);
        } else {
            d.stroke(&[mark + vec2(-3.6, 0.2), mark + vec2(-1.0, 2.8), mark + vec2(3.8, -2.8)], 2.0, PANEL);
        }
        let size = fitted(note, 17.0, WIDGET.right() - 10.0 - left - 24.0, true);
        d.words(vec2(left + 24.0, middle - size / 2.0), note, size, INK, (true, false));
        return;
    }
    let Some((title, plays)) = on_air(seat) else {
        d.words(vec2(left, middle - 9.0), "Radio off", 18.0, DIM, (true, false));
        return;
    };
    let color = seat.radio.station().map_or(DIM, |station| station.color);
    d.words(vec2(left, WIDGET.y + 8.0), &title, 18.0, INK, (true, false));
    d.words(vec2(left, WIDGET.y + 33.0), &plays, 15.0, color, (false, false));
    for bar in 0..6u32 {
        let beat = trig::sin(tick as f32 * (0.13 + 0.031 * bar as f32) + bar as f32 * 1.9 + 0.8).abs();
        let high = 6.0 + 32.0 * beat * seat.radio.level().clamp(0.15, 1.0).sqrt();
        d.rect(Rect::new(WIDGET.right() - 54.0 + 7.5 * bar as f32, WIDGET.bottom() - 11.0 - high, 5.0, high), color);
    }
}

fn best_times(d: &mut DrawList, times: &[Time]) {
    d.round_rect(TIMES, 12.0, CARD);
    let (left, right) = (TIMES.x + 16.0, TIMES.right() - 14.0);
    d.bold_words(vec2(left, TIMES.y + 10.0), "Best times", 22.0, INK);
    for (line, time) in times.iter().enumerate() {
        let y = TIMES.y + 48.0 + line as f32 * 39.0;
        d.polygon(&[vec2(left, y), vec2(left + 3.0, y), vec2(left + 3.0, y + 28.0), vec2(left, y + 28.0)], time.color);
        let middle = y + 14.0;
        let wide = match &time.best {
            Some(best) => {
                let wide = bold_width(best, 19.0);
                d.bold_words(vec2(right - wide, middle - 9.5), best, 19.0, INK);
                wide
            }
            None => {
                let wide = words_width("no time yet", 13.0);
                d.words(vec2(right - wide, middle - 6.5), "no time yet", 13.0, DIM);
                wide
            }
        };
        let size = fitted(&time.title, 15.5, right - wide - 8.0 - left - 11.0, false);
        d.words(vec2(left + 11.0, middle - size / 2.0), &time.title, size, PALE);
    }
}

/// Draws the menu of player `index`.
pub fn draw(world: &World, index: usize, menu: &MenuView, d: &mut DrawList) {
    let Some(seat) = world.seat(index) else {
        return;
    };
    let mut phone = Leaning { d };
    case(&mut phone);
    phone.words(vec2(TITLE.x, PHONE.y + 19.0), place(seat), 13.0, DIM, (false, false));
    title(&mut phone, &menu.title);
    for each in &menu.rows {
        row(&mut phone, each);
    }
    widget(&mut phone, seat, world.tick, menu.note.as_ref());
    best_times(d, &times(world, seat));
}
