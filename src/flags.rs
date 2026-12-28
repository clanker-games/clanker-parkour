//! What is seen of races, `src/race.rs`: the flags in the island, the pale runners, the clock,
//! where the second flag is, and what is told. Nothing here is state and no move reads it.

use engine::prelude::*;

use crate::areas::{ground_seen, is_ground};
use crate::drill::buttons_named;
use crate::look::COLORS;
use crate::menu::{DARK, DIM, GOLD, GREEN};
use crate::race::{Course, Done, MIDDLES, No, PASSED, ROUND, Races, Racing, Rules, Run, TOLD, Told, clock, is_there};
use crate::town::{SEEN, paint, town};
use crate::{CANVAS_SIZE, HUD_INK, Seat, World, tag_seen};

/// How high a flag's pole is, and its cloth: how far out, and how high.
const POLE: f32 = 21.0;
const CLOTH: (f32, f32) = (9.0, 6.0);
/// Further off than this a flag is drawn larger, so that it is seen from all over.
const LARGER: f32 = 170.0;
/// Nearer than this a pale runner is not drawn: they would stand in one's own body, or
/// before one's eyes.
const APART: f32 = 6.0;

pub(crate) fn color(top: Option<u8>) -> Color {
    top.map_or(paint::GOLD, |top| COLORS[usize::from(top) % COLORS.len()].1)
}

/// What a player is called: by the color they had on, or the one who asks.
pub(crate) fn called(who: u32, top: u8, own: u32) -> &'static str {
    if who == own { "You" } else { COLORS[usize::from(top) % COLORS.len()].0 }
}

/// Whose a time is, among a race's: two who are not in at once may both be blue, and the
/// second of them is Blue 2.
fn whose(run: &Run, runs: &[Run], own: u32) -> String {
    let name = called(run.who, run.top, own);
    let before = runs.iter().filter(|other| other.top == run.top && other.who < run.who && other.who != own).count();
    if run.who == own || before == 0 { name.to_string() } else { format!("{name} {}", before + 1) }
}

/// How far over a flag's foot the mark is that shows where it is.
pub(crate) const OVER_FLAG: f32 = POLE + 6.0;

/// How far down the picture what is told at its top goes, with nothing much to tell.
pub(crate) const UNDER_TOLD: f32 = 62.0;

/// What the cloth of a flag has on it, by which one tells which flag it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cloth {
    /// The first, of one color.
    Plain,
    /// One in the middle, its lower half white.
    Halved,
    /// The second, checked with white.
    Checked,
}

impl Cloth {
    fn rows(self) -> u32 {
        match self {
            Cloth::Plain => 1,
            Cloth::Halved => 2,
            Cloth::Checked => 3,
        }
    }

    fn is_white(self, column: u32, row: u32) -> bool {
        match self {
            Cloth::Plain => false,
            Cloth::Halved => row == 1,
            Cloth::Checked => (column + row) % 2 == 1,
        }
    }
}

/// What marks the ground where one may not touch it, and what is said of it.
const FORBIDDEN: Color = Color::hex(0xe2_3a_34);
const FORBIDDEN_INK: Color = Color::hex(0xff_86_78);

/// What is said of a time that is of an older game.
const OLD: &str = "old version";

/// Where the pole of a first flag stands: beside the mark, where there is ground, and out of
/// the way of who sets off.
fn beside(at: Vec3, heading: f32) -> Vec3 {
    let ahead = Vec2::from_angle(heading);
    let right = ahead.perpendicular();
    let ways = [right * 6.5, right * -6.5, ahead * -6.0 + right * 4.0, ahead * -6.0 - right * 4.0];
    let floor = |way: Vec2| town().solids.floor(at + way.at_height(3.0), 6.0).map(|hit| hit.at);
    ways.into_iter().find_map(floor).unwrap_or(at)
}

