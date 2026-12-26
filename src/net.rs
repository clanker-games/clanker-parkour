//! Makes the net that ways are found on, `src/ways.net`, which `src/way.rs` reads: every spot
//! feet can stand on in each cell of a grid over the island and under it, and how one gets from
//! each to those round it: on foot, down off an edge, up by a jump or by hands from ledge to
//! ledge, or over a gap.
//!
//! No spot and no link is marked by hand: all of it is asked of [`Solids`] and [`Ledges`]. That
//! takes a second or two, so it is done ahead: `cargo run -q --release --example ways` writes the
//! file, and a test fails when it is not what [`made`] gives.

use std::sync::atomic::{AtomicUsize, Ordering};

use engine::prelude::*;

use crate::areas::in_water;
use crate::geom::{Body, Solids, lerp};
use crate::ledge::Ledges;
use crate::runner::{Mode, Moves, RUNNER, Runner, Want};
use crate::town::Town;
use crate::Tuning;
use crate::way::{Turn, ASIDE, By, CELLS, FALLS, LOW, ROUND, STEP, TOP, cell_of, middle, near_cell};

/// Two spots of a cell are at least so far over one another.
const FLIGHT: f32 = 3.0;
/// How high a jump puts feet on something, how high hands get from the ground, and how far over
/// one ledge the next one may be. All of them a little less than a runner does.
const JUMPS: f32 = 12.0;
const HANDS: f32 = 33.0;
const HOPS: f32 = 12.0;
/// How many cells a leap goes at the most, and how much higher and lower it may end.
const LEAPS: i32 = 6;
const LEAP_UP: f32 = 12.0;
/// And how much higher where hands catch the edge.
const LEAP_HANDS: f32 = 21.0;
const LEAP_DOWN: f32 = 40.0;

/// A place to stand in a cell.
#[derive(Clone, Copy, Debug)]
struct Spot {
    at: Vec3,
    /// Which of [`ASIDE`] it is at.
    aside: u8,
    /// Whether all round it is as level and as free as it is.
    open: bool,
    wet: bool,
}

struct Maker<'a> {
    town: &'a Town,
    solids: &'a Solids,
    ledges: &'a Ledges,
    moves: Moves,
    spots: Vec<Vec<Spot>>,
}

/// What `work` gives for each cell, on `threads` threads.
fn each_cell<R: Send>(threads: usize, work: impl Fn(u32) -> R + Sync) -> Vec<R> {
    const ROW: usize = 64;
    let next = AtomicUsize::new(0);
    let some = || {
        let mut done = Vec::new();
        loop {
            let from = next.fetch_add(ROW, Ordering::Relaxed);
            if from >= CELLS {
                return done;
            }
            done.extend((from..(from + ROW).min(CELLS)).map(|cell| (cell, work(cell as u32))));
        }
    };
    let mut done = std::thread::scope(|scope| {
        let others: Vec<_> = (1..threads).map(|_| scope.spawn(some)).collect();
        let mut done = some();
        for other in others {
            done.extend(other.join().unwrap_or_else(|payload| std::panic::resume_unwind(payload)));
        }
        done
    });
    done.sort_unstable_by_key(|(cell, _)| *cell);
    done.into_iter().map(|(_, made)| made).collect()
}

