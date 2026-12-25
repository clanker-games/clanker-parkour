//! A run as it is kept, to be seen again beside whoever tries the same: where the runner was
//! and what they were at, ten times a second and at each change of move. It has no
//! button and no number of a ledge in it, so it shows what was done on an island that is not
//! as it was then too, and is small: some 130 bytes a second.
//!
//! [`Track::add`] takes a runner in at each step of a run, and [`Track::runner`] gives one
//! back at any step of it, for [`crate::pale`] to hold a body by. What a move needs beside a
//! place, the ledge that hands are on say, is found again from what stands there now.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::geom::lerp;
use crate::runner::{Mode, Place, RUNNER, Runner, WayEnd, wrapped};

/// Steps from one sample to the next while the move is the same.
const EVERY: u32 = 6;
/// The bytes of a sample.
const SIZE: usize = 12;
/// Parts of a unit that places are kept in: 2 to the 11th units each way is more than the
/// island.
const FINE: f32 = 16.0;
/// Set in a sample's move where that move begins.
const BEGINS: u8 = 0x80;

/// The move of a sample.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum What {
    Ground,
    Air,
    /// In the air at a wall, hands out for the next hold.
    Reach,
    Hang,
    Way,
    Vault,
    WallUp,
    WallRight,
    WallLeft,
    Swing,
    Slide,
    Roll,
    Down,
    Rise,
    Dive,
    Crawl,
    Under,
}

const ALL: [What; 17] = [
    What::Ground, What::Air, What::Reach, What::Hang, What::Way, What::Vault, What::WallUp, What::WallRight, What::WallLeft,
    What::Swing, What::Slide, What::Roll, What::Down, What::Rise, What::Dive, What::Crawl, What::Under,
];

/// An angle in a byte, all the way round, and back.
fn turn_in(angle: f32) -> u8 {
    (wrapped(angle) / std::f32::consts::TAU * 256.0).round() as i32 as u8
}

fn turn_out(byte: u8) -> f32 {
    f32::from(byte as i8) / 256.0 * std::f32::consts::TAU
}

/// A small number of either sign in a byte, 64 to one, and back.
fn small_in(x: f32) -> u8 {
    (x * 64.0).round().clamp(-127.0, 127.0) as i8 as u8
}

fn small_out(byte: u8) -> f32 {
    f32::from(byte as i8) / 64.0
}

/// A length from 0 to 31 units in a byte.
fn length_in(x: f32) -> u8 {
    (x * 8.0).round().clamp(0.0, 255.0) as u8
}

/// The move a runner is at, how many steps of it are gone where that is known, and the two
/// bytes it needs beside a place.
fn what(runner: &Runner) -> (What, Option<u32>, [u8; 2]) {
    match runner.mode {
        Mode::Ground => (What::Ground, None, [0; 2]),
        Mode::Air if runner.wall.is_some() => (What::Reach, None, [0; 2]),
        Mode::Air => (What::Air, None, [0; 2]),
        Mode::Hang { .. } => (What::Hang, None, [0; 2]),
        Mode::Way { step, .. } => (What::Way, Some(step), [0; 2]),
        Mode::Vault { from, edge, top, step, .. } => (What::Vault, Some(step), [length_in(edge), length_in(top - from.z)]),
        Mode::Wall { out, side, step } => {
            let what = if side == 0.0 { What::WallUp } else if side > 0.0 { What::WallRight } else { What::WallLeft };
            (what, Some(step), [turn_in(out.angle()), 0])
        }
        Mode::Swing { side, angle, .. } => (What::Swing, None, [small_in(angle), u8::from(side > 0.0)]),
        Mode::Slide { step, tilt } => (What::Slide, Some(step), [small_in(tilt), 0]),
        Mode::Roll { step, .. } => (What::Roll, Some(step), [0; 2]),
        Mode::Down { step } => (What::Down, Some(step), [0; 2]),
        Mode::Rise { step, .. } => (What::Rise, Some(step), [0; 2]),
        Mode::Dive { step, .. } => (What::Dive, Some(step), [0; 2]),
        Mode::Crawl { .. } => (What::Crawl, None, [0; 2]),
        Mode::Under { from, edge, top, step, .. } => (What::Under, Some(step), [length_in(edge), length_in(top - from.z)]),
    }
}

