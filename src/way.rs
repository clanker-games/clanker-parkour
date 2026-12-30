//! A way on foot from anywhere on the island, or under it, to anywhere else: what the dots of
//! `src/guide.rs` lie on. `docs/directions.md` is the design.
//!
//! It is found on a net of spots and of the ways between them, `src/ways.net`, which
//! `src/net.rs` makes from what stands on the island. The net is no part of the state, and the
//! same for all, so a way is a function of where it begins and ends.

use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::sync::OnceLock;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::areas::in_water;
use crate::geom::Body;
use crate::net::{nearest, walks};
use crate::runner::RUNNER;
use crate::town::town;

/// How wide a cell is: a meter.
const CELL: f32 = 8.0;
/// What the grid is over: the land, the sea one wades in round it, and every tunnel.
const OVER: Rect = Rect::new(-912.0, -1072.0, 1920.0, 2144.0);
const ACROSS: i32 = (OVER.w / CELL) as i32;
const DOWN: i32 = (OVER.h / CELL) as i32;
pub(crate) const CELLS: usize = (ACROSS * DOWN) as usize;
/// Higher than anything stands, and lower than any floor.
pub(crate) const TOP: f32 = 440.0;
pub(crate) const LOW: f32 = -300.0;
/// Where in a cell its spots are, from its middle.
pub(crate) const ASIDE: [(f32, f32); 5] = [(0.0, 0.0), (2.6, 2.6), (-2.6, -2.6), (2.6, -2.6), (-2.6, 2.6)];
/// What a height is a whole number of in the file.
pub(crate) const STEP: f32 = 1.0 / 32.0;
/// The cells round one.
pub(crate) const ROUND: [(i32, i32); 8] = [(1, 0), (0, 1), (-1, 0), (0, -1), (1, 1), (-1, 1), (-1, -1), (1, -1)];

/// What a way costs beside its length, in units of the ground, and for each unit up or down. A
/// climb is slow and has to be seen to be believed, so a ramp or a stair a little way round is
/// better.
const CLIMB: (f32, f32) = (130.0, 5.0);
const DOWN_BY_HANDS: (f32, f32) = (130.0, 3.0);
const LEAP: (f32, f32) = (110.0, 1.0);
const HOP: (f32, f32) = (70.0, 2.0);
const DROP: (f32, f32) = (50.0, 1.0);
/// How far down one is led to drop: a roll is asked for past 56, and one who runs off an edge
/// goes up a little.
pub(crate) const FALLS: f32 = 49.0;
/// How much further a unit is in water, and along a wall.
const WADES: f32 = 3.0;
const TIGHT: f32 = 1.35;

/// How one gets to a place of a way from the one before it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum By {
    Walk,
    /// Down off an edge.
    Drop,
    /// Up on something low, by a jump.
    Hop,
    /// Up a wall by hands, and down one.
    Climb,
    Down,
    /// Over a gap.
    Leap,
}

const BYS: [By; 6] = [By::Walk, By::Drop, By::Hop, By::Climb, By::Down, By::Leap];

/// A place of a way, and how one gets there from the last.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Turn {
    pub at: Vec3,
    pub by: By,
}

/// The cell `at` is in, seen from above.
pub(crate) fn cell_of(at: Vec2) -> Option<u32> {
    let (i, j) = (((at.x - OVER.x) / CELL).floor() as i32, ((at.y - OVER.y) / CELL).floor() as i32);
    ((0..ACROSS).contains(&i) && (0..DOWN).contains(&j)).then_some((j * ACROSS + i) as u32)
}

pub(crate) fn middle(cell: u32) -> Vec2 {
    let (i, j) = (cell as i32 % ACROSS, cell as i32 / ACROSS);
    vec2(OVER.x + (i as f32 + 0.5) * CELL, OVER.y + (j as f32 + 0.5) * CELL)
}

/// The cell so many to the side of one, if there is one.
pub(crate) fn near_cell(cell: u32, (x, y): (i32, i32)) -> Option<u32> {
    let (i, j) = (cell as i32 % ACROSS + x, cell as i32 / ACROSS + y);
    ((0..ACROSS).contains(&i) && (0..DOWN).contains(&j)).then_some((j * ACROSS + i) as u32)
}

/// A place to stand.
#[derive(Clone, Copy, Debug)]
struct Spot {
    at: Vec3,
    cell: u32,
    open: bool,
    wet: bool,
    /// Whether one gets home from it, and from there to anywhere.
    back: bool,
    /// The ways round it on foot, a bit for each of [`ROUND`], to the spot nearest in height.
    walks: u8,
}

pub struct Net {
    /// Of each cell the first of its spots, and past the last cell their number.
    first: Vec<u32>,
    spots: Vec<Spot>,
    /// Of each spot the first of its other links, in the same way, and those: where to and how.
    links: Vec<u32>,
    others: Vec<(u32, By)>,
}

/// The net of the one town.
pub fn net() -> &'static Net {
    static NET: OnceLock<Net> = OnceLock::new();
    NET.get_or_init(|| Net::read(include_bytes!("ways.net")).expect("a net that the example `ways` wrote"))
}

