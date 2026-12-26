//! Ledges, found from the shape of things. No one marks them: [`Ledges::find`]
//! reads the triangles of [`Solids`] and gives every edge a hand can hold, from a
//! block, a mesh of the assets or a building made by code alike.
//!
//! An edge is a ledge where, all at once:
//!
//! - something to hold is on top: a face no steeper than 45 degrees that goes
//!   [`HAND_DEPTH`] in from the edge or more,
//! - hands get there: nothing lies on the edge, and nothing is close above it,
//! - it is worth holding: past the edge the ground is [`LEAST_DROP`] or more down.
//!
//! What passes is cut to where it is true, pieces that go on from one another are
//! made one, and the ends that meet at a corner are linked, so hands go round a
//! building. What a ledge is good for is on it: `hang`, `stand`, `depth` and
//! `drop`. A move that is not built yet, a vault over a wall say, asks these too.
//!
//! The runner asks [`Ledges::near`]. Nothing here is in the game's state.

use engine::prelude::*;

use crate::bar::{self, Bar};
use crate::geom::{Body, Solids, WALKABLE, corner_key, lerp};

/// The least a hand needs on top of an edge, in from it. A tenth of a meter.
pub const HAND_DEPTH: f32 = 0.8;
/// How much air a hand needs over an edge.
pub const HAND_ROOM: f32 = 2.0;
/// The least the ground is under an edge for it to be a ledge. Less is a step.
pub const LEAST_DROP: f32 = 4.0;
/// How far down a drop is measured. A deeper one is this.
pub const DEEPEST: f32 = 400.0;
/// The steepest an edge runs, height for length: hands slide off a steeper one.
const STEEPEST: f32 = 0.85;
/// How far apart an edge is looked at.
const APART: f32 = 1.5;
/// A ledge alone and shorter than this holds no two hands.
pub const SHORTEST: f32 = 3.0;
/// Ends this near each other are one corner.
const CORNER: f32 = 0.7;
/// Hands reach over a gap this wide between two ledges in one line.
const GAP: f32 = 4.0;
/// How wide a cell of the ledges' grid is.
const CELL: f32 = 32.0;

/// How a runner's body is, for where it hangs and stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hanger {
    pub body: Body,
    /// How far the edge is above the feet of one who hangs from it.
    pub reach: f32,
    /// How far the middle of the body is out from the edge.
    pub out: f32,
}

/// Which end of a ledge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    A,
    B,
}

/// What an end of a ledge goes on to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Link {
    pub to: u32,
    pub kind: LinkKind,
    /// How far from either end hands go over to the other ledge. Only a corner
    /// that turns in has any: the body would be in the other wall before the
    /// hands were at the end.
    pub trim: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkKind {
    /// Round the outside of a corner.
    Outer,
    /// Into the corner of two walls.
    Inner,
    /// Over a gap, or on along a wall that hardly turns.
    Along,
}

/// One straight edge to hold.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ledge {
    /// Its ends. For one who hangs from it and faces the wall, `a` is on the
    /// left and `b` on the right.
    pub a: Vec3,
    pub b: Vec3,
    /// The way out from the wall, level, of length 1.
    pub out: Vec2,
    pub length: f32,
    /// How far down the nearest ground is, just out from it, where it is least.
    pub drop: f32,
    /// How far in there is something to hold or stand on, up to 8 units.
    pub depth: f32,
    /// A body has room to hang from it, somewhere along it.
    pub hang: bool,
    /// A body has room to stand on it, somewhere along it.
    pub stand: bool,
    pub at_a: Option<Link>,
    pub at_b: Option<Link>,
    /// The bar it is a side of, by its number.
    pub bar: Option<u32>,
}

impl Ledge {
    /// An edge that holds, nothing more known of it.
    fn bare(raw: &Raw) -> Ledge {
        Ledge {
            a: raw.a,
            b: raw.b,
            out: raw.out,
            length: (raw.b - raw.a).length(),
            drop: DEEPEST,
            depth: 8.0,
            hang: false,
            stand: false,
            at_a: None,
            at_b: None,
            bar: None,
        }
    }