impl Maker<'_> {
    fn floor(&self, at: Vec3, up: f32, down: f32) -> Option<Vec3> {
        self.solids.floor(at + vec3(0.0, 0.0, up), up + down).map(|hit| hit.at)
    }

    fn fits(&self, at: Vec3) -> bool {
        self.solids.fits(&RUNNER.body, at)
    }

    /// Whether there is nothing but level floor a cell round `at`.
    fn is_open(&self, at: Vec3) -> bool {
        let wide = Body { radius: 5.5, ..RUNNER.body };
        let level = |x: f32, y: f32| self.floor(at + vec3(x, y, 0.0), 1.0, 1.0).is_some_and(|floor| (floor.z - at.z).abs() < 0.5);
        self.solids.fits(&wide, at) && [(6.5, 6.5), (-6.5, 6.5), (6.5, -6.5), (-6.5, -6.5)].into_iter().all(|(x, y)| level(x, y))
    }

    fn spots_of(&self, cell: u32) -> Vec<Spot> {
        let mut spots: Vec<Spot> = Vec::new();
        // Its middle is enough where all is open, and else there may be room beside that.
        for (aside, (x, y)) in ASIDE.into_iter().enumerate() {
            let at = middle(cell) + vec2(x, y);
            let mut z = TOP;
            while let Some(hit) = self.solids.floor(at.at_height(z), z - LOW) {
                z = hit.at.z - 1.0;
                if spots.iter().all(|spot| (spot.at.z - hit.at.z).abs() > FLIGHT) && self.fits(hit.at) {
                    spots.push(Spot { at: hit.at, aside: aside as u8, open: self.is_open(hit.at), wet: in_water(hit.at) });
                }
            }
            if !spots.is_empty() && spots.iter().all(|spot| spot.open) {
                break;
            }
        }
        // From the lowest up.
        spots.sort_by(|a, b| a.at.z.total_cmp(&b.at.z));
        spots
    }

    /// Whether feet get from `a` to `b` in a straight line with no jump.
    fn walks(&self, a: Vec3, b: Vec3) -> bool {
        walks(self.solids, a, b, &RUNNER.body).is_some_and(|z| (z - b.z).abs() < 1.0)
    }

    /// Whether a body gets over from `a` to `b` at the height `z`.
    fn passes(&self, a: Vec3, b: Vec3, z: f32) -> bool {
        let count = ((b - a).ground().length() / 3.0).ceil() as u32;
        (0..=count).all(|k| self.fits(lerp(a, b, k as f32 / count as f32).ground().at_height(z)))
    }

    /// Whether one comes down on `b` who runs off the edge at `a`.
    fn drops(&self, a: Vec3, b: Vec3) -> bool {
        let deep = a.z - b.z;
        let count = (deep / 8.0).ceil() as u32;
        self.passes(a, b, a.z + 0.5) && (0..count).all(|k| self.fits(b + vec3(0.0, 0.0, deep * k as f32 / count as f32)))
    }

    /// Whether hands get one from `a` up to `b`, from ledge to ledge.
    fn climbs(&self, a: Vec3, b: Vec3) -> bool {
        let (middle, back) = (lerp(a, b, 0.5).ground(), (a - b).ground().normalized());
        let mut holds: Vec<(f32, bool)> = (self.ledges.near(middle, 7.0).into_iter())
            .filter_map(|id| self.ledges.get(id))
            .filter(|ledge| (ledge.hang || ledge.stand) && ledge.bar.is_none() && ledge.out.dot(back) > 0.75)
            .map(|ledge| (ledge.at(ledge.nearest(middle)), ledge.stand))
            .filter(|(at, _)| (at.ground() - middle).length() < 7.0 && at.z > a.z + 5.0 && at.z < b.z + 6.5)
            .map(|(at, stand)| (at.z, stand))
            .collect();
        holds.sort_by(|one, other| one.0.total_cmp(&other.0));
        let (mut at, mut far) = (a.z, HANDS);
        for (z, stand) in holds {
            if z > at + far {
                return false;
            }
            if stand && (b.z - 3.0..b.z + 6.5).contains(&z) {
                return true;
            }
            (at, far) = (z, HOPS);
        }
        false
    }

    /// Whether a run and a jump get one from the edge at `a` over to `b`, with a step to run: onto
    /// it, or with hands on its edge and up.
    fn leaps(&self, a: Vec3, b: Vec3) -> bool {
        let ahead = (b - a).ground().normalized();
        let along = |by: f32| a + (ahead * by).at_height(0.0);
        // Over a gap, and not over ground one may walk on.
        if self.floor(along(7.0), RUNNER.body.lift, 3.6).is_some() || walks(self.solids, a, along(-12.0), &RUNNER.body).is_none() {
            return false;
        }
        if b.z - a.z <= LEAP_UP {
            return self.passes(a, b, a.z.max(b.z) + 4.0);
        }
        // Its edge is before it, and nothing between the two.
        let edges = self.ledges.near(b.ground(), 9.0).into_iter().filter_map(|id| self.ledges.get(id));
        let mut edge = edges.filter(|ledge| ledge.stand && ledge.out.dot(ahead) < -0.7).map(|ledge| ledge.at(ledge.nearest(b.ground())));
        let hands = |edge: Vec3| (edge - b).ground().length() < 9.0 && (edge.z - b.z).abs() < 3.0;
        edge.rfind(|edge| hands(*edge)).is_some_and(|edge| {
            let far = (edge - a).ground().dot(ahead) - RUNNER.out - 1.0;
            far < 38.0 && self.passes(a, along(far), a.z + 6.0)
        })
    }

    fn link(&self, a: &Spot, b: &Spot) -> Option<By> {
        let up = b.at.z - a.at.z;
        if a.open && b.open && up.abs() < 0.5 || up.abs() < 9.0 && self.walks(a.at, b.at) {
            return Some(By::Walk);
        }
        if up < -FLIGHT {
            return if -up <= FALLS && self.drops(a.at, b.at) {
                Some(By::Drop)
            } else {
                // Down by the ledges one gets up by.
                self.climbs(b.at, a.at).then_some(By::Down)
            };
        }
        if up > FLIGHT && up <= JUMPS && self.passes(a.at, b.at, b.at.z + 0.5) {
            return Some(By::Hop);
        }
        (up > 5.0 && self.climbs(a.at, b.at)).then_some(By::Climb)
    }

    /// Whether a runner who stands at `a` gets to `b` that way, at a run and with no fall, and one
    /// who stands a little to either side of it as well, or closer to the wall.
    fn tries(&self, a: Vec3, b: Vec3, by: By) -> bool {
        let ahead = (b - a).ground().normalized();
        // A leap wants a step or two before it.
        let back = if by == By::Leap { ahead * -12.0 } else { Vec2::ZERO };
        let near = if by == By::Climb { 4 } else { 3 };
        [(0.0, 0.0), (0.0, 1.5), (0.0, -1.5), (3.0, 0.0)][..near].iter().all(|&(on, aside)| {
            let start = a + (back + ahead * on + ahead.perpendicular() * aside).at_height(0.0);
            let start = self.floor(start, RUNNER.body.lift + 3.0, 8.0).filter(|start| self.fits(*start));
            start.map_or((on, aside) != (0.0, 0.0), |start| self.gets(start, a, b, by))
        })
    }

    /// Whether one who sets off at `start` is at `b` before long.
    fn gets(&self, start: Vec3, a: Vec3, b: Vec3, by: By) -> bool {
        const LONGEST: u32 = 60 * 12;
        let ahead = (b - a).ground().normalized();
        let mut runner = Runner::new(start, ahead.angle());
        let mut did = Vec::new();
        for on in 0..LONGEST {
            if on > 0 && is_at(&runner, a, Turn { at: b, by }, 6.0) {
                return true;
            }
            if matches!(runner.mode, Mode::Down { .. }) || runner.pos.z < a.z.min(b.z) - 9.0 {
                return false;
            }
            let want = toward(self.town, &runner, a, Turn { at: b, by }, on);
            runner.step(self.town.place(), &self.moves, want, &mut did);
            did.clear();
        }
        false
    }

    /// The ways from one spot of a cell: those on foot to the spot nearest to it in height, a
    /// bit for each of [`ROUND`], and all others, each the cell by its steps aside and the spot.
    fn links(&self, cell: u32, from: &Spot) -> (u8, Vec<(i32, i32, u8, By)>) {
        let (mut walks, mut others) = (0, Vec::new());
        for (k, (x, y)) in ROUND.into_iter().enumerate() {
            let Some(next) = near_cell(cell, (x, y)) else { continue };
            let spots = &self.spots[next as usize];
            let level = nearest(spots.iter().map(|spot| spot.at.z), from.at.z);
            for (n, to) in spots.iter().enumerate() {
                match self.link(from, to) {
                    Some(By::Walk) if Some(n) == level => walks |= 1 << k,
                    Some(by) if self.tries(from.at, to.at, by) => others.push((x, y, n as u8, by)),
                    Some(_) => {}
                    None => {}
                }
            }
        }
        if !from.open {
            for (x, y) in ROUND {
                // The first there is that way, further than a step.
                let far = (2..=LEAPS).find_map(|k| {
                    let next = near_cell(cell, (x * k, y * k))?;
                    let far = |to: &Spot| (to.at - from.at).ground().length() <= LEAPS as f32 * 8.0 && (-LEAP_DOWN..LEAP_HANDS).contains(&(to.at.z - from.at.z));
                    let n = self.spots[next as usize].iter().rposition(|to| far(to) && self.leaps(from.at, to.at) && self.tries(from.at, to.at, By::Leap))?;
                    Some((x * k, y * k, n as u8, By::Leap))
                });
                others.extend(far);
            }
        }
        (walks, others)
    }
}