#[derive(Clone, Copy, Debug)]
struct Sample {
    step: u32,
    what: What,
    begins: bool,
    heading: f32,
    at: Vec3,
    more: [u8; 2],
}

/// The samples of a run, one after another in bytes.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(into = "String", try_from = "String")]
pub struct Track(Vec<u8>);

impl Track {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The bytes it takes.
    pub fn size(&self) -> usize {
        self.0.len()
    }

    fn len(&self) -> usize {
        self.0.len() / SIZE
    }

    /// The last step it has.
    pub fn steps(&self) -> u32 {
        self.len().checked_sub(1).map_or(0, |last| self.sample(last).step)
    }

    fn sample(&self, k: usize) -> Sample {
        let bytes = &self.0[k * SIZE..][..SIZE];
        let number = |at: usize| [bytes[at], bytes[at + 1]];
        let along = |at: usize| f32::from(i16::from_le_bytes(number(at))) / FINE;
        Sample {
            step: u32::from(u16::from_le_bytes(number(0))),
            what: ALL[usize::from(bytes[2] & !BEGINS).min(ALL.len() - 1)],
            begins: bytes[2] & BEGINS != 0,
            heading: turn_out(bytes[3]),
            at: vec3(along(4), along(6), along(8)),
            more: [bytes[10], bytes[11]],
        }
    }

    /// Takes in where a runner is at `step`, which goes up from call to call: every so often,
    /// at each change of move, and at the `last`.
    pub fn add(&mut self, step: u32, runner: &Runner, last: bool) {
        let (what, gone, more) = what(runner);
        let before = self.len().checked_sub(1).map(|k| self.sample(k));
        // A second flag is planted before the step that would go on from the last one taken in.
        if before.is_some_and(|before| step <= before.step) {
            return;
        }
        let begins = before.is_none_or(|before| before.what != what || gone == Some(0));
        if !begins && !last && before.is_some_and(|before| step < before.step + EVERY) {
            return;
        }
        let Ok(step) = u16::try_from(step) else {
            return;
        };
        let along = |x: f32| ((x * FINE).round().clamp(-32767.0, 32767.0) as i16).to_le_bytes();
        let at = runner.shown();
        self.0.extend(step.to_le_bytes());
        self.0.push(what as u8 | if begins { BEGINS } else { 0 });
        self.0.push(turn_in(runner.heading));
        for x in [at.x, at.y, at.z] {
            self.0.extend(along(x));
        }
        self.0.extend(more);
    }

    /// The places it goes by, in their order.
    pub fn places(&self) -> impl Iterator<Item = Vec3> {
        (0..self.len()).map(|k| self.sample(k).at)
    }

    /// The last sample at or before `step`.
    fn before(&self, step: u32) -> usize {
        let (mut low, mut high) = (0, self.len());
        while high - low > 1 {
            let middle = (low + high) / 2;
            if self.sample(middle).step <= step { low = middle } else { high = middle }
        }
        low
    }

    /// How fast it goes at sample `k`, a step, as the way `after` it sees it or the one before:
    /// where a move begins the two are not the same.
    fn going(&self, k: usize, after: bool) -> Vec3 {
        let own = self.sample(k);
        let sharp = own.begins || k == 0 || k + 1 == self.len();
        let (from, to) = match (sharp, after) {
            (false, _) => (k - 1, k + 1),
            (true, true) => (k, (k + 1).min(self.len() - 1)),
            (true, false) => (k.saturating_sub(1), k),
        };
        let (from, to) = (self.sample(from), self.sample(to));
        (to.at - from.at) * (1.0 / (to.step - from.step).max(1) as f32)
    }

    /// Where it is at `step`, and how fast it goes there, a step: a smooth curve from sample
    /// to sample.
    fn moves(&self, k: usize, step: u32) -> (Vec3, Vec3) {
        let a = self.sample(k);
        if k + 1 >= self.len() {
            return (a.at, Vec3::ZERO);
        }
        let b = self.sample(k + 1);
        let long = (b.step - a.step).max(1) as f32;
        let t = ((step - a.step) as f32 / long).min(1.0);
        let (out, into) = (self.going(k, true) * long, self.going(k + 1, false) * long);
        let (t2, t3) = (t * t, t * t * t);
        let at = a.at * (2.0 * t3 - 3.0 * t2 + 1.0) + out * (t3 - 2.0 * t2 + t) + b.at * (3.0 * t2 - 2.0 * t3) + into * (t3 - t2);
        let going = (a.at - b.at) * (6.0 * t2 - 6.0 * t) + out * (3.0 * t2 - 4.0 * t + 1.0) + into * (3.0 * t2 - 2.0 * t);
        (at, going * (1.0 / long))
    }