/// A cost as a whole number, so that sums are the same in any order.
fn cost(units: f32) -> u32 {
    (units * 8.0) as u32
}

/// Whether one runs from `a` to `b` in a line, with room to both sides and dry feet.
fn is_line(a: Vec3, b: Vec3) -> bool {
    let wide = Body { radius: 3.6, ..RUNNER.body };
    let count = ((b - a).ground().length() / 12.0).ceil();
    let wet = |k: u32| in_water(crate::geom::lerp(a, b, k as f32 / count));
    (in_water(a) || in_water(b) || !(1..count as u32).any(wet)) && walks(&town().solids, a, b, &wide).is_some_and(|z| (z - b.z).abs() < 1.0)
}

impl Net {
    /// Reads what [`crate::net::made`] wrote, or says nothing for bytes that are no net.
    pub fn read(bytes: &[u8]) -> Option<Net> {
        let mut net = Net { first: Vec::with_capacity(CELLS + 1), spots: Vec::new(), links: Vec::new(), others: Vec::new() };
        // Where to is only known once every cell has its spots.
        let mut to = Vec::new();
        let mut rest = bytes;
        let mut cell = 0;
        while let [count, spots, own @ ..] = rest {
            let mut after = own;
            for _ in 0..*count {
                net.first.push(net.spots.len() as u32);
                after = own;
                for _ in 0..*spots {
                    let [low, high, is, walks, others, more @ ..] = after else { return None };
                    let &(x, y) = ASIDE.get(usize::from(is & 7))?;
                    let z = f32::from(i16::from_le_bytes([*low, *high])) * STEP;
                    let at = (middle(cell) + vec2(x, y)).at_height(z);
                    net.links.push(to.len() as u32);
                    net.spots.push(Spot { at, cell, open: is >> 3 & 1 == 1, wet: is >> 4 & 1 == 1, back: is >> 5 & 1 == 1, walks: *walks });
                    let (links, more) = more.split_at_checked(usize::from(*others) * 2)?;
                    for [aside, how] in links.as_chunks::<2>().0 {
                        let next = near_cell(cell, (i32::from(aside >> 4) - 8, i32::from(aside & 15) - 8))?;
                        to.push((next, u32::from(how >> 3), *BYS.get(usize::from(how & 7))?));
                    }
                    after = more;
                }
                cell += 1;
            }
            rest = after;
        }
        net.first.push(net.spots.len() as u32);
        net.links.push(to.len() as u32);
        if net.first.len() != CELLS + 1 || !rest.is_empty() {
            return None;
        }
        net.others = to.into_iter().map(|(cell, spot, by)| (net.first[cell as usize] + spot, by)).collect();
        Some(net)
    }

    /// The spots of a cell, by their numbers.
    fn of(&self, cell: u32) -> std::ops::Range<u32> {
        self.first[cell as usize]..self.first[cell as usize + 1]
    }

    fn spot(&self, number: u32) -> &Spot {
        &self.spots[number as usize]
    }

    /// Every way from a spot: where to, what it costs and how.
    fn from(&self, number: u32) -> impl Iterator<Item = (u32, u32, By)> {
        let own = self.spot(number);
        let on_foot = ROUND.into_iter().enumerate().filter(|(k, _)| own.walks >> k & 1 == 1).filter_map(|(_, way)| {
            let round = self.of(near_cell(own.cell, way)?);
            let to = round.start + nearest(round.map(|to| self.spot(to).at.z), own.at.z)? as u32;
            Some((to, By::Walk))
        });
        let others = self.links[number as usize] as usize..self.links[number as usize + 1] as usize;
        on_foot.chain(self.others[others].iter().copied()).map(move |(to, by)| {
            let other = self.spot(to);
            let (long, high) = ((other.at - own.at).ground().length(), (other.at.z - own.at.z).abs());
            let more = |(once, each): (f32, f32)| once + each * high;
            let units = match by {
                By::Walk if other.wet => long * WADES,
                By::Walk if own.open && other.open => long,
                By::Walk => long * TIGHT,
                By::Drop => long + more(DROP),
                By::Hop => long + more(HOP),
                By::Climb => long + more(CLIMB),
                By::Down => long + more(DOWN_BY_HANDS),
                By::Leap => long + more(LEAP),
            };
            (to, cost(units), by)
        })
    }

    /// The spot one is at whose feet are at `at`, or else the nearest to right under it: one may
    /// stand where the net does not go, on a bar or far out in the sea. Of those there is a way
    /// back from alone, if that is asked for.
    fn at(&self, at: Vec3, back: bool) -> Option<u32> {
        let [here, under] = [(2.0, Some(2)), (0.35, None)].map(|(high, most)| move || self.nearest(at, back, high, most));
        here().filter(|(far, _)| *far < CELL * 1.5).or_else(under).map(|(_, spot)| spot)
    }