/// Whether a runner on the way from `from` is at the next place of it: on their feet, and by it or
/// just past it.
pub fn is_at(runner: &Runner, from: Vec3, to: Turn, near: f32) -> bool {
    let off = to.at - runner.pos;
    let far = off.ground().length();
    let past = to.by != By::Walk && far < 14.0 && off.ground().dot((to.at - from).ground()) < 0.0;
    runner.mode == Mode::Ground && off.z.abs() < 6.5 && (far < near || past)
}

/// What a runner holds who goes from `from` to the next place of a way, `on` steps after the
/// last: along the line between the two, with a press of jump at a wall, at an edge or on a hold.
pub fn toward(town: &Town, runner: &Runner, from: Vec3, to: Turn, on: u32) -> Want {
    let (ground, hangs) = (runner.mode == Mode::Ground, matches!(runner.mode, Mode::Hang { .. } | Mode::Swing { .. }));
    let long = (to.at - from).ground().length();
    let line = (to.at - from).ground().normalized();
    let off = (to.at - runner.pos).ground();
    // A little ahead on the line, or in the air the place itself, and no further than over it.
    let along = (runner.pos - from).ground().dot(line);
    let ahead = (from.ground() + line * (along + 14.0).clamp(0.0, long)) - runner.pos.ground();
    let aim = if ground { ahead } else { off - runner.vel.ground() * 0.15 };
    let go = if aim.length() < 1.0 { Vec2::ZERO } else { aim.normalized() };
    let mut want = Want { go, ..Want::default() };
    let tap = on.is_multiple_of(10);
    match to.by {
        By::Walk | By::Drop => {}
        By::Hop | By::Climb => {
            want.go = if hangs { line } else { go };
            // What a press does not get to is gone up with jump held, by feet on the wall.
            let held = to.by == By::Climb && on >= 200;
            want.jump = off.length() < 14.0 && if held { on % 90 < 80 } else { tap && (ground || hangs) };
        }
        By::Leap => {
            let past = (runner.pos.ground() + line * 2.6).at_height(runner.pos.z + 1.0);
            want.go = if hangs { line } else { go };
            want.jump = ground && town.solids.floor(past, 4.4).is_none() || hangs && tap;
        }
        By::Down => {
            want.go = if ground { go * 0.3 } else { Vec2::ZERO };
            want.drop = tap;
        }
    }
    want
}