/// A flag with its foot at `foot`.
fn flag(d: &mut DrawList, eye: Vec3, foot: Vec3, (color, cloth): (Color, Cloth), tick: u32, id: u32) {
    let far = (foot - eye).length();
    if far > SEEN {
        return;
    }
    let scale = (far / LARGER).clamp(1.0, 3.0);
    let high = POLE * scale;
    let wide = 0.7 * scale;
    d.block(foot + vec3(0.0, 0.0, high / 2.0), vec3(wide, wide, high), paint::WHITE).shine(0.25).tag("flag", id);
    d.block(foot + vec3(0.0, 0.0, high + wide * 0.6), vec3(wide * 2.0, wide * 2.0, wide * 1.2), paint::GOLD).no_shadow().shine(0.5).tag("flag", id);
    // The wind is one for all, and each flag a little apart in it.
    let time = tick as f32 * 0.11 + foot.x * 0.05 + foot.y * 0.03;
    let wind = Vec2::from_angle(0.5 + 0.18 * trig::sin(tick as f32 * 0.009 + foot.x * 0.01));
    let (columns, rows) = (4, cloth.rows());
    let each = vec2(CLOTH.0 / columns as f32, CLOTH.1 / rows as f32) * scale;
    for column in 0..columns {
        let out = (column as f32 + 0.5) * each.x + wide / 2.0;
        let wave = |at: f32| trig::sin(time - at / scale * 0.55) * (at / scale * 0.16) * scale;
        let slope = trig::atan2(wave(out + 0.5) - wave(out - 0.5), 1.0);
        let at = foot.ground() + wind * out + wind.perpendicular() * wave(out);
        for row in 0..rows {
            let z = foot.z + high - (row as f32 + 0.5) * each.y - 0.6 * scale;
            let paint = if cloth.is_white(column, row) { paint::WHITE } else { color };
            let size = vec3(each.x * 1.04, 0.35 * scale, each.y);
            d.block(at.at_height(z), size, paint).turn(wind.angle() + slope).no_shadow().shine(0.3).tag("flag", id);
        }
    }
}

/// A frame on the ground, `half` to each side.
fn frame(d: &mut DrawList, at: Vec3, half: f32, turn: f32, color: Color, id: u32) {
    let ahead = Vec2::from_angle(turn);
    for side in [-1.0, 1.0] {
        let along = at + (ahead.perpendicular() * (half * side)).at_height(0.15);
        d.block(along, vec3(half * 2.0 + 1.0, 1.0, 0.3), color).turn(turn).no_shadow().shine(0.6).tag("flag_ring", id);
        let across = at + (ahead * (half * side)).at_height(0.15);
        d.block(across, vec3(1.0, half * 2.0 - 1.0, 0.3), color).turn(turn).no_shadow().shine(0.6).tag("flag_ring", id);
    }
}

/// How near a flag's frame on the ground is drawn.
const FRAMES: f32 = 420.0;

/// Draws every flag there is, and the pale runners of seat `index`, for one who is on the
/// island and looks from `eye`.
pub fn draw(d: &mut DrawList, world: &World, index: usize, eye: Vec3) {
    let races = &world.races;
    let own = world.seat(index);
    let racing = own.and_then(|own| own.racing.as_ref());
    for (id, course) in races.all().into_iter().enumerate() {
        let Some((start, finish)) = races.ends(course) else { continue };
        let paint = color(races.top(course));
        let id = id as u32;
        // In a race only its own flags are of any matter.
        if racing.is_some_and(|racing| racing.done.is_none() && racing.course.is_some_and(|other| other != course)) {
            continue;
        }
        flag(d, eye, beside(start.at, start.heading), (paint, Cloth::Plain), world.tick, id * 2);
        flag(d, eye, finish, (paint, Cloth::Checked), world.tick, id * 2 + 1);
        if (start.at - eye).length() < FRAMES {
            frame(d, start.at, 4.5, start.heading, paint, id * 2);
        }
        if (finish - eye).length() < FRAMES {
            frame(d, finish, ROUND, 0.0, paint, id * 2 + 1);
        }
    }
    // The middle flags of the race one is in, or whose flag one stands by: all of them at once
    // would be a wood of flags. One that is gone by is green, with nothing round its foot.
    let here = own.filter(|own| own.run.is_none()).and_then(|own| match &own.racing {
        Some(racing) => racing.course.map(|course| (course, if racing.done.is_some() { 0 } else { racing.been })),
        None => races.near(own.runner.pos).map(|course| (course, 0)),
    });
    if let Some((course, been)) = here {
        for (k, at) in races.rules(course).by.iter().enumerate() {
            let past = been >> k & 1 == 1;
            middle_flag(d, eye, *at, if past { GREEN } else { color(races.top(course)) }, !past, world.tick, 300 + k as u32);
        }
    }
    // The flags of those who are still on their way.
    for (seat, player) in world.seats.iter().enumerate() {
        let Some(player) = player else { continue };
        if let Some(racing) = player.racing.as_ref().filter(|racing| racing.course.is_none()) {
            let (id, paint) = (200 + seat as u32, color(Some(player.look.top_color)));
            flag(d, eye, beside(racing.start.at, racing.start.heading), (paint, Cloth::Plain), world.tick, id);
            frame(d, racing.start.at, 4.5, racing.start.heading, paint, id);
            for (k, at) in racing.by.iter().enumerate() {
                middle_flag(d, eye, *at, paint, true, world.tick, 310 + (seat * MIDDLES + k) as u32);
            }
        }
    }
    if let Some(own) = own.filter(|own| own.run.is_none()) {
        forbidden_ground(d, world, own);
    }
    if let Some(own) = own {
        for (_, joints, at) in pales(world, own) {
            if (at - own.runner.pos).length() > APART && (at + vec3(0.0, 0.0, 8.0) - eye).length() > APART * 1.5 {
                crate::figure::ghost(d, &joints);
            }
        }
    }
}