    /// The spot nearest to a place, where a unit up counts for `high`, and how far it is. It is
    /// looked for ring by ring, no more than `most` of them.
    fn nearest(&self, at: Vec3, back: bool, high: f32, most: Option<i32>) -> Option<(f32, u32)> {
        let mut best: Option<(f32, u32)> = None;
        // From outside of it, from its rim on.
        let at = vec3(at.x.clamp(OVER.x, OVER.x + OVER.w - 1.0), at.y.clamp(OVER.y, OVER.y + OVER.h - 1.0), at.z);
        let (i, j) = (((at.x - OVER.x) / CELL).floor() as i32, ((at.y - OVER.y) / CELL).floor() as i32);
        for ring in 0..most.unwrap_or(ACROSS.max(DOWN)) {
            // No spot of this ring or of one further out is nearer than the best.
            if best.is_some_and(|(least, _)| least <= (ring - 1) as f32 * CELL) {
                break;
            }
            for y in (j - ring).max(0)..=(j + ring).min(DOWN - 1) {
                // All of its first and last row, and else the two at its sides.
                let step = if (y - j).abs() == ring || ring == 0 { 1 } else { ring * 2 };
                for x in (i - ring..=i + ring).step_by(step as usize).filter(|x| (0..ACROSS).contains(x)) {
                    for spot in self.of((y * ACROSS + x) as u32).filter(|spot| !back || self.spot(*spot).back) {
                        let to = self.spot(spot).at;
                        let far = (to - at).ground().length() + (to.z - at.z).abs() * high;
                        if best.is_none_or(|(least, _)| far < least) {
                            best = Some((far, spot));
                        }
                    }
                }
            }
        }
        best
    }

    /// The cheapest way from `from` to `to` by the spots of the net, if there is one.
    pub fn way(&self, from: Vec3, to: Vec3) -> Option<Vec<Turn>> {
        let (start, goal) = (self.at(from, true)?, self.at(to, false)?);
        let end = self.spot(goal).at;
        let left = |at: Vec3| cost((end - at).ground().length());
        let mut costs = vec![u32::MAX; self.spots.len()];
        let mut came = vec![(0_u32, By::Walk); self.spots.len()];
        let mut open = BinaryHeap::from([Reverse((left(self.spot(start).at), start, 0))]);
        costs[start as usize] = 0;
        while let Some(Reverse((_, own, so_far))) = open.pop() {
            if own == goal {
                let mut way = Vec::new();
                let mut at = goal;
                while at != start {
                    way.push(Turn { at: self.spot(at).at, by: came[at as usize].1 });
                    at = came[at as usize].0;
                }
                way.push(Turn { at: self.spot(start).at, by: By::Walk });
                way.reverse();
                return Some(way);
            }
            // It was got to by less meanwhile.
            if so_far > costs[own as usize] {
                continue;
            }
            for (to, more, by) in self.from(own) {
                let cost = so_far + more;
                if cost < costs[to as usize] {
                    (costs[to as usize], came[to as usize]) = (cost, (own, by));
                    open.push(Reverse((cost + left(self.spot(to).at), to, cost)));
                }
            }
        }
        None
    }

    /// The same with no more turns than it has to have, from where feet are to where they go, or
    /// as near to that as the net gets.
    pub fn straight(&self, from: Vec3, to: Vec3) -> Option<Vec<Turn>> {
        let mut way = self.way(from, to)?;
        let mut turns = vec![Turn { at: from, by: By::Walk }];
        let mut k = 0;
        let near = |a: Vec3, b: Vec3| (a - b).ground().length() < CELL && (a.z - b.z).abs() < 3.0;
        if near(way[0].at, from) {
            way[0].at = from;
        } else {
            // Down off what one is on, most of the time.
            turns.push(Turn { at: way[0].at, by: if way[0].at.z < from.z - 3.0 { By::Drop } else { By::Walk } });
        }
        if let Some(last) = way.last_mut().filter(|last| near(last.at, to)) {
            last.at = to;
        }
        while k + 1 < way.len() {
            let (own, next) = (way[k].at, way[k + 1]);
            if next.by != By::Walk {
                turns.push(next);
                k += 1;
                continue;
            }
            let last = k + way[k + 1..].iter().take_while(|turn| turn.by == By::Walk).count();
            // Twice as far each time, for as long as it is one line, and then half that on.
            let (mut far, mut more) = (k + 1, 2);
            while more > 0 {
                if far + more <= last && is_line(own, way[far + more].at) {
                    far += more;
                    more *= 2;
                } else {
                    more /= 2;
                }
            }
            turns.push(way[far]);
            k = far;
        }
        Some(turns)
    }

    /// The spots at places that `there` says yes to, by their numbers, and where they are.
    pub fn spots(&self, there: impl Fn(Vec3) -> bool) -> Vec<(u32, Vec3)> {
        self.spots.iter().zip(0..).map(|(spot, number)| (number, spot.at)).filter(|(_, at)| there(*at)).collect()
    }

    /// Where one gets to from a spot, how, and what it costs in units of level ground.
    pub fn next(&self, number: u32) -> impl Iterator<Item = (u32, By, f32)> {
        self.from(number).map(|(to, cost, by)| (to, by, cost as f32 / 8.0))
    }

    /// How many spots and links beside those on foot there are.
    pub fn size(&self) -> (usize, usize) {
        (self.spots.len(), self.others.len())
    }
}
