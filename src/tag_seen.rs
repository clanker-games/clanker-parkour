//! What is seen of tag, `src/tag.rs`: a mark over the one who is it and a ring round them, what
//! a player is told in a round, the table at its end, and the page of the phone. Its arrows,
//! names, cards and news are those of races, `src/flags.rs`. Nothing here is state and no move
//! reads it.

use engine::prelude::*;

use crate::drill::arrow_of;
use crate::flags::{Cloth, UNDER_TOLD, called, card, color, pointer, told_new};
use crate::menu::GREEN;
use crate::phone::{self, DIM, FAINT, GOLD, LIT, PANEL, Phone, SCREEN, long_at, press_at, round as rounded};
use crate::race::clock;
use crate::tag::{Ask, FREE, HELD, MINUTES, Player, Round, TOLD, What, asks};
use crate::{CANVAS_SIZE, HUD_INK, Seat, View, World, thumb};

/// The color of being it, which no top has.
const HOT: Color = Color::hex(0xff_3d_6e);
/// The mark over the one who is it is as large in the picture from anywhere further off than
/// a third of this, so that it is seen from all over and is in no one's way who is beside them.
const LARGER: f32 = 110.0;
/// Nearer than this the one who is it is a warning, in units: 12 meters.
const NEAR: f32 = 96.0;
/// How far over the feet that mark is, and the one that is seen through walls.
const OVER: f32 = 19.0;
const HIGH: f32 = 32.0;
/// How wide the edge of the picture is that says so.
const EDGE: f32 = 4.0;

/// A name in the middle of a line.
fn small(name: &str) -> String {
    if name == "You" { "you".into() } else { name.into() }
}

/// Who is it, as the one who asks calls them.
fn is_it(name: &str) -> String {
    if name == "You" { "You are it".into() } else { format!("{name} is it") }
}

/// The seconds of so many steps, up to the next.
fn seconds(steps: u32) -> u32 {
    steps.div_ceil(60)
}