/// Whether the race one is in forbids the ground, and if so whether it does by now: one that begins
/// on the ground does from its first middle flag on. None where it never does.
fn forbids(races: &Races, racing: &Racing) -> Option<bool> {
    let course = racing.course.filter(|_| racing.done.is_none())?;
    races.rules(course).no_ground.then(|| Rules::is_up(racing.start.at, racing.been))
}

/// How far round a runner the ground they may not touch is marked, how far apart the marks are, and
/// how many times both that is at the most, for one who is high up.
const MARKED: f32 = 84.0;
const MARKS: f32 = 10.0;
const FROM_HIGH: f32 = 4.0;

/// Red marks on all the ground round one who may not touch it, and on nothing else: so what is
/// ground and what is none is seen, and that it matters now.
fn forbidden_ground(d: &mut DrawList, world: &World, own: &Seat) {
    let Some(racing) = own.racing.as_ref().filter(|racing| forbids(&world.races, racing) == Some(true)) else {
        return;
    };
    let feet = own.runner.pos;
    // From high up one sees the ground further off, and further on.
    let high = (1.0 + feet.z.max(0.0) / 50.0).min(FROM_HIGH);
    let middle = feet.ground() + Vec2::from_angle(own.heading) * (MARKED * 0.6 * (high - 1.0));
    // They spread from the feet of one for whom it has only just begun.
    let since = racing.told.filter(|(told, _)| *told == Told::OffGround).map_or(1.0, |(_, left)| (PASSED - left.min(PASSED)) as f32 / 30.0);
    let reach = MARKED * high * since.min(1.0);
    // The higher, the fewer: every second one goes, little by little, and none of them moves.
    let (every, less) = if high < 2.0 { (1, high - 1.0) } else { (2, (high / 2.0 - 1.0).min(1.0)) };
    let apart = MARKS * every as f32;
    let (around, turn) = ((MARKED * high / apart) as i32, std::f32::consts::FRAC_PI_4);
    let from = ((middle.x / apart).round() as i32, (middle.y / apart).round() as i32);
    let large = 4.4 * if racing.lost.is_some() { 1.5 } else { 1.0 } * high.min(2.0);
    // Down in the ring round the last flag the race is over, once all the others are behind.
    let last = |course: &Course| racing.been.count_ones() as usize == world.races.rules(*course).by.len();
    let ends = racing.course.filter(last).and_then(|course| world.races.ends(course));
    for (x, y) in (-around..=around).flat_map(|x| (-around..=around).map(move |y| (from.0 + x, from.1 + y))) {
        let at = vec2(x as f32, y as f32) * apart;
        let far = (at - middle).length();
        let stays = if (x | y) & 1 == 0 { 1.0 } else { 1.0 - less };
        let size = large * stays * (1.6 * (1.0 - far / reach.max(1.0))).clamp(0.0, 1.0);
        if size < 0.3 {
            continue;
        }
        let (x, y) = (x * every, y * every);
        if let Some(at) = ground_seen(at.at_height(feet.z), &town().solids) {
            if ends.is_some_and(|(_, finish)| is_there(at, finish)) {
                continue;
            }
            let id = ((x & 0xff) << 8 | y & 0xff) as u32;
            // Over the sand and the paint that only lie on it.
            d.block(at + vec3(0.0, 0.0, 0.05), vec3(size, size, 0.55), FORBIDDEN).turn(turn).no_shadow().shine(0.6).tag("no_ground", id);
        }
    }
}