    /// The runner at `step` of it, or `None` once it is over: as much of one as a body is held
    /// by. `place` is what stands there now.
    pub fn runner(&self, step: u32, place: Place<'_>) -> Option<Runner> {
        if self.is_empty() || step > self.steps() {
            return None;
        }
        let k = self.before(step);
        let (own, next) = (self.sample(k), self.sample((k + 1).min(self.len() - 1)));
        let share = (step - own.step) as f32 / (next.step - own.step).max(1) as f32;
        // The whole of the move it is in: from the sample it began at to the one after its last.
        let first = (0..=k).rev().find(|k| self.sample(*k).begins).unwrap_or(0);
        let past = (k + 1..self.len()).find(|k| self.sample(*k).begins).unwrap_or(self.len() - 1);
        let (from, to) = (self.sample(first), self.sample(past));
        let (at, going) = self.moves(k, step);
        let mut runner = Runner::new(at, wrapped(own.heading + wrapped(next.heading - own.heading) * share));
        runner.vel = going * (1.0 / DT);
        let gone = step - from.step;
        let steps = (to.step - from.step).max(1);
        let level = (to.at - from.at).ground();
        let way = if level.length() > 0.5 { level.normalized() } else { Vec2::from_angle(runner.heading) };
        // What changes through a move, and not at its last sample, which is the next move's.
        let small = if past == k + 1 { small_out(own.more[0]) } else { small_out(own.more[0]) * (1.0 - share) + small_out(next.more[0]) * share };
        let (edge, high) = (f32::from(own.more[0]) / 8.0, f32::from(own.more[1]) / 8.0);
        let wall = Vec2::from_angle(turn_out(own.more[0]));
        runner.mode = match own.what {
            What::Ground => Mode::Ground,
            What::Air => Mode::Air,
            What::Reach => {
                runner.wall = Some(Vec2::from_angle(runner.heading) * -1.0);
                Mode::Air
            }
            What::Hang => match held(place, at) {
                Some((ledge, along)) => Mode::Hang { ledge, along, round: 0.0 },
                None => Mode::Air,
            },
            What::Way => {
                let end = if to.what == What::Hang {
                    held(place, to.at).map(|(ledge, along)| WayEnd::Hang { ledge, along })
                } else {
                    climbed(place, from.at, to.at).map(|ledge| WayEnd::Stand { ledge })
                };
                end.map_or(Mode::Air, |end| Mode::Way { from: from.at, via: from.at, to: to.at, step: gone, steps, end })
            }
            What::Vault => Mode::Vault { from: from.at, way, speed: 0.0, edge, top: from.at.z + high, end: level.length().max(edge + 1.0), step: gone },
            What::WallUp => Mode::Wall { out: wall, side: 0.0, step: gone },
            What::WallRight => Mode::Wall { out: wall, side: 1.0, step: gone },
            What::WallLeft => Mode::Wall { out: wall, side: -1.0, step: gone },
            What::Swing => swung(place, at, small, own.more[1] == 1).map_or(Mode::Air, |(bar, along, side)| {
                // By the two samples of it that are nearest.
                let (a, b) = if past > k + 1 { (own, next) } else { (self.sample(k.max(first + 1) - 1), own) };
                let speed = (small_out(b.more[0]) - small_out(a.more[0])) / (b.step - a.step).max(1) as f32 / DT * 12.0;
                Mode::Swing { bar, along, side, angle: small, speed }
            }),
            What::Slide => Mode::Slide { step: gone, tilt: small },
            What::Roll => Mode::Roll { step: gone, steps },
            What::Down => Mode::Down { step: gone },
            What::Rise => Mode::Rise { step: gone, steps },
            What::Dive => Mode::Dive { step: gone, from: from.at, near: from.at, held: 0 },
            What::Crawl => Mode::Crawl { step: gone },
            What::Under => Mode::Under { from: from.at, way, speed: 0.0, edge, wide: 0.0, top: from.at.z + high, low: from.at.z, end: level.length(), step: gone },
        };
        Some(runner)
    }