/// A time that is left, as 1:05, up to the next second.
fn left(steps: u32) -> String {
    let seconds = seconds(steps);
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

/// Draws the mark of the one who is it in the scene, for seat `index`, who looks from `eye`.
/// One's own is only the ring, and not in a view through one's own eyes.
pub fn draw(d: &mut DrawList, world: &World, index: usize, eye: Vec3) {
    let Some(round) = world.tag.as_ref().filter(|round| round.on()) else {
        return;
    };
    let it = usize::from(round.it);
    let Some(own) = world.seat(it).filter(|own| own.run.is_none()) else {
        return;
    };
    let at = own.runner.shown();
    if it != index || own.view == View::Behind {
        ring(d, at, world.tick);
    }
    if it != index {
        let scale = ((at - eye).length() / LARGER).clamp(0.33, 6.0);
        arrow_of(d, at + vec3(0.0, 0.0, OVER), world.tick, (HOT, scale), "it");
    }
}

/// A ring of short bars that turns round their feet.
fn ring(d: &mut DrawList, at: Vec3, tick: u32) {
    const BARS: u32 = 8;
    for k in 0..BARS {
        let turn = tick as f32 * 0.02 + k as f32 * std::f32::consts::TAU / BARS as f32;
        let out = Vec2::from_angle(turn) * 6.0;
        d.block(at + out.at_height(0.4), vec3(0.7, 3.0, 0.5), HOT).turn(turn).no_shadow().shine(1.0).tag("it", 0);
    }
}

/// The edge of the picture in the color of being it.
fn edge(d: &mut DrawList, alpha: f32) {
    let (w, h) = (CANVAS_SIZE.0 as f32, CANVAS_SIZE.1 as f32);
    let paint = Color::rgba(HOT.r, HOT.g, HOT.b, (alpha * 255.0) as u8);
    for rect in [Rect::new(0.0, 0.0, w, EDGE), Rect::new(0.0, h - EDGE, w, EDGE), Rect::new(0.0, EDGE, EDGE, h - EDGE * 2.0), Rect::new(w - EDGE, EDGE, EDGE, h - EDGE * 2.0)] {
        d.rect(rect, paint).tag("it_edge", 0);
    }
}

/// What is told of a round over the picture of one who is in it.
pub fn told(world: &World, index: usize, camera: &Camera3, d: &mut DrawList) {
    let Some(own) = world.seat(index).filter(|own| own.run.is_none() && own.racing.is_none()) else {
        return;
    };
    let Some(round) = world.tag.as_ref().filter(|round| round.has(index, own.who)) else {
        return;
    };
    if !round.on() {
        table(round, own, d);
        return;
    }
    let it = round.is_it(index);
    let who = round.players.iter().find(|player| player.seat == round.it).map_or("", |player| called(player.who, player.top, own.who));
    // The seconds until something is allowed, in large.
    let count = |to: u32| seconds(to - round.since).to_string();
    if it {
        edge(d, 0.85);
    }
    if !round.counts() {
        let (large, line) = match () {
            () if round.holds(index) => (count(HELD), "You are it. They get a head start.".to_string()),
            () if it => ("GO!".to_string(), format!("A touch counts in {}", count(FREE))),
            () => (count(FREE), format!("{who} is it. Get away!")),
        };
        card(d, Some((&large, if it { HOT } else { GOLD })), &[(line, HUD_INK)]);
        if let Some((_, _, at)) = round.sought(index, &world.seats).filter(|_| !it) {
            pointer(d, own, camera, (at, HIGH), HOT, Cloth::Plain, UNDER_TOLD);
        }
        return;
    }
    let Some((other, off, at)) = round.sought(index, &world.seats) else {
        return;
    };
    let away = off / 8.0;
    if it {
        let name = called(other.who, other.top, own.who);
        // Why a touch is none for a moment.
        let said = match () {
            () if round.waits > 0 => format!("a touch counts in {}", seconds(round.waits)),
            () if other.safe > 0 => format!("{name} is safe for {}", seconds(other.safe)),
            () => format!("{name} is {away:.0}m away"),
        };
        card(d, Some(("YOU ARE IT", HOT)), &[(format!("{} left, {said}", left(round.left())), HUD_INK)]);
    } else {
        let safe = round.safe(index);
        let near = off < NEAR && safe == 0;
        if near {
            // Quicker and brighter the nearer they are.
            let close = 1.0 - off / NEAR;
            let beat = trig::sin(world.tick as f32 * 0.16).abs();
            edge(d, (0.15 + 0.45 * close) * (0.4 + 0.6 * beat));
        }
        let time = left(round.left());
        let line = match () {
            () if safe > 0 => (format!("{who} is it, you are safe for {}", seconds(safe)), GREEN),
            () if near => (format!("{who} is it, only {away:.0}m away!"), HOT),
            () => (format!("{who} is it, {away:.0}m away"), HUD_INK),
        };
        card(d, Some((&time, HUD_INK)), &[line]);
    }
    pointer(d, own, camera, (at, HIGH), if it { color(Some(other.top)) } else { HOT }, Cloth::Plain, UNDER_TOLD);
}

/// What the end of a round is called for one who was in it.
fn verdict(round: &Round, own: u32) -> (String, Color) {
    let winners = round.winners();
    match winners[..] {
        [] => ("Round over".into(), HUD_INK),
        _ if winners.iter().any(|player| player.who == own) => ("You win!".into(), GREEN),
        [one] => (format!("{} wins", called(one.who, one.top, own)), GOLD),
        _ => ("A tie".into(), GOLD),
    }
}

/// The table at the end: who has been it for how long, the least first.
fn table(round: &Round, own: &Seat, d: &mut DrawList) {
    let (title, paint) = verdict(round, own.who);
    let table = round.table();
    let mut lines: Vec<(String, Color)> = (table.iter())
        .map(|player| {
            let place = table.iter().filter(|other| other.steps < player.steps).count() + 1;
            let line = format!("{place}  {:<8} it for {:>7}", called(player.who, player.top, own.who), clock(player.steps));
            (line, if player.who == own.who { GOLD } else { HUD_INK })
        })
        .collect();
    if table.len() < 2 {
        lines.push(("No one is left to play with.".into(), DIM));
    } else if round.settled() {
        lines.push((format!("{} for another round", phone::called(own)), DIM));
    }
    card(d, Some((&title, paint)), &lines);
}

/// What is new of a round, for those in it, and for the rest that there is one. Says how many
/// there were.
pub fn news(world: &World, index: usize, d: &mut DrawList) -> usize {
    let (Some(round), Some(own)) = (&world.tag, world.seat(index)) else {
        return 0;
    };
    let plays = round.has(index, own.who);
    let mut count = 0;
    for news in round.news.iter().rev().filter(|news| plays || round.on() && news.what == What::Began) {
        let name = |(who, top): (u32, u8)| called(who, top, own.who);
        let one = name(news.who);
        let it = news.next.map(|next| is_it(name(next)));
        let (first, second) = match news.what {
            What::Began if plays => (format!("{one} started tag"), it),
            What::Began => (format!("{one} started tag"), Some(format!("{} to join in", phone::called(own)))),
            What::Tagged => (format!("{one} tagged {}", small(news.next.map_or("", name))), it),
            What::Joined => (format!("{one} joined in"), None),
            What::Left => (format!("{one} left tag"), it),
        };
        let second = match second {
            _ if !round.on() => "The round is over".to_string(),
            Some(second) => second,
            None => format!("{} play now", round.playing().count()),
        };
        let since = world.tick.wrapping_sub(news.at);
        told_new(d, count, (since, TOLD), color(Some(news.who.1)), &first, &second);
        count += 1;
    }
    count
}

/// Where things are on the page of tag: from where to where across, the two lines at the top, what
/// is over the players, the first of them, and what is over the minutes. Then what is pressed, and
/// how large the words of it are.
pub(crate) struct Places {
    across: (f32, f32),
    head: Rect,
    lines: (f32, f32),
    over: f32,
    first: f32,
    note: f32,
    press_at: fn(usize) -> Rect,
    long_at: fn(usize) -> Rect,
    scale: u32,
}

/// On the phone as the keys and the mouse have it, and on that of a touch screen.
pub(crate) const SMALL: Places = Places {
    across: (SCREEN.x + 11.0, SCREEN.x + SCREEN.w - 10.0),
    head: Rect::new(SCREEN.x + 6.0, SCREEN.y + 38.0, SCREEN.w - 12.0, 37.0),
    lines: (SCREEN.y + 46.0, SCREEN.y + 60.0),
    over: SCREEN.y + 84.0,
    first: SCREEN.y + 100.0,
    note: SCREEN.y + 240.0,
    press_at,
    long_at,
    scale: 1,
};
pub(crate) const LARGE: Places = Places {
    across: (thumb::SCREEN.x + 12.0, thumb::SCREEN.x + thumb::SCREEN.w - 12.0),
    head: Rect::new(thumb::SCREEN.x + 4.0, 51.0, thumb::SCREEN.w - 8.0, 42.0),
    lines: (57.0, 78.0),
    over: 101.0,
    first: 116.0,
    note: 243.0,
    press_at: thumb::press_at,
    long_at: thumb::long_at,
    scale: 2,
};

/// The page of tag on the phone, `down` under where it comes to.
pub(crate) fn page(world: &World, index: usize, phone: &Phone, places: &Places, down: Vec2, d: &mut DrawList) {
    let Some(own) = world.seat(index) else {
        return;
    };
    let at = |rect: Rect| Rect::new(rect.x, rect.y + down.y, rect.w, rect.h);
    let (x, end) = places.across;
    let say = |d: &mut DrawList, x: f32, y: f32, text: &str, color: Color| {
        d.text(vec2(x, y) + down, text, color).tag("phone", 1);
    };
    let title = |d: &mut DrawList, text: &str, color: Color| {
        d.text_scaled(vec2(x, places.lines.0) + down, text, places.scale, color).tag("phone", 1);
    };
    // A row of a player: their color, what they are called, and what is said at the right.
    let row = |d: &mut DrawList, k: usize, (who, top): (u32, u8), said: &str, lit: bool| {
        let y = places.first + 15.0 * k as f32;
        d.rect(at(Rect::new(x, y, 8.0, 8.0)), color(Some(top))).tag("tag_row", k as u32);
        say(d, x + 14.0, y, called(who, top, own.who), if lit { HUD_INK } else { FAINT });
        say(d, end - said.len() as f32 * 8.0, y, said, if lit { GOLD } else { FAINT });
    };
    rounded(d, at(places.head), 5.0, PANEL);

    let friends = world.would_play(index).len() - 1;
    let round = world.tag.as_ref();
    let asks = asks(round, index, phone.long, friends, own.run.is_some());
    // Those who are not in it, or would not be, and why.
    let others = |seat: &usize| world.seat(*seat).filter(|other| other.here || *seat == index);
    let why = |other: &Seat| other.busy().unwrap_or("");
    if let Some(round) = round.filter(|round| round.on()) {
        let it = round.players.iter().find(|player| player.seat == round.it);
        title(d, &it.map_or(String::new(), |it| is_it(called(it.who, it.top, own.who))), HOT);
        say(d, x, places.lines.1, &format!("{} left", left(round.left())), HUD_INK);
        say(d, x, places.over, "Time as it", DIM);
        let table = round.table();
        for (k, player) in table.iter().enumerate() {
            row(d, k, (player.who, player.top), &clock(player.steps), true);
        }
        let out = (0..world.seats.len()).filter(|seat| !round.plays(*seat)).filter_map(|seat| others(&seat));
        for (k, other) in out.enumerate() {
            row(d, table.len() + k, (other.who, other.look.top_color), "not in", false);
        }
        if round.owes(own.who) {
            say(d, x, places.note, "You join as it", GOLD);
        }
    } else {
        title(d, "Touch passes it on", HUD_INK);
        say(d, x, places.lines.1, "Least time it wins", HUD_INK);
        if let Some(round) = round {
            // The last round stays until its table goes.
            say(d, x, places.over, "The last round", DIM);
            let table: Vec<&Player> = round.table();
            for (k, player) in table.iter().enumerate() {
                row(d, k, (player.who, player.top), &clock(player.steps), true);
            }
        } else {
            say(d, x, places.over, "Who would play", DIM);
            for (k, seat) in (0..world.seats.len()).filter(|seat| others(seat).is_some()).enumerate() {
                let Some(other) = world.seat(seat) else { continue };
                let said = if seat == index { "" } else { why(other) };
                row(d, k, (other.who, other.look.top_color), said, said.is_empty());
            }
        }
        let note = match () {
            () if own.run.is_some() => "Go home first",
            () if friends == 0 => "It takes two",
            () => "Minutes",
        };
        say(d, x, places.note, note, if note == "Minutes" { DIM } else { GOLD });
        for (k, minutes) in MINUTES.iter().enumerate() {
            let here = k == phone.long as usize;
            let place = at((places.long_at)(k));
            rounded(d, place, 4.0, if here { LIT } else { PANEL });
            thumb::word(d, place, &minutes.to_string(), places.scale, if here { GOLD } else { DIM });
        }
    }
    for (k, (ask, can)) in asks.into_iter().enumerate() {
        let (rect, chosen) = ((places.press_at)(k), k == phone.ask as usize);
        let word = match ask {
            Ask::Start(_) if round.is_some() => "AGAIN",
            Ask::Start(_) => "START",
            Ask::Join => "JOIN",
            Ask::Leave if chosen && phone.sure > 0 => "AGAIN TO LEAVE",
            Ask::End if chosen && phone.sure > 0 => "AGAIN TO END IT",
            Ask::Leave => "LEAVE",
            Ask::End => "END THE ROUND",
        };
        let over = phone.pointer.is_some_and(|at| rect.contains(at));
        let paint = if can && chosen { GOLD } else if can && over { LIT } else { PANEL };
        rounded(d, at(rect), 5.0, paint);
        let ink = if !can { FAINT } else if chosen { Color::hex(0x1a_1c_2c) } else { HUD_INK };
        thumb::word(d, at(rect), word, places.scale, ink);
    }
}

/// What the buttons do on the page of tag.
pub fn hints(world: &World, index: usize) -> Vec<Hint> {
    let Some(own) = world.seat(index) else {
        return Vec::new();
    };
    let friends = world.would_play(index).len() - 1;
    let asks = asks(world.tag.as_ref(), index, 0, friends, own.run.is_some());
    let mut hints = Vec::new();
    if asks.len() > 1 {
        hints.push(Hint::key("^v", "choose"));
    }
    if matches!(asks[0].0, Ask::Start(_)) {
        hints.push(Hint::key("<>", "minutes"));
    }
    let chosen = own.phone.as_ref().map_or(0, |phone| phone.ask as usize).min(asks.len() - 1);
    let sure = own.phone.as_ref().is_some_and(|phone| phone.sure > 0);
    if asks[chosen].1 {
        let word = match asks[chosen].0 {
            Ask::Start(_) => "start",
            Ask::Join => "join",
            Ask::Leave if sure => "again to leave",
            Ask::End if sure => "again to end it",
            Ask::Leave => "leave",
            Ask::End => "end it",
        };
        hints.push(Hint::key(crate::buttons::A, word));
    }
    hints
}
