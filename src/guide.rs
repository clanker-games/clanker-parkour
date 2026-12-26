//! Directions to a race, asked for on the phone: dots on the ground from where one is to its
//! first flag, on a way that `src/way.rs` finds. One runs along them, or goes another way and
//! has them laid anew from there. They end at the flag. `docs/directions.md` is the design.
//!
//! A [`Guide`] is its player's own, in their [`Seat`], and no one else sees it. The dots are laid
//! once, as the way is found, and only looked up after that.

use std::sync::{Mutex, PoisonError};

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::areas::{WATER, in_water, underground};
use crate::figure::turned;
use crate::flags::{self, Cloth, UNDER_TOLD};
use crate::geom::{Solids, lerp};
use crate::menu::{DIM, GOLD};
use crate::race::{Course, NEAR, Races};
use crate::runner::{Mode, RUNNER};
use crate::town::{paint, town};
use crate::way::{By, Turn, net};
use crate::{Event, Seat, World, phone};

/// Nearer to a race than this one sees its flag, and is offered no directions: 20 meters.
pub const CLOSE: f32 = 160.0;
/// How far one dot is from the next, and from the middle to the rim of one.
const EACH: f32 = 14.0;
const WIDE: f32 = 2.3;
/// How far over the floor a dot is, so that no rug or mark on a road is over it.
const OVER: f32 = 0.7;
/// How far from the dots one may be and still be on the way, and the steps after which one who
/// is further off has them laid anew. Further than `LOST` one was put somewhere else.
const OFF: f32 = 34.0;
const LEVEL: f32 = 5.5;
const WAITS: u32 = 40;
const LOST: f32 = 160.0;
/// How many dots ahead are seen, from where on they get smaller, and how many are still going
/// behind one.
const AHEAD: usize = 34;
const FADES: usize = 24;
const BEHIND: usize = 3;
/// How many come up in a step, once they are laid.
const COMES: f32 = 0.6;
/// How far on along the way one may be found to be in a step, in dots.
const ON: usize = 8;
/// How near the top of a climb one is up there.
const UP_THERE: f32 = 9.0;
/// Steps it is told where they lead to.
const TOLD: u32 = 300;

/// A dot, and how one gets to it from the one before.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Dot {
    pub at: Vec3,
    pub by: By,
}

/// The way one is shown.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Guide {
    pub to: Course,
    pub dots: Vec<Dot>,
    /// The dot one is at, all before it behind them.
    pub at: u32,
    /// Steps since it was asked for, since the dots were laid, and that one is off them.
    pub asked: u32,
    pub laid: u32,
    pub off: u32,
}

/// The dots of a way: on level ground wherever there is some near by, so that none is half in a
/// step of a stair, and none in the air where one leaps or climbs. Each is as far from the end
/// as before when the way there is found anew, so most of them stay where they are.
fn laid(solids: &Solids, way: &[Turn]) -> Vec<Dot> {
    let floor = |at: Vec3| solids.floor(at + vec3(0.0, 0.0, RUNNER.body.lift), RUNNER.body.lift + 4.0).map(|hit| hit.at);
    let mut dots: Vec<Dot> = Vec::new();
    // One stretch on foot after another, each from where the last leap or climb gets one.
    for stretch in way.chunk_by(|_, next| next.by == By::Walk) {
        dots.push(Dot { at: stretch[0].at, by: stretch[0].by });
        let long: f32 = stretch.windows(2).map(|two| (two[1].at - two[0].at).ground().length()).sum();
        let (mut gone, mut z) = (0.0, stretch[0].at.z);
        // The first is less than two apart from where it begins, and the last at its end.
        let mut left = (long / EACH - 0.5).floor().max(0.0);
        for two in stretch.windows(2) {
            let far = (two[1].at - two[0].at).ground().length();
            let count = (far / 2.0).ceil().max(1.0) as u32;
            for k in 1..=count {
                let at = lerp(two[0].at, two[1].at, k as f32 / count as f32).ground();
                z = floor(at.at_height(z)).map_or(z, |floor| floor.z);
                gone += far / count as f32;
                if long - gone <= left * EACH + 0.01 {
                    dots.push(Dot { at: at.at_height(z), by: By::Walk });
                    left -= 1.0;
                }
            }
        }
    }
    // Where one goes up, down or over from and to is right as it is.
    let is_held: Vec<bool> = (0..dots.len()).map(|k| dots[k..dots.len().min(k + 2)].iter().any(|dot| dot.by != By::Walk)).collect();
    for (dot, is_held) in dots.iter_mut().zip(is_held) {
        // A stair is level by the width of a foot, a little on or back.
        let level = |at: Vec3| [vec2(1.4, 0.0), vec2(-1.4, 0.0), vec2(0.0, 1.4), vec2(0.0, -1.4)].into_iter().all(|to| floor(at + to.at_height(0.0)).is_some_and(|floor| (floor.z - at.z).abs() < 0.2));
        let ways = [(1.2, 0.0), (-1.2, 0.0), (0.0, 1.2), (0.0, -1.2), (2.2, 0.0), (-2.2, 0.0), (0.0, 2.2), (0.0, -2.2)];
        if !is_held
            && !level(dot.at)
            && let Some(at) = ways.into_iter().filter_map(|(x, y)| floor(dot.at + vec3(x, y, 0.0))).find(|at| level(*at))
        {
            dot.at = at;
        }
        // In eighths, as they are written in every copy of the state.
        dot.at = vec3((dot.at.x * 8.0).round() / 8.0, (dot.at.y * 8.0).round() / 8.0, (dot.at.z * 8.0).round() / 8.0);
        if in_water(dot.at) {
            dot.at.z = if dot.at.z < underground::DEEP { dot.at.z + underground::WADE } else { WATER } + 0.1;
        }
    }
    dots
}