/// A flag in the middle of a way, and the frame round it where one has to go by it still.
fn middle_flag(d: &mut DrawList, eye: Vec3, at: Vec3, paint: Color, framed: bool, tick: u32, id: u32) {
    flag(d, eye, at, (paint, Cloth::Halved), tick, id);
    if framed && (at - eye).length() < FRAMES {
        frame(d, at, ROUND, 0.0, paint, id);
    }
}

/// The pale runners of one who races: whose run each is, its body and where it stands.
fn pales<'a>(world: &'a World, own: &'a Seat) -> impl Iterator<Item = (&'a Run, crate::figure::Joints, Vec3)> {
    let racing = own.racing.as_ref().filter(|racing| racing.done.is_none());
    racing.into_iter().flat_map(move |racing| {
        let runs = racing.course.map_or(&[][..], |course| world.races.runs(course));
        racing.pales.iter().filter_map(move |pale| {
            let run = runs.iter().find(|run| run.who == pale.who && run.steps == pale.steps)?;
            let step = racing.since.unwrap_or(0).min(run.track.steps());
            let (joints, at) = pale.joints(&run.track, step, town().place())?;
            Some((run, joints, at))
        })
    })
}

/// A line in the middle, on a dark ground.
pub(crate) fn middle(d: &mut DrawList, y: f32, text: &str, color: Color) {
    let wide = buttons_named().shown_len(text) as f32 * 8.0;
    d.rect(Rect::new(320.0 - wide / 2.0 - 8.0, y - 5.0, wide + 16.0, 18.0), DARK).tag("race", 0);
    d.text(vec2(320.0 - wide / 2.0, y), text, color).tag("race", 0);
}

/// How far a time is behind another, or before it.
fn apart(steps: u32, other: u32) -> String {
    if steps <= other { format!("-{}", clock(other - steps)) } else { format!("+{}", clock(steps - other)) }
}

/// A card at the top with a time in large and lines under it.
pub(crate) fn card(d: &mut DrawList, time: Option<(&str, Color)>, lines: &[(String, Color)]) {
    let named = buttons_named();
    let widest = lines.iter().map(|(line, _)| named.shown_len(line)).max().unwrap_or(0) as f32 * 8.0;
    let large = time.map_or(0.0, |(time, _)| time.len() as f32 * 24.0);
    let wide = widest.max(large) + 24.0;
    let top = if time.is_some() { 36.0 } else { 8.0 };
    let high = top + lines.len() as f32 * 12.0 + 4.0;
    d.rect(Rect::new(320.0 - wide / 2.0, 8.0, wide, high), DARK).tag("race", 0);
    if let Some((time, color)) = time {
        d.text_scaled(vec2(320.0 - large / 2.0, 15.0), time, 3, color).tag("race", 1);
    }
    for (k, (line, color)) in lines.iter().enumerate() {
        let x = 320.0 - named.shown_len(line) as f32 * 4.0;
        d.text(vec2(x, 8.0 + top + k as f32 * 12.0), line, *color).tag("race", 2);
    }
}