    /// The way from `a` to `b`, level, of length 1.
    pub fn along(&self) -> Vec2 {
        right_of(self.out)
    }

    /// The place `along` units from `a`.
    pub fn at(&self, along: f32) -> Vec3 {
        lerp(self.a, self.b, along / self.length)
    }

    pub fn link(&self, end: End) -> Option<Link> {
        match end {
            End::A => self.at_a,
            End::B => self.at_b,
        }
    }

    pub fn end(&self, end: End) -> Vec3 {
        match end {
            End::A => self.a,
            End::B => self.b,
        }
    }

    /// How far along it the place nearest to `p` is, seen from above.
    pub fn nearest(&self, p: Vec2) -> f32 {
        let level = (self.b - self.a).ground().length();
        let share = (p - self.a.ground()).dot(self.along()) / level;
        share.clamp(0.0, 1.0) * self.length
    }
}

/// The right hand of one who faces a wall whose way out is `out`. Seen from
/// above with y down, they face −`out`, and a quarter turn clockwise from that
/// is their right.
fn right_of(out: Vec2) -> Vec2 {
    -out.perpendicular()
}

/// Every ledge of a place.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ledges {
    list: Vec<Ledge>,
    bars: Vec<Bar>,
    origin: (i32, i32),
    size: (i32, i32),
    cells: Vec<Vec<u32>>,
}

/// An edge as it is found, before the pieces are joined.
#[derive(Clone, Copy, Debug)]
struct Raw {
    a: Vec3,
    b: Vec3,
    out: Vec2,
}

fn cell(v: f32) -> i32 {
    (v / CELL).floor() as i32
}

/// The place a runner stands on after climbing over the edge at `p`, or `None`
/// where there is no room. It is asked when the ledges are found and again as
/// one climbs, so the two cannot differ.
pub fn stand_spot(solids: &Solids, body: &Body, p: Vec3, out: Vec2) -> Option<Vec3> {
    for inward in [body.radius + 0.6, 1.5, HAND_DEPTH] {
        let over = p.ground() - out * inward;
        let Some(floor) = solids.floor(over.at_height(p.z + 3.0), 5.0) else {
            continue;
        };
        if solids.fits(body, floor.at) {
            return Some(floor.at);
        }
    }
    None
}

impl Hanger {
    /// Where the feet are of one who hangs from `p`.
    pub fn feet(&self, p: Vec3, out: Vec2) -> Vec3 {
        (p.ground() + out * self.out).at_height(p.z - self.reach)
    }
}

struct Finder<'a> {
    solids: &'a Solids,
    hanger: &'a Hanger,
}

impl Finder<'_> {
    /// How far down the ground is at `p`, `out` from the edge.
    fn drop(&self, p: Vec3, out: Vec2) -> f32 {
        let from = (p.ground() + out * self.hanger.out).at_height(p.z + 0.3);
        match self.solids.ray(from, from - vec3(0.0, 0.0, DEEPEST)) {
            Some(hit) => p.z - hit.at.z,
            None => DEEPEST,
        }
    }

    /// How far in from the edge the top goes on.
    fn depth(&self, p: Vec3, out: Vec2, rise: f32) -> f32 {
        let mut deep = 0.0;
        for inward in [HAND_DEPTH, 2.0, 4.0, 8.0] {
            let over = p.ground() - out * inward;
            let height = p.z + rise * inward;
            let from = over.at_height(height + 0.8);
            if self.solids.floor(from, 1.6).is_none() || self.solids.inside(from) {
                break;
            }
            deep = inward;
        }
        deep
    }

    /// Whether hands hold at `p`, a place on an edge whose top rises by `rise` a
    /// unit in from it.
    fn holds(&self, p: Vec3, out: Vec2, rise: f32) -> bool {
        let solids = self.solids;
        let up = |v: Vec3, z: f32| v + vec3(0.0, 0.0, z);
        let inward = |by: f32| (p.ground() - out * by).at_height(p.z + rise * by);
        // What fails most is asked first, and what costs most last.
        // Past the edge it goes down, at once and far enough.
        let past = up((p.ground() + out * 1.2).at_height(p.z), 0.3);
        if solids.ray(past, up(past, -1.5)).is_some() {
            return false;
        }
        // Where the fingers go there is air over them.
        let hand = up(inward(0.5), 0.3);
        if solids.ray(hand, up(hand, HAND_ROOM)).is_some() {
            return false;
        }
        // The way there, from in front of the edge and over it.
        let front = up((p.ground() + out).at_height(p.z), 0.6);
        if solids.ray(front, up(inward(HAND_DEPTH), 0.6)).is_some() {
            return false;
        }
        // Something under them.
        if solids.floor(up(inward(HAND_DEPTH - 0.02), 0.6), 1.2).is_none() {
            return false;
        }
        // And neither is inside another thing.
        if solids.inside(hand) || solids.inside(front) {
            return false;
        }
        self.drop(p, out) >= LEAST_DROP
    }
}