/// The dots from one place to another. A match goes over the same step many times, so the last
/// few are kept: they are the same for the same two places.
fn dots(from: Vec3, to: Vec3) -> Vec<Dot> {
    type Known = Vec<(Vec3, Vec3, Vec<Dot>)>;
    static KNOWN: Mutex<Known> = Mutex::new(Vec::new());
    const KEPT: usize = 12;
    let mut known = KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some((.., dots)) = known.iter().find(|(a, b, _)| (*a, *b) == (from, to)) {
        return dots.clone();
    }
    let way = net().straight(from, to).unwrap_or_else(|| vec![Turn { at: from, by: By::Walk }]);
    let dots = laid(&town().solids, &way);
    if known.len() >= KEPT {
        known.remove(0);
    }
    known.push((from, to, dots.clone()));
    dots
}

impl Seat {
    /// Whether they may ask for the way to a race: not at a training place, nor by the flag.
    pub fn may_ask(&self, races: &Races, course: Course) -> bool {
        let start = races.ends(course).filter(|_| self.run.is_none() && !races.is_lost(course));
        self.is_led_to(course) || start.is_some_and(|(start, _)| (start.at - self.runner.pos).length() > CLOSE)
    }

    /// Whether dots lead them to a race.
    pub fn is_led_to(&self, course: Course) -> bool {
        self.guide.as_ref().is_some_and(|guide| guide.to == course)
    }

    /// Lays dots to a race, or takes up those that lead to it.
    pub(crate) fn asks_the_way(&mut self, course: Course, races: &Races, index: usize, events: &mut Vec<Event>) {
        let id = index as u32;
        if self.is_led_to(course) {
            self.guide = None;
            events.push(Event::WayEnded { seat: id, there: false });
            return;
        }
        let Some((start, _)) = races.ends(course).filter(|_| self.may_ask(races, course)) else {
            return;
        };
        // One asks to run there, and not to go on with a race.
        if self.racing.take_if(|racing| racing.course.is_some()).is_some_and(|racing| racing.done.is_none()) {
            events.push(Event::RaceLeft { seat: id });
        }
        self.guide = Some(Guide { to: course, dots: dots(self.runner.pos, start.at), at: 0, asked: 0, laid: 0, off: 0 });
        events.push(Event::WayAsked { seat: id });
    }