/// Where something `high` is, a flag by its cloth or, with a plain one, a player: a mark over it, or at
/// the side of the picture it is off to, and how far it is. What is told ends at `top`.
pub(crate) fn pointer(d: &mut DrawList, seat: &Seat, camera: &Camera3, (to, high): (Vec3, f32), paint: Color, cloth: Cloth, top: f32) {
    let away = (to - seat.runner.pos).length() / 8.0;
    let said = format!("{away:.0}m");
    // Higher the further it is, so that it is not in one's own back.
    let over = to + vec3(0.0, 0.0, high + away * 1.4);
    let seen = camera.project(over, CANVAS_SIZE).filter(|at| (30.0..610.0).contains(&at.x) && (top..320.0).contains(&at.y));
    // Near by, over it is out at the top while it is in full view: the mark is as high as it can be.
    let near = || {
        let at = camera.project(to + vec3(0.0, 0.0, 8.0), CANVAS_SIZE)?;
        ((30.0..610.0).contains(&at.x) && (top..350.0).contains(&at.y)).then_some(vec2(at.x, top + 4.0))
    };
    let at = match seen.or_else(near) {
        Some(at) => at,
        None => {
            // To the side it is on, and lower the further it is behind.
            let off = crate::runner::wrapped((to - seat.runner.pos).ground().angle() - seat.heading);
            let side = if off < 0.0 { -1.0 } else { 1.0 };
            let ahead = off.abs() < 0.5;
            let at = if ahead { vec2(320.0 + off * 500.0, 70.0) } else { vec2(320.0 + side * 288.0, 130.0 + 50.0 * off.abs()) };
            let tip = if ahead { vec2(0.0, -14.0) } else { vec2(side * 18.0, 0.0) };
            let square = tip.perpendicular() * 0.4;
            d.triangle(at + tip, at + tip * 0.4 + square, at + tip * 0.4 - square, HUD_INK).tag("pointer", 1);
            at
        }
    };
    if cloth == Cloth::Plain {
        // A color alone is lost before a wall of the same.
        d.rect(Rect::new(at.x - 8.0, at.y - 6.0, 16.0, 12.0), HUD_INK).tag("pointer", 0);
    }
    for k in 0..6 {
        let square = Rect::new(at.x - 6.0 + 4.0 * (k % 3) as f32, at.y - 4.0 + 4.0 * (k / 3) as f32, 4.0, 4.0);
        let white = match cloth {
            Cloth::Plain => false,
            Cloth::Halved => k >= 3,
            Cloth::Checked => k % 2 == 1,
        };
        d.rect(square, if white { HUD_INK } else { paint }).tag("pointer", 0);
    }
    let x = at.x - said.len() as f32 * 4.0;
    d.rect(Rect::new(x - 3.0, at.y + 6.0, said.len() as f32 * 8.0 + 6.0, 11.0), DARK).tag("pointer", 0);
    d.text(vec2(x, at.y + 8.0), &said, HUD_INK).tag("pointer", 0);
}

/// The times of a race as lines, `most` of them, the best first.
fn times(runs: &[Run], own: u32, most: usize) -> Vec<(String, Color)> {
    let mut lines: Vec<(String, Color)> = Vec::new();
    // Each line is set in the middle, so all are as long as one that is marked.
    let marked = runs.iter().enumerate().any(|(k, run)| run.old && (k < most || run.who == own));
    for (k, run) in runs.iter().enumerate() {
        let mine = run.who == own;
        if k < most || mine {
            let line = format!("{}  {:<8} {:>8}", k + 1, whose(run, runs, own), clock(run.steps));
            lines.push(match run.old {
                true => (format!("{line}  {OLD}"), DIM),
                false => (if marked { format!("{line}  {:1$}", "", OLD.len()) } else { line }, if mine { GOLD } else { HUD_INK }),
            });
        }
    }
    lines
}

/// What a race asks beside its two flags, in a line, or none where it is nothing.
fn asks(races: &Races, course: Course) -> Option<String> {
    let rules = races.rules(course);
    let by = match rules.by.len() {
        0 => return rules.no_ground.then(|| "Never touch the ground".to_string()),
        1 => "Go by the middle flag".to_string(),
        2 => "Go by both middle flags".to_string(),
        more => format!("Go by all {more} middle flags"),
    };
    // One who begins on the ground is to be off it from the first of them on.
    let up = races.ends(course).is_some_and(|(start, _)| Rules::is_up(start.at, 0));
    Some(match (rules.no_ground, up) {
        (false, _) => by,
        (true, true) => format!("{by}, and never touch the ground"),
        (true, false) if rules.by.len() == 1 => format!("{by}, and from there on never touch the ground"),
        (true, false) => format!("{by}, and stay off the ground from the first on"),
    })
}