/// How high feet are at `b` that go there from `a` in a straight line with no jump, for a body of
/// some width, or none where they do not get there.
pub fn walks(solids: &Solids, a: Vec3, b: Vec3, body: &Body) -> Option<f32> {
    let count = ((b - a).ground().length() / 2.0).ceil().max(1.0) as u32;
    let mut z = a.z;
    for k in 1..=count {
        let at = lerp(a, b, k as f32 / count as f32).ground().at_height(z + body.lift);
        z = solids.floor(at, body.lift + 3.6).map(|hit| hit.at).filter(|floor| solids.fits(body, *floor))?.z;
    }
    Some(z)
}

/// Which of some heights is the nearest to `z`.
pub(crate) fn nearest(heights: impl Iterator<Item = f32>, z: f32) -> Option<usize> {
    heights.enumerate().min_by(|a, b| (a.1 - z).abs().total_cmp(&(b.1 - z).abs())).map(|(k, _)| k)
}

/// The ways from one spot, and whether it is one of the net.
struct Ways {
    walks: u8,
    others: Vec<(i32, i32, u8, By)>,
}

/// Which spots there is a way to from `start`, and from which there is one back to it.
fn joined(spots: &[Vec<Spot>], ways: &[Vec<Ways>], start: (u32, u8)) -> [Vec<Vec<bool>>; 2] {
    let every = || spots.iter().map(|spots| vec![false; spots.len()]).collect::<Vec<_>>();
    let mut into: Vec<Vec<Vec<(u32, u8)>>> = spots.iter().map(|spots| vec![Vec::new(); spots.len()]).collect();
    let mut onto = into.clone();
    for (cell, own) in ways.iter().enumerate() {
        for (n, own) in own.iter().enumerate() {
            let from = (cell as u32, n as u8);
            let on_foot = ROUND.into_iter().enumerate().filter(|(k, _)| own.walks >> k & 1 == 1).filter_map(|(_, way)| {
                let next = near_cell(cell as u32, way)?;
                Some((next, nearest(spots[next as usize].iter().map(|spot| spot.at.z), spots[cell][n].at.z)? as u8))
            });
            let others = own.others.iter().filter_map(|&(x, y, n, _)| Some((near_cell(cell as u32, (x, y))?, n)));
            for to in on_foot.chain(others) {
                into[to.0 as usize][usize::from(to.1)].push(from);
                onto[cell][n].push(to);
            }
        }
    }
    let reached = |links: &Vec<Vec<Vec<(u32, u8)>>>| {
        let (mut been, mut open) = (every(), vec![start]);
        been[start.0 as usize][usize::from(start.1)] = true;
        while let Some((cell, n)) = open.pop() {
            for &(cell, n) in &links[cell as usize][usize::from(n)] {
                if !std::mem::replace(&mut been[cell as usize][usize::from(n)], true) {
                    open.push((cell, n));
                }
            }
        }
        been
    };
    [reached(&onto), reached(&into)]
}