    /// How far along the dots they are, after their runner's step, and whether they are there.
    pub(crate) fn follows(&mut self, index: usize, races: &Races, events: &mut Vec<Event>) {
        let Some(guide) = &mut self.guide else {
            return;
        };
        let id = index as u32;
        // Its flags may be taken up meanwhile.
        let Some((start, _)) = races.ends(guide.to).filter(|_| !(guide.asked.is_multiple_of(64) && races.is_lost(guide.to))) else {
            self.guide = None;
            events.push(Event::WayEnded { seat: id, there: false });
            return;
        };
        // It waits for one who is elsewhere for a while, and is there again after that.
        if self.run.is_some() || self.racing.as_ref().is_some_and(|racing| racing.course.is_some() && racing.done.is_none()) {
            if self.racing.as_ref().is_some_and(|racing| racing.course == Some(guide.to)) {
                self.guide = None;
            }
            return;
        }
        let pos = self.runner.pos;
        if (start.at - pos).length() < NEAR {
            self.guide = None;
            events.push(Event::WayEnded { seat: id, there: true });
            return;
        }
        (guide.asked, guide.laid) = (guide.asked.saturating_add(1), guide.laid.saturating_add(1));
        let own = guide.at as usize;
        let stands = self.runner.mode == Mode::Ground;
        let near = (own.saturating_sub(2)..guide.dots.len().min(own + ON)).map(|k| (guide.away(pos, k), k)).min_by(|a, b| a.0.total_cmp(&b.0));
        // One who stands well under a dot, or over it, is beside a stair and not on it.
        let near = near.map(|(away, k)| (if stands && (guide.dots[k].at.z - pos.z).abs() > LEVEL { away.max(OFF) } else { away }, k));
        let (away, at) = near.unwrap_or((f32::MAX, own));
        if away < OFF {
            // On the way up a wall one is not there yet, and it is shown still.
            let off = guide.dots[at].at - pos;
            let there = match guide.dots[at].by {
                By::Walk => true,
                // Down, wherever by it one lands.
                By::Drop | By::Down => stands && off.z.abs() < LEVEL,
                By::Hop | By::Climb | By::Leap => off.length() < UP_THERE,
            };
            (guide.at, guide.off) = ((if there { at } else { at.saturating_sub(1) }).max(own) as u32, 0);
            return;
        }
        guide.off += 1;
        // Laid anew from where their feet are next.
        if stands && (guide.off > WAITS || away > LOST) {
            (guide.dots, guide.at, guide.laid, guide.off) = (dots(pos, start.at), 0, 0, 0);
        }
    }
}

impl Guide {
    /// How far one at `pos` is from a dot, or from the way between it and the last one: up a wall
    /// or over a gap there are none.
    fn away(&self, pos: Vec3, k: usize) -> f32 {
        let own = self.dots[k];
        if own.by == By::Walk || k == 0 {
            return (own.at - pos).length();
        }
        let from = self.dots[k - 1].at;
        let way = own.at - from;
        let share = ((pos - from).dot(way) / way.dot(way).max(1.0)).clamp(0.0, 1.0);
        (from + way * share - pos).length()
    }

    /// How large a dot is seen, from 0 to 1.
    fn size(&self, k: usize) -> f32 {
        let (own, come) = (self.at as usize, self.laid as f32 * COMES);
        if k <= own {
            // Behind one they go, one after another.
            return 1.0 - (own - k + 1) as f32 / (BEHIND + 1) as f32;
        }
        let far = k - own;
        let ends = 1.0 - (far.saturating_sub(FADES)) as f32 / (AHEAD - FADES) as f32;
        ends.min(come - far as f32).clamp(0.0, 1.0)
    }

    /// The next place that is not gone to on foot, no more than so many dots ahead: the dot before
    /// it and the one after.
    fn turn(&self, most: usize) -> Option<(Dot, Dot)> {
        let own = self.at as usize;
        let next = (own + 1..self.dots.len().min(own + most)).find(|k| self.dots[*k].by != By::Walk)?;
        Some((self.dots[next - 1], self.dots[next]))
    }
}

/// Whether the dots of a seat are seen now.
fn seen(seat: &Seat) -> Option<&Guide> {
    let races = seat.racing.as_ref().is_some_and(|racing| racing.course.is_some() && racing.done.is_none());
    seat.guide.as_ref().filter(|_| seat.run.is_none() && !races)
}