fn done_lines(done: &Done, runs: &[Run], seat: &Seat, forbids: Option<bool>) -> Vec<(String, Color)> {
    let mut lines = Vec::new();
    match (done.own, done.best) {
        (_, None) if runs.iter().any(|run| run.old) => lines.push(("The first time in this version!".to_string(), GREEN)),
        (_, None) => lines.push(("The first time! Now it is there to beat.".to_string(), GREEN)),
        (_, Some((best, _))) if done.steps < best => lines.push((format!("New best! {}", apart(done.steps, best)), GREEN)),
        (own, Some((best, top))) => {
            if own.is_some_and(|own| done.steps < own) {
                lines.push((format!("Your best yet, {}", apart(done.steps, own.unwrap_or(0))), GREEN));
            }
            let whose = if own == Some(best) { "your best".to_string() } else { COLORS[usize::from(top) % COLORS.len()].0.to_string() };
            lines.push((if done.steps == best { format!("The same as {whose}!") } else { format!("{} behind {whose}", clock(done.steps - best)) }, HUD_INK));
        }
    }
    if seat.racing.as_ref().is_some_and(|racing| racing.course.is_some()) {
        lines.push(("{use} for another go".to_string(), GOLD));
    }
    // One's own race, just run with no foot on the ground.
    match forbids {
        Some(false) => lines.push(("You never touched the ground. {ledges} makes that the rule.".to_string(), DIM)),
        Some(true) => lines.push(("The rule: never touch the ground. {ledges} takes it back.".to_string(), GREEN)),
        None => {}
    }
    lines
}