    /// How fast it came at the move it is in at `step`, if that began right then.
    pub(crate) fn came(&self, step: u32) -> Option<Vec3> {
        let k = self.before(step);
        let own = self.sample(k);
        (own.step == step && own.begins && k > 0).then(|| self.going(k, false) * (1.0 / DT))
    }
}

/// The hold of one who hangs with feet at `feet`: the ledge, and how far along it.
fn held(place: Place<'_>, feet: Vec3) -> Option<(u32, f32)> {
    let far = |id: u32| {
        let ledge = place.ledges.get(id)?;
        let along = ledge.nearest(feet.ground());
        let off = (RUNNER.feet(ledge.at(along), ledge.out) - feet).length();
        (ledge.hang && off < 6.0).then_some((id, along, off))
    };
    (place.ledges.near(feet.ground(), 6.0).into_iter().filter_map(far))
        .min_by(|a, b| a.2.total_cmp(&b.2))
        .map(|(id, along, _)| (id, along))
}

/// The ledge one went up over who was at `from` and stands at `to`, or came down from.
fn climbed(place: Place<'_>, from: Vec3, to: Vec3) -> Option<u32> {
    let (top, foot) = if from.z > to.z { (from, to) } else { (to, from) };
    let far = |id: u32| {
        let ledge = place.ledges.get(id)?;
        let at = ledge.at(ledge.nearest(foot.ground()));
        ((at.z - top.z).abs() < 4.0).then(|| (id, (at.ground() - foot.ground()).length() + (at.ground() - top.ground()).length()))
    };
    (place.ledges.near(lerp(from, to, 0.5).ground(), 10.0).into_iter().filter_map(far)).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(id, _)| id)
}

/// The bar of one who swings with feet at `feet`, how far along it, and the side they were
/// caught on.
fn swung(place: Place<'_>, feet: Vec3, angle: f32, across: bool) -> Option<(u32, f32, f32)> {
    let side = if across { 1.0 } else { -1.0 };
    let far = |(id, bar): (usize, &crate::bar::Bar)| {
        let along = bar.nearest(feet.ground());
        let off = (bar.feet(&RUNNER, along, bar.across * side, angle) - feet).length();
        (off < 6.0).then_some((id as u32, along, off))
    };
    (place.ledges.bars().iter().enumerate().filter_map(far)).min_by(|a, b| a.2.total_cmp(&b.2)).map(|(id, along, _)| (id, along, side))
}

const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// Bytes as letters, four for three, and back.
pub(crate) fn letters(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for three in bytes.chunks(3) {
        let whole = (0..3).fold(0, |whole, k| whole << 8 | u32::from(three.get(k).copied().unwrap_or(0)));
        for k in 0..=three.len() {
            text.push(char::from(LETTERS[(whole >> (18 - 6 * k) & 63) as usize]));
        }
    }
    text
}

pub(crate) fn from_letters(text: &str) -> Result<Vec<u8>, &'static str> {
    let mut bytes = Vec::with_capacity(text.len() / 4 * 3);
    for four in text.as_bytes().chunks(4) {
        if four.len() == 1 {
            return Err("a run is cut off");
        }
        let mut whole = 0;
        for k in 0..4 {
            let value = match four.get(k) {
                Some(letter) => LETTERS.iter().position(|one| one == letter).ok_or("a run has a letter there is not")?,
                None => 0,
            };
            whole = whole << 6 | value as u32;
        }
        bytes.extend((0..four.len() - 1).map(|k| (whole >> (16 - 8 * k)) as u8));
    }
    Ok(bytes)
}

impl From<Track> for String {
    fn from(track: Track) -> String {
        letters(&track.0)
    }
}

impl TryFrom<String> for Track {
    type Error = &'static str;

    /// A track that goes on from step to step, or none.
    fn try_from(text: String) -> Result<Track, &'static str> {
        let track = Track(from_letters(&text)?);
        if !track.0.len().is_multiple_of(SIZE) {
            return Err("a run is cut off");
        }
        let goes = (1..track.len()).all(|k| track.sample(k - 1).step < track.sample(k).step);
        if goes { Ok(track) } else { Err("a run goes back in time") }
    }
}