/// Draws the dots of seat `index` and what shows where to climb, for them alone.
pub fn draw(d: &mut DrawList, world: &World, index: usize, eye: Vec3) {
    let Some(guide) = world.seat(index).and_then(seen) else {
        return;
    };
    let solids = &town().solids;
    let own = guide.at as usize;
    for k in own.saturating_sub(BEHIND)..guide.dots.len().min(own + AHEAD) {
        let (dot, size) = (guide.dots[k], guide.size(k));
        if size <= 0.02 {
            continue;
        }
        // Larger further off, as flags are, and as flat as what it lies on.
        let scale = WIDE * size * ((dot.at - eye).length() / 120.0).clamp(1.0, 2.6);
        let solid = d.solid("dot", dot.at + vec3(0.0, 0.0, OVER)).scale(scale);
        let hit = solids.floor(dot.at + vec3(0.0, 0.0, 1.0), 2.0).filter(|hit| hit.normal.z < 0.995);
        let solid = match hit {
            Some(hit) => solid.orient(turned(hit.normal, vec3(0.0, 1.0, 0.0))),
            None => solid,
        };
        solid.no_shadow().shine(0.75).tag("way", k as u32);
    }
    for (k, next) in (own + 1..guide.dots.len().min(own + FADES)).filter(|k| guide.dots[*k].by != By::Walk).enumerate() {
        if guide.size(next) > 0.5 {
            points(d, guide.dots[next - 1].at, guide.dots[next], world.tick, k as u32);
        }
    }
}

/// Chevrons that go up the wall one climbs, or on over the gap one leaps, from where that begins.
fn points(d: &mut DrawList, from: Vec3, to: Dot, tick: u32, id: u32) {
    let line = (to.at - from).ground().normalized();
    let side = line.perpendicular();
    let up = matches!(to.by, By::Climb | By::Hop);
    let (go, foot) = match to.by {
        By::Climb => (vec3(0.0, 0.0, 1.0), from + line.at_height(8.0)),
        By::Hop => (vec3(0.0, 0.0, 1.0), from + line.at_height(3.0)),
        _ => (line.at_height(0.0), from + line.at_height(3.0)),
    };
    let long = if to.by == By::Hop { 9.0 } else { 24.0 };
    const COUNT: u32 = 3;
    for k in 0..COUNT {
        let share = ((tick as f32 / 50.0) + k as f32 / COUNT as f32).fract();
        let at = foot + go * (share * long);
        // In at the foot and out at the top.
        let size = (share * 4.0).min((1.0 - share) * 4.0).min(1.0);
        for hand in [-1.0, 1.0] {
            let arm = side.at_height(0.0) * hand - go * 0.75;
            let middle = at + arm * (1.7 * size);
            let face = if up { line.at_height(0.0) } else { vec3(0.0, 0.0, 1.0) };
            d.block(middle, vec3(0.9, 4.4, 0.9) * size, paint::GOLD).orient(turned(face, arm)).no_shadow().shine(0.9).tag("way_up", id * COUNT + k);
        }
    }
}

/// What is told of the way: where to for a while, where the flag is, and what to do at a wall.
pub fn told(world: &World, index: usize, camera: &Camera3, d: &mut DrawList) {
    let Some(seat) = world.seat(index) else {
        return;
    };
    let Some(guide) = seen(seat) else {
        return;
    };
    let races = &world.races;
    let Some((start, _)) = races.ends(guide.to) else {
        return;
    };
    let tag = world.tag.as_ref().is_some_and(|round| round.has(index, seat.who));
    // A round of tag has its own arrow, and a flag one stands by its own card.
    if tag {
        return;
    }
    if seat.racing.is_none() && races.near(seat.runner.pos).is_none() && guide.asked < TOLD {
        flags::card(d, None, &[(format!("Follow the dots to {}", races.title(guide.to)), GOLD), (format!("{} to turn them off", phone::called(seat)), DIM)]);
    }
    flags::pointer(d, seat, camera, (start.at, flags::OVER_FLAG), flags::color(races.top(guide.to)), Cloth::Plain, UNDER_TOLD);
    if seat.hand.no.is_some() || seat.hand.asks.is_some() || seat.hand.waits > 0 || seat.runner.mode != Mode::Ground {
        return;
    }
    let said = match guide.turn(4).map(|(_, next)| next.by) {
        Some(By::Climb) => "Climb up here",
        Some(By::Leap) => "Jump over from here",
        Some(By::Hop) => "Jump up here",
        Some(By::Down) => "{drop} at the edge to hang from it, then go down",
        // A flag on a thing that no way was found up on.
        None if guide.at as usize + 3 >= guide.dots.len() && guide.dots.last().is_some_and(|last| (last.at - start.at).length() > NEAR + 4.0) => "The flag is close. Find your own way to it!",
        _ => return,
    };
    flags::middle(d, 280.0, said, GOLD);
}