/// How many threads look for ledges: as many as there are cores, up to eight. A browser has the one.
fn threads() -> usize {
    const MOST: usize = 8;
    if cfg!(target_arch = "wasm32") { 1 } else { std::thread::available_parallelism().map_or(1, |cores| cores.get().min(MOST)) }
}

/// What `work` makes of each of `all`, in their order, by so many threads. Each is worked out from
/// its own alone, so it is the same by any number of them.
fn at_once<T: Sync, R: Send>(threads: usize, all: &[T], work: impl Fn(&T) -> R + Sync) -> Vec<R> {
    if threads < 2 {
        return all.iter().map(work).collect();
    }
    // By turns, since what is hard is near what is hard.
    let own = |first: usize| all.iter().skip(first).step_by(threads).map(&work).collect::<Vec<R>>();
    let mut made: Vec<_> = std::thread::scope(|scope| {
        let rest: Vec<_> = (1..threads).map(|first| scope.spawn(move || own(first))).collect();
        let mine = own(0);
        std::iter::once(mine).chain(rest.into_iter().map(|one| one.join().expect("it has no way to fail"))).map(Vec::into_iter).collect()
    });
    (0..all.len()).map(|at| made[at % threads].next().expect("one of each")).collect()
}

impl Ledges {
    /// Every ledge of `solids` for a runner built as `hanger`.
    pub fn find(solids: &Solids, hanger: &Hanger) -> Ledges {
        Ledges::find_by(threads(), solids, hanger)
    }

    /// The same, by so many threads. The start of the game waits for it.
    pub fn find_by(threads: usize, solids: &Solids, hanger: &Hanger) -> Ledges {
        let finder = Finder { solids, hanger };
        let mut joined = Joiner::default();
        for span in at_once(threads, &edges(solids), |(edge, rise)| finder.spans(edge, *rise)).into_iter().flatten() {
            joined.add(span);
        }
        let mut list: Vec<Ledge> = joined.all().map(Ledge::bare).collect();
        link(&mut list, hanger);
        // One too short for two hands stays only as the way round a corner. What
        // is left out changes the numbers, so link again.
        list.retain(|ledge| ledge.length >= SHORTEST || (ledge.at_a.is_some() && ledge.at_b.is_some()));
        link(&mut list, hanger);
        let measured = |ledge: &Ledge| {
            let mut ledge = *ledge;
            finder.measure(&mut ledge);
            ledge
        };
        let mut ledges = Ledges::of(at_once(threads, &list, measured));
        ledges.bars = bar::find(solids, hanger, &ledges);
        for (number, bar) in ledges.bars.iter().enumerate() {
            for side in bar.sides {
                ledges.list[side as usize].bar.get_or_insert(number as u32);
            }
        }
        ledges
    }

    pub fn bar(&self, id: u32) -> Option<&Bar> {
        self.bars.get(id as usize)
    }

    pub fn bars(&self) -> &[Bar] {
        &self.bars
    }