/// What is said of races over the picture of one who is in no menu.
pub fn told(world: &World, index: usize, camera: &Camera3, d: &mut DrawList) {
    let Some(seat) = world.seat(index).filter(|seat| seat.run.is_none()) else {
        return;
    };
    let races = &world.races;
    news(world, index, seat, d);
    if let Some((no, _)) = seat.hand.no {
        middle(d, 280.0, match no {
            No::TooNear => "Too near the first flag. Get 5 meters away.",
            No::TooMany => "You have 4 races out. Take one up at its flag first.",
            No::TooLong => "Three minutes are over.",
            No::TooClose => "Too near another flag. Get 2.5 meters away.",
            No::NoMore => "3 middle flags are all a race has.",
            No::NotHere => "No room for a flag here.",
        }, GOLD);
    } else if seat.hand.asks.is_some() {
        middle(d, 280.0, "{flag} again to take up these flags, times and all", GOLD);
    } else if seat.hand.waits > 0 {
        middle(d, 280.0, "A flag, as soon as you land", GOLD);
    }
    let Some(racing) = &seat.racing else {
        // What is told of a round of tag is where a race's times would be.
        if !world.tag.as_ref().is_some_and(|round| round.has(index, seat.who)) {
            near(world, seat, d);
        } else if seat.race_here(&world.races).is_some() {
            middle(d, 280.0, "{use} to race, and out of tag", DIM);
        }
        return;
    };
    let Some(course) = racing.course else {
        let new = racing.since.is_none_or(|since| since < 240);
        let said = if new { "Go any way you like. {flag} plants the second flag." } else { "{flag} plants the second flag" };
        let middle = match racing.by.len() {
            0 => "{use} plants one in the middle, to go by".to_string(),
            1 => "1 middle flag so far. {use} plants another.".to_string(),
            MIDDLES => format!("{MIDDLES} middle flags, which are all there may be"),
            more => format!("{more} middle flags so far. {{use}} plants another."),
        };
        let lines = [(said.to_string(), HUD_INK), (middle, DIM)];
        let time = clock(racing.since.unwrap_or(0));
        card(d, racing.rested.then_some((&time, GOLD)), &lines);
        return;
    };
    if let Some(done) = &racing.done {
        let time = clock(done.steps);
        card(d, Some((&time, if done.place == 0 { GREEN } else { HUD_INK })), &done_lines(done, races.runs(course), seat, seat.may_forbid(races).map(|(_, forbids)| forbids)));
        return;
    }
    let runs = races.runs(course);
    let time = clock(racing.since.unwrap_or(0));
    let mut lines = Vec::new();
    match runs.first() {
        Some(best) if best.old => lines.push((format!("{} by {} in an old version. Set a new one.", clock(best.steps), whose(best, runs, seat.who).to_lowercase()), DIM)),
        Some(best) => lines.push((format!("{} to beat, {}", clock(best.steps), whose(best, runs, seat.who).to_lowercase()), DIM)),
        None => lines.push(("No time yet. Set the first.".to_string(), DIM)),
    }
    let rules = races.rules(course);
    if racing.lost.is_some() {
        lines.push(("You touched the ground! Back to the start.".to_string(), GOLD));
    } else if racing.since.is_none() {
        let go = if racing.held { "Back at the start. Let go, then go again!".to_string() } else { format!("{}. Go when you like!", races.title(course)) };
        lines.push((go, GOLD));
        lines.extend(asks(races, course).map(|asks| (asks, HUD_INK)));
        lines.push(("{use} back to the mark, {flag} out of the race".to_string(), DIM));
    }
    let ground = forbids(races, racing);
    if let Some(now) = ground.filter(|_| racing.since.is_some() && racing.lost.is_none()) {
        let first = if rules.by.len() > 1 { "first " } else { "" };
        let lands = races.ends(course).is_some_and(|(_, finish)| is_ground(finish));
        lines.push(match (now, lands) {
            (true, false) => ("Stay off the ground".to_string(), FORBIDDEN_INK),
            (true, true) => ("Stay off the ground up to the last flag".to_string(), FORBIDDEN_INK),
            (false, _) => (format!("The ground is fine up to the {first}middle flag"), GREEN),
        });
    }
    if racing.since.is_some() && racing.lost.is_none() && !rules.by.is_empty() {
        let (count, all) = (racing.been.count_ones(), rules.by.len());
        let paint = if racing.told.is_some_and(|(told, _)| told != Told::Missed) { GREEN } else { DIM };
        lines.push((format!("{count} of {all} middle flag{}", if all == 1 { "" } else { "s" }), paint));
    }
    card(d, Some((&time, HUD_INK)), &lines);
    if racing.lost.is_none() && racing.told.is_some_and(|(told, _)| told == Told::Missed) {
        middle(d, 280.0, "You missed a flag. Go back for it, or {use} to start again.", GOLD);
    }
    if racing.lost.is_none() && racing.told.is_some_and(|(told, _)| told == Told::OffGround) {
        middle(d, 280.0, "From here on, never touch the ground!", FORBIDDEN_INK);
    }
    if let Some((_, finish)) = races.ends(course) {
        // The first one that they have not been by.
        let next = rules.by.iter().enumerate().find(|(k, _)| racing.been >> k & 1 == 0).map(|(_, at)| *at);
        let cloth = if next.is_some() { Cloth::Halved } else { Cloth::Checked };
        pointer(d, seat, camera, (next.unwrap_or(finish), OVER_FLAG), color(races.top(course)), cloth, if racing.since.is_none() { 54.0 + 12.0 * lines.len() as f32 } else { UNDER_TOLD });
    }
    // Whose run each pale one is.
    for (run, _, at) in pales(world, seat) {
        let off = (at - seat.runner.pos).length();
        if off < APART * 2.0 || off > 500.0 {
            continue;
        }
        let Some(at) = camera.project(at + vec3(0.0, 0.0, 18.0), CANVAS_SIZE) else { continue };
        if !(20.0..620.0).contains(&at.x) || !(60.0..330.0).contains(&at.y) {
            continue;
        }
        let said = whose(run, runs, seat.who);
        let x = at.x - said.len() as f32 * 4.0;
        d.rect(Rect::new(x - 5.0, at.y - 6.0, said.len() as f32 * 8.0 + 8.0, 11.0), DARK).tag("pale", 0);
        d.rect(Rect::new(x - 5.0, at.y - 6.0, 2.0, 11.0), color(Some(run.top))).tag("pale", 0);
        d.text(vec2(x, at.y - 4.0), &said, HUD_INK).tag("pale", 0);
    }
}