/// The net of a town, as the bytes of the file, made on `threads` threads: all there is a way to
/// from `start`, and of each whether there is one back. A run of cells that are alike is written once.
pub fn made(town: &Town, start: Vec3, threads: usize) -> Vec<u8> {
    let mut maker = Maker { town, solids: &town.solids, ledges: &town.ledges, moves: Tuning::default().moves, spots: Vec::new() };
    maker.spots = each_cell(threads, |cell| maker.spots_of(cell));
    let made = each_cell(threads, |cell| {
        let ways = |spot: &Spot| {
            let (walks, others) = maker.links(cell, spot);
            Ways { walks, others }
        };
        maker.spots[cell as usize].iter().map(ways).collect::<Vec<_>>()
    });
    let spots = &maker.spots;
    let home = cell_of(start.ground()).expect("a start on the island");
    let own = nearest(spots[home as usize].iter().map(|spot| spot.at.z), start.z).expect("a start one can stand at");
    let [kept, back] = joined(spots, &made, (home, own as u8));
    let is_kept = |cell: u32, n: usize| kept[cell as usize][n];
    // A spot's place among those of its cell that are kept.
    let place = |cell: u32, n: usize| kept[cell as usize][..n].iter().filter(|kept| **kept).count();
    let mut cells: Vec<Vec<u8>> = Vec::with_capacity(CELLS);
    for (cell, ways) in made.iter().enumerate() {
        let id = cell as u32;
        let mut bytes = vec![place(id, ways.len()) as u8];
        for (n, own) in ways.iter().enumerate().filter(|(n, _)| is_kept(id, *n)) {
            let spot = &spots[cell][n];
            let next = |way: (i32, i32)| near_cell(id, way).expect("a link is to a cell there is");
            // One on foot to a spot that is not kept may not be taken for one to another.
            let to = |way: (i32, i32)| nearest(spots[next(way) as usize].iter().map(|other| other.at.z), spot.at.z).expect("a spot");
            let walks = ROUND.into_iter().enumerate().filter(|(k, way)| own.walks >> k & 1 == 1 && is_kept(next(*way), to(*way)));
            let walks = walks.fold(0_u8, |bits, (k, _)| bits | 1 << k);
            let others: Vec<_> = own.others.iter().filter(|(x, y, n, _)| is_kept(next((*x, *y)), usize::from(*n))).collect();
            bytes.extend(((spot.at.z / STEP).round() as i16).to_le_bytes());
            bytes.extend([spot.aside | u8::from(spot.open) << 3 | u8::from(spot.wet) << 4 | u8::from(back[cell][n]) << 5, walks, others.len() as u8]);
            for &(x, y, n, by) in others {
                bytes.extend([((x + 8) << 4 | (y + 8)) as u8, (place(next((x, y)), usize::from(n)) as u8) << 3 | by as u8]);
            }
        }
        cells.push(bytes);
    }
    let mut bytes = Vec::new();
    for alike in cells.chunk_by(|a, b| a == b) {
        for run in alike.chunks(255) {
            bytes.push(run.len() as u8);
            bytes.extend(&run[0]);
        }
    }
    bytes
}