    /// The ledges of a list, sorted into the grid.
    fn of(list: Vec<Ledge>) -> Ledges {
        let mut ledges = Ledges { list, ..Ledges::default() };
        let spans = |ledge: &Ledge| {
            let (x, y) = ((ledge.a.x, ledge.b.x), (ledge.a.y, ledge.b.y));
            (cell(x.0.min(x.1)), cell(x.0.max(x.1)), cell(y.0.min(y.1)), cell(y.0.max(y.1)))
        };
        let Some(first) = ledges.list.first().map(spans) else {
            return ledges;
        };
        let all = ledges.list.iter().map(spans).fold(first, |a, b| {
            (a.0.min(b.0), a.1.max(b.1), a.2.min(b.2), a.3.max(b.3))
        });
        ledges.origin = (all.0, all.2);
        ledges.size = (all.1 - all.0 + 1, all.3 - all.2 + 1);
        ledges.cells = vec![Vec::new(); (ledges.size.0 * ledges.size.1) as usize];
        for (index, ledge) in ledges.list.iter().enumerate() {
            let (i0, i1, j0, j1) = spans(ledge);
            for j in j0..=j1 {
                for i in i0..=i1 {
                    let place = (j - all.2) * ledges.size.0 + i - all.0;
                    ledges.cells[place as usize].push(index as u32);
                }
            }
        }
        ledges
    }

    pub fn len(&self) -> usize {
        self.list.len()
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    pub fn get(&self, id: u32) -> Option<&Ledge> {
        self.list.get(id as usize)
    }

    pub fn iter(&self) -> impl ExactSizeIterator<Item = (u32, &Ledge)> {
        self.list.iter().enumerate().map(|(id, ledge)| (id as u32, ledge))
    }

    /// The numbers of the ledges that may pass within `reach` of `p` seen from
    /// above, in order and each once.
    pub fn near(&self, p: Vec2, reach: f32) -> Vec<u32> {
        let mut found = Vec::new();
        let mut cells = 0;
        let (i0, i1) = (cell(p.x - reach).max(self.origin.0), cell(p.x + reach).min(self.origin.0 + self.size.0 - 1));
        let (j0, j1) = (cell(p.y - reach).max(self.origin.1), cell(p.y + reach).min(self.origin.1 + self.size.1 - 1));
        for j in j0..=j1 {
            for i in i0..=i1 {
                let place = (j - self.origin.1) * self.size.0 + i - self.origin.0;
                let own = &self.cells[place as usize];
                if !own.is_empty() {
                    found.reserve(own.len().max(32));
                    found.extend_from_slice(own);
                    cells += 1;
                }
            }
        }
        // One cell has them in order and once.
        if cells > 1 {
            found.sort_unstable();
            found.dedup();
        }
        found
    }
}

/// One side of a triangle: its corners' keys, its thing, the triangle and which side.
type Side = ([(i32, i32, i32); 2], u32, usize, usize);

/// The edges of every top face that no other top face of its thing goes on from,
/// each with how much the top rises a unit in from it.
fn edges(solids: &Solids) -> Vec<(Raw, f32)> {
    let mut sides: Vec<Side> = Vec::new();
    for (index, tri) in solids.tris().iter().enumerate() {
        if tri.normal.z < WALKABLE {
            continue;
        }
        for side in 0..3 {
            let mut key = [corner_key(tri.at[side]), corner_key(tri.at[(side + 1) % 3])];
            key.sort_unstable();
            sides.push((key, tri.piece, index, side));
        }
    }
    let mut order: Vec<usize> = (0..sides.len()).collect();
    order.sort_by_key(|&at| (sides[at].1, sides[at].0));
    let mut alone: Vec<usize> = (order.chunk_by(|&a, &b| (sides[a].1, sides[a].0) == (sides[b].1, sides[b].0)))
        .filter(|same| same.len() == 1)
        .map(|same| same[0])
        .collect();
    // Back in the order the things were added, which is the ledges' order.
    alone.sort_unstable();
    let mut found = Vec::new();
    for at in alone {
        let (_, _, index, side) = sides[at];
        let tri = &solids.tris()[index];
        let (u, v, third) = (tri.at[side], tri.at[(side + 1) % 3], tri.at[(side + 2) % 3]);
        let level = (v - u).ground();
        let length = level.length();
        if length < 0.2 || (v.z - u.z).abs() > STEEPEST * length {
            continue;
        }
        let mut out = (level * (1.0 / length)).perpendicular();
        if (third - u).ground().dot(out) > 0.0 {
            out = -out;
        }
        let (a, b) = if level.dot(right_of(out)) > 0.0 { (u, v) } else { (v, u) };
        let rise = tri.normal.ground().dot(out) / tri.normal.z;
        found.push((Raw { a, b, out }, rise));
    }
    found
}

impl Finder<'_> {
    /// The parts of an edge that hold.
    fn spans(&self, edge: &Raw, rise: f32) -> Vec<Raw> {
        let length = (edge.b - edge.a).length();
        // The very ends are on a corner, where a ray may go either side of it.
        let inset = (0.05 / length).min(0.25);
        let share = |k: usize, of: usize| inset + (1.0 - 2.0 * inset) * k as f32 / of as f32;
        let holds = |s: f32| self.holds(lerp(edge.a, edge.b, s), edge.out, rise);
        let count = ((length / APART).ceil() as usize).max(2);
        // Between a place that holds and one that does not, where it stops.
        let stops = |mut good: f32, mut bad: f32| {
            for _ in 0..9 {
                let middle = (good + bad) * 0.5;
                if holds(middle) {
                    good = middle;
                } else {
                    bad = middle;
                }
            }
            good
        };
        let mut found = Vec::new();
        let mut from: Option<f32> = None;
        let mut before = (0.0, false);
        for k in 0..=count {
            let s = share(k, count);
            let now = holds(s);
            if now && !before.1 {
                from = Some(if k == 0 { 0.0 } else { stops(s, before.0) });
            }
            if !now && before.1 {
                let to = stops(before.0, s);
                found.push((from.take().expect("it began"), to));
            }
            before = (s, now);
        }
        if let Some(from) = from {
            found.push((from, 1.0));
        }
        (found.into_iter())
            .map(|(from, to)| Raw {
                a: lerp(edge.a, edge.b, from),
                b: lerp(edge.a, edge.b, to),
                out: edge.out,
            })
            .filter(|raw| (raw.b - raw.a).length() > 0.3)
            .collect()
    }