/// The race of a flag one stands by: what it is called, its times, and how to begin.
fn near(world: &World, seat: &Seat, d: &mut DrawList) {
    let Some(course) = seat.race_here(&world.races) else {
        // One whose ground is another by now has its flags still, for its owner to take up.
        let lost = world.races.near(seat.runner.pos).filter(|course| seat.near().is_none() && world.races.is_lost(*course));
        if let Some(course) = lost {
            let mut lines = vec![(world.races.title(course), GOLD), ("The ground here has changed. It cannot be run.".to_string(), HUD_INK)];
            if seat.own_here(&world.races).is_some() {
                lines.push(("{flag} to take up your flags".to_string(), DIM));
            }
            card(d, None, &lines);
        }
        return;
    };
    let runs = world.races.runs(course);
    let mut lines = vec![(world.races.title(course), GOLD)];
    lines.extend(asks(&world.races, course).map(|asks| (asks, HUD_INK)));
    lines.extend(times(runs, seat.who, 4));
    if runs.is_empty() {
        lines.push(("No time yet. Set the first!".to_string(), HUD_INK));
    }
    lines.push(("{use} to race".to_string(), GOLD));
    if seat.own_here(&world.races).is_some() {
        lines.push(("{flag} to take up your flags".to_string(), DIM));
    }
    card(d, None, &lines);
}

/// Something new, at the right: its place from the top, the steps since and for how many it is
/// told, a color and two lines.
pub(crate) fn told_new(d: &mut DrawList, k: usize, (since, lasts): (u32, u32), paint: Color, first: &str, second: &str) {
    let named = buttons_named();
    let wide = named.shown_len(first).max(named.shown_len(second)) as f32 * 8.0 + 18.0;
    // In from the side, and out again.
    let out = (1.0 - since as f32 / 14.0).max(1.0 - (lasts - since.min(lasts)) as f32 / 14.0).clamp(0.0, 1.0);
    let (x, y) = (634.0 - wide + out * (wide + 8.0), 70.0 + 32.0 * k as f32);
    d.rect(Rect::new(x, y, wide, 28.0), DARK).tag("news", k as u32);
    d.rect(Rect::new(x, y, 3.0, 28.0), paint).tag("news", k as u32);
    d.text(vec2(x + 10.0, y + 5.0), first, HUD_INK).tag("news", k as u32);
    d.text(vec2(x + 10.0, y + 16.0), second, GOLD).tag("news", k as u32);
}

/// What is new of races, under what is new of tag. One who plays tag has less of it, as an
/// arrow at the side is lower down.
fn news(world: &World, index: usize, seat: &Seat, d: &mut DrawList) {
    let plays = world.tag.as_ref().is_some_and(|round| round.has(index, seat.who));
    let (first, room) = (tag_seen::news(world, index, d), if plays { 2 } else { usize::MAX });
    for (k, news) in world.races.news.iter().rev().enumerate().map(|(k, news)| (k + first, news)).filter(|(k, _)| *k < room) {
        let since = world.tick.wrapping_sub(news.at);
        let who = called(news.who, news.top, seat.who);
        let said = if news.planted { format!("{who} planted a race") } else { format!("{who} beat the best") };
        let second = match news.steps {
            Some(steps) => format!("{}  {}", news.title, clock(steps)),
            None => news.title.clone(),
        };
        told_new(d, k, (since, TOLD), color(Some(news.top)), &said, &second);
    }
}

/// The page of races on the phone: a row for each, and what is told of one.
pub(crate) fn row(world: &World, seat: &Seat, course: Course) -> (Color, String, String) {
    let runs = world.races.runs(course);
    let said = match runs.first() {
        _ if world.races.is_lost(course) => "ground changed".to_string(),
        Some(best) if best.old => format!("{} {}, old", clock(best.steps), whose(best, runs, seat.who)),
        Some(best) => format!("{} {}", clock(best.steps), whose(best, runs, seat.who)),
        None => "no time yet".to_string(),
    };
    (color(world.races.top(course)), world.races.title(course), said)
}

/// What the buttons do with flags, for the bar.
/// `new` is whether they are still to be told that there are flags at all.
pub fn hints(world: &World, seat: &Seat, new: bool) -> Option<Hint> {
    let said = match &seat.racing {
        None if seat.own_here(&world.races).is_some() => "take up",
        Some(racing) if racing.course.is_none() => "2nd flag",
        Some(racing) if racing.done.is_none() => "leave",
        _ if new => "flag",
        _ => return None,
    };
    seat.run.is_none().then(|| Hint::key("{flag}", said))
}