    /// Works out what a ledge is good for.
    fn measure(&self, ledge: &mut Ledge) {
        let count = ((ledge.length / 2.0).ceil() as usize).max(2);
        for k in 0..=count {
            let p = lerp(ledge.a, ledge.b, (k as f32 + 0.02) / (count as f32 + 0.04));
            ledge.drop = ledge.drop.min(self.drop(p, ledge.out));
            if ledge.depth > HAND_DEPTH {
                // A joined edge may be of tops of several slopes: level is near
                // enough.
                ledge.depth = ledge.depth.min(self.depth(p, ledge.out, 0.0).max(HAND_DEPTH));
            }
            let body = &self.hanger.body;
            ledge.hang = ledge.hang || self.solids.fits(body, self.hanger.feet(p, ledge.out));
            ledge.stand = ledge.stand || stand_spot(self.solids, body, p, ledge.out).is_some();
        }
    }
}

/// Edges that lie on one line and touch or overlap, made one as they come.
#[derive(Default)]
struct Joiner {
    list: Vec<Option<Raw>>,
    cells: std::collections::BTreeMap<(i32, i32), Vec<usize>>,
}

impl Joiner {
    fn cells_of(raw: &Raw) -> Vec<(i32, i32)> {
        let (x, y) = ((raw.a.x, raw.b.x), (raw.a.y, raw.b.y));
        let mut cells = Vec::new();
        for j in cell(y.0.min(y.1) - 0.5)..=cell(y.0.max(y.1) + 0.5) {
            for i in cell(x.0.min(x.1) - 0.5)..=cell(x.0.max(x.1) + 0.5) {
                cells.push((i, j));
            }
        }
        cells
    }

    fn add(&mut self, raw: Raw) {
        let mut raw = raw;
        loop {
            let mut other = None;
            'look: for key in Joiner::cells_of(&raw) {
                for &index in self.cells.get(&key).into_iter().flatten() {
                    if let Some(kept) = &self.list[index]
                        && let Some(both) = join(kept, &raw)
                    {
                        other = Some((index, both));
                        break 'look;
                    }
                }
            }
            let Some((index, both)) = other else {
                break;
            };
            self.list[index] = None;
            raw = both;
        }
        let index = self.list.len();
        self.list.push(Some(raw));
        for key in Joiner::cells_of(&raw) {
            self.cells.entry(key).or_default().push(index);
        }
    }

    fn all(&self) -> impl Iterator<Item = &Raw> {
        self.list.iter().flatten()
    }
}

/// The two as one, where they lie on one line and touch or overlap.
fn join(one: &Raw, two: &Raw) -> Option<Raw> {
    if one.out.dot(two.out) < 0.999_8 {
        return None;
    }
    // Along the longer one's line.
    let (long, short) = if (one.b - one.a).length() >= (two.b - two.a).length() { (one, two) } else { (two, one) };
    let length = (long.b - long.a).length();
    let way = (long.b - long.a) * (1.0 / length);
    let off = |p: Vec3| (p - long.a - way * (p - long.a).dot(way)).length();
    if off(short.a) > 0.2 || off(short.b) > 0.2 {
        return None;
    }
    let (from, to) = ((short.a - long.a).dot(way), (short.b - long.a).dot(way));
    if from > length + 0.2 || to < -0.2 {
        return None;
    }
    Some(Raw {
        a: if from < 0.0 { short.a } else { long.a },
        b: if to > length { short.b } else { long.b },
        out: long.out,
    })
}

/// Links each ledge's ends to the ledges that go on from them.
fn link(list: &mut [Ledge], hanger: &Hanger) {
    for ledge in list.iter_mut() {
        (ledge.at_a, ledge.at_b) = (None, None);
    }
    // Every ledge's `a`, by cell.
    let mut starts: std::collections::BTreeMap<(i32, i32), Vec<usize>> = Default::default();
    for (index, ledge) in list.iter().enumerate() {
        starts.entry((cell(ledge.a.x), cell(ledge.a.y))).or_default().push(index);
    }
    for index in 0..list.len() {
        let one = list[index];
        let mut best: Option<(f32, usize, LinkKind)> = None;
        for j in cell(one.b.y - GAP)..=cell(one.b.y + GAP) {
            for i in cell(one.b.x - GAP)..=cell(one.b.x + GAP) {
                for &other in starts.get(&(i, j)).into_iter().flatten() {
                    let two = list[other];
                    if other == index || two.at_a.is_some() {
                        continue;
                    }
                    let gap = two.a - one.b;
                    let apart = gap.length();
                    let facing = one.out.dot(two.out);
                    let turn = one.out.x * two.out.y - one.out.y * two.out.x;
                    let kind = if apart <= CORNER && facing > -0.5 {
                        if facing > 0.99 {
                            LinkKind::Along
                        } else if turn < 0.0 {
                            LinkKind::Outer
                        } else {
                            LinkKind::Inner
                        }
                    } else if facing > 0.99
                        && apart <= GAP
                        && gap.z.abs() <= 1.0
                        && gap.ground().dot(one.along()) > 0.8 * apart
                    {
                        LinkKind::Along
                    } else {
                        continue;
                    };
                    if best.is_none_or(|(least, _, _)| apart < least) {
                        best = Some((apart, other, kind));
                    }
                }
            }
        }
        let Some((_, other, kind)) = best else {
            continue;
        };
        let trim = if kind == LinkKind::Inner {
            // The body, `out` from both edges, is where the two lines cross:
            // `out` times the tangent of half the turn along either.
            let turn = list[other].out.angle() - one.out.angle();
            let half = trig::atan2(trig::sin(turn), trig::cos(turn)).abs() * 0.5;
            hanger.out * trig::tan(half)
        } else {
            0.0
        };
        list[index].at_b = Some(Link { to: other as u32, kind, trim });
        list[other].at_a = Some(Link { to: index as u32, kind, trim });
    }
}
