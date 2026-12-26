//! Sends runners over a part of the town by presses alone, the way a player would:
//! from every place reached, every way round, a walk, a jump, a run to the edge with
//! a jump off it, and up whatever the hands catch. What they reach is a net of
//! places and ways between them, which says what can be got to, and what can be
//! got to and not left.
//!
//! They hold sprint all the way: one who is only to run is given [`Moves`] whose sprint
//! is no faster than the run.

pub mod flows;
#[allow(dead_code)]
pub mod hands;

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use engine::prelude::*;
use parkour::areas::{By, Trick, underground};
use parkour::runner::{Did, Mode, Moves, RUNNER, Runner, Want};
use parkour::town::Town;

/// A place by its cell: 8 units wide, or 16 on the open ground, and 4 high.
type Key = (i32, i32, i32);

pub struct Found {
    pub places: Vec<Vec3>,
    /// The ways from each to others.
    pub ways: Vec<Vec<u32>>,
    /// Those who after ten seconds neither stood nor could let go, where they were.
    pub stuck: Vec<Vec3>,
}

#[derive(Clone, Copy, Debug)]
enum Try {
    Walk,
    Jump,
    /// A run, and a jump where the ground ends or something stands in the way.
    Leap,
    /// A jump at a wall, and off it backward from the hold.
    Back,
    /// The same run as a leap, with jump held from it on, so that feet go on walls.
    Feet,
}

fn key(at: Vec3) -> Key {
    let wide = if at.z.abs() < 1.0 { 16.0 } else { 8.0 };
    ((at.x / wide).floor() as i32, (at.y / wide).floor() as i32, (at.z / 4.0).round() as i32)
}

/// Where a runner who stands at `from` ends by one try, or `Err` where they are
/// held by nothing they can let go of.
///
/// `held` is set where hands got hold of something on the way. Where `falls` is false one
/// who falls too hard gets nowhere.
fn tries(town: &Town, moves: &Moves, from: Vec3, way: Vec2, by: Try, held: &mut bool, falls: bool) -> Result<Option<Vec3>, Vec3> {
    let place = town.place();
    let mut runner = Runner::new(from, way.angle());
    let mut did = Vec::new();
    let (mut left, mut backed) = (false, false);
    for step in 0..600_u32 {
        let ground = runner.mode == Mode::Ground;
        let hanging = matches!(runner.mode, Mode::Hang { .. } | Mode::Swing { .. });
        if ground && (left || matches!(by, Try::Walk) && step >= 20) {
            // On something: stop there, unless that takes them off it.
            for _ in 0..12 {
                // Sprint is held on to, since a press of it anew in the air is a dive.
                runner.step(place, moves, Want { sprint: true, ..Want::default() }, &mut did);
            }
            if runner.mode == Mode::Ground {
                return Ok(Some(runner.pos));
            }
            left = true;
            continue;
        }
        left |= !ground;
        *held |= hanging;
        let mut want = Want { go: way, jump: false, drop: false, sprint: true };
        match by {
            Try::Walk => {}
            Try::Jump => want.jump = step % 10 == 0,
            Try::Leap if ground => {
                let ahead = (runner.pos.ground() + way * 2.6).at_height(runner.pos.z + 1.0);
                let ends = town.solids.floor(ahead, 4.4).is_none();
                let stopped = step > 12 && runner.vel.length() < moves.run_speed * 0.4;
                want.jump = ends || stopped;
                if step > 70 {
                    return Ok(None);
                }
            }
            Try::Feet if ground => {
                let feet = runner.pos + vec3(0.0, 0.0, 1.0);
                let ahead = (runner.pos.ground() + way * 2.6).at_height(feet.z);
                let chest = runner.pos + vec3(0.0, 0.0, 9.0);
                let wall = town.solids.ray(chest, chest + (way * 11.0).at_height(0.0)).is_some();
                want.jump = runner.vel.length() > moves.run_speed * 0.8 && wall || town.solids.floor(ahead, 4.4).is_none();
                if step > 70 {
                    return Ok(None);
                }
            }
            Try::Feet => want.jump = if hanging { step % 10 == 0 } else { true },
            Try::Leap => want.jump = hanging && step % 10 == 0,
            Try::Back => {
                if hanging && !backed {
                    backed = true;
                }
                if backed {
                    want.go = -way;
                    want.jump = hanging && step % 10 == 0;
                } else {
                    want.jump = step % 10 == 0;
                }
            }
        }
        runner.step(place, moves, want, &mut did);
        if underground::is_lost(runner.pos, -60.0) || !falls && matches!(runner.mode, Mode::Down { .. }) {
            // Out of the island, and back at the start.
            return Ok(None);
        }
        if step == 300 && hanging {
            // Nothing over them: let go, and hold drop to the ground.
            for _ in 0..240 {
                runner.step(place, moves, Want { drop: true, ..Want::default() }, &mut did);
                if runner.mode == Mode::Ground {
                    return Ok(Some(runner.pos));
                }
            }
        }
    }
    // Nothing held for a while, and then a jump: whoever stands after that was not
    // stuck.
    for step in 0..240 {
        runner.step(place, moves, Want { jump: step % 20 == 0, drop: true, ..Want::default() }, &mut did);
        // Drop held at a run is a slide, which is as good as feet, and so is getting up.
        if matches!(runner.mode, Mode::Ground | Mode::Slide { .. } | Mode::Rise { .. }) {
            return Ok(Some(runner.pos));
        }
    }
    Err(runner.pos)
}

/// Everything reached from `start` within `half` of `middle` seen from above.
pub fn explore(town: &Town, moves: &Moves, start: Vec3, middle: Vec2, half: Vec2) -> Found {
    explore_over(town, moves, start, middle, half, f32::NEG_INFINITY, None)
}

/// The same by places over `low` alone, and no further once `until` is reached, which
/// is then got to with no fall that is too hard.
pub fn explore_over(
    town: &Town, moves: &Moves, start: Vec3, middle: Vec2, half: Vec2, low: f32, until: Option<Vec3>,
) -> Found {
    explore_in(town, moves, &[start], until, |at| {
        let off = at.ground() - middle;
        off.x.abs() <= half.x && off.y.abs() <= half.y && at.z >= low
    })
}

/// The same from some places, by those that are `within` alone.
pub fn explore_in(town: &Town, moves: &Moves, starts: &[Vec3], until: Option<Vec3>, within: impl Fn(Vec3) -> bool) -> Found {
    let mut found = Found { places: starts.to_vec(), ways: vec![Vec::new(); starts.len()], stuck: Vec::new() };
    let mut keys: BTreeMap<Key, u32> = starts.iter().zip(0..).map(|(at, k)| (key(*at), k)).collect();
    // What is out of here is got to and not gone on from, and has no say in which ways are tried.
    let (mut next, mut gone_over) = (0, 0);
    // One who sprints can run as well, and gets to other places by it.
    let runs = Moves { sprint_speed: moves.run_speed, ..moves.clone() };
    let paces = if sprints(moves) { vec![&runs, moves] } else { vec![moves] };
    // What is tried from a place asks nothing of what is found from another, so all the places
    // known by now are gone on from side by side, and what they lead to is added in their order.
    while next < found.places.len() {
        let mut from = Vec::new();
        let known = found.places.len();
        let mut there = false;
        while next < known && !there {
            let at = found.places[next];
            there = until.is_some_and(|until| near(at, until));
            if !there {
                if within(at) {
                    from.push((next, at, gone_over));
                    gone_over += 1;
                }
                next += 1;
            }
        }
        let ends = side_by_side(&from, |&(_, from, number)| go_on(town, &paces, from, number, until.is_none()));
        for ((from, ..), ends) in from.into_iter().zip(ends) {
            for end in ends {
                match end {
                    Ok(to) => {
                        let count = found.places.len() as u32;
                        let id = *keys.entry(key(to)).or_insert(count);
                        if id == count {
                            found.places.push(to);
                            found.ways.push(Vec::new());
                        }
                        if !found.ways[from].contains(&id) {
                            found.ways[from].push(id);
                        }
                    }
                    Err(at) => found.stuck.push(at),
                }
            }
        }
        if there {
            break;
        }
    }
    found
}

/// Where each try ends that is made from `from`, the place gone on from after `number`
/// others, in the order they are made: on their feet, or held for good.
fn go_on(town: &Town, paces: &[&Moves], from: Vec3, number: usize, falls: bool) -> Vec<Result<Vec3, Vec3>> {
    let mut ends = Vec::new();
    // The open ground is all alike, unless something stands near.
    let edge = !town.ledges.near(from.ground(), 24.0).is_empty();
    let (ways, list): (usize, &[Try]) = match (from.z.abs() < 1.0, edge) {
        // Nor is there anything to get to on the bare floor of a tunnel.
        (false, false) if from.z < underground::DEEP => (8, &[Try::Walk]),
        (true, false) => (8, &[Try::Walk]),
        (true, true) => (8, &[Try::Walk, Try::Jump, Try::Leap, Try::Feet]),
        (false, _) => (12, &[Try::Walk, Try::Leap, Try::Jump, Try::Back, Try::Feet]),
    };
    let turned = (number % 5) as f32 * 0.1;
    for k in 0..ways {
        let way = Vec2::from_angle(std::f32::consts::TAU * k as f32 / ways as f32 + turned);
        let mut held = false;
        for &by in list {
            // Off a hold backward is for where there is one.
            if matches!(by, Try::Back) && !held {
                continue;
            }
            for &pace in paces {
                if sprints(pace) && matches!(by, Try::Walk | Try::Back) {
                    continue;
                }
                match tries(town, pace, from, way, by, &mut held, falls) {
                    Ok(None) => {}
                    Ok(Some(to)) => ends.push(Ok(to)),
                    Err(at) => ends.push(Err(at)),
                }
            }
        }
    }
    ends
}

/// `work` on each of `items`, on the machine's threads, in the order of `items`.
fn side_by_side<T: Sync, R: Send>(items: &[T], work: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let some = || {
        let mut done = Vec::new();
        while let Some((at, item)) = Some(next.fetch_add(1, Ordering::Relaxed)).and_then(|at| Some((at, items.get(at)?))) {
            done.push((at, work(item)));
        }
        done
    };
    let threads = thread::available_parallelism().map_or(1, |n| n.get()).min(items.len());
    let mut done = thread::scope(|scope| {
        let others: Vec<_> = (1..threads).map(|_| scope.spawn(some)).collect();
        let mut done = some();
        for other in others {
            done.extend(other.join().unwrap_or_else(|payload| std::panic::resume_unwind(payload)));
        }
        done
    });
    done.sort_unstable_by_key(|&(at, _)| at);
    done.into_iter().map(|(_, result)| result).collect()
}

fn sprints(moves: &Moves) -> bool {
    moves.sprint_speed > moves.run_speed
}

/// Whether `p` is within a step or two of `at`.
fn near(p: Vec3, at: Vec3) -> bool {
    (p.ground() - at.ground()).length() < 13.0 && (p.z - at.z).abs() < 3.0
}

impl Found {
    /// Whether feet got to within a step of `at`.
    pub fn reached(&self, at: Vec3) -> bool {
        self.places.iter().any(|p| near(*p, at))
    }

    /// The places there is no way back to the start from.
    pub fn no_way_back(&self, middle: Vec2, half: Vec2) -> Vec<Vec3> {
        let back = self.lead_to(&[self.places[0]]);
        // Open ground at the very edge leads only to more of it that is not gone over.
        let within = |p: &Vec3| {
            let edge = if p.z.abs() < 1.0 { 20.0 } else { 0.0 };
            (p.x - middle.x).abs() < half.x - edge && (p.y - middle.y).abs() < half.y - edge
        };
        self.places.iter().zip(back).filter(|(p, back)| !back && within(p)).map(|(p, _)| *p).collect()
    }

    /// Of each place whether there is a way from it to one of `goals`.
    pub fn lead_to(&self, goals: &[Vec3]) -> Vec<bool> {
        let mut into: Vec<Vec<u32>> = vec![Vec::new(); self.places.len()];
        for (from, ways) in self.ways.iter().enumerate() {
            for &to in ways {
                into[to as usize].push(from as u32);
            }
        }
        let mut back: Vec<bool> = self.places.iter().map(|at| goals.iter().any(|goal| near(*at, *goal))).collect();
        let mut open: Vec<u32> = (0..self.places.len() as u32).filter(|&at| back[at as usize]).collect();
        while let Some(at) = open.pop() {
            for &from in &into[at as usize] {
                if !back[from as usize] {
                    back[from as usize] = true;
                    open.push(from);
                }
            }
        }
        back
    }
}

/// One go at a line: a run at it, a jump as the edge comes, a hand on the stick in
/// the air so as not to go past. Where their feet or their hands are next.
pub fn go(town: &Town, moves: &Moves, from: Vec3, way: Vec2, to: Vec3, holds: bool) -> Option<Vec3> {
    let place = town.place();
    let mut runner = Runner::new(from, way.angle());
    let mut did = Vec::new();
    let mut left = false;
    for step in 0..400 {
        let mut want = Want { go: way, jump: false, drop: false, sprint: true };
        match runner.mode {
            Mode::Ground if left => return Some(runner.pos),
            Mode::Ground => {
                let ahead = (runner.pos.ground() + way * 2.0).at_height(runner.pos.z + 1.0);
                want.jump = town.solids.floor(ahead, 3.4).is_none();
                if step > 60 {
                    return None;
                }
            }
            Mode::Air => {
                left = true;
                want.jump = holds;
                let gap = to.ground() - runner.pos.ground() - runner.vel.ground() * 0.2;
                want.go = if gap.length() < 3.0 { Vec2::ZERO } else { gap.normalized() };
            }
            // Hands on it are as good as feet: where those are.
            Mode::Hang { .. } | Mode::Swing { .. } => return Some(runner.pos + vec3(0.0, 0.0, RUNNER.reach)),
            Mode::Way { .. } => left = true,
            // Over something on the way: that is where they got to.
            Mode::Vault { from, way, end, top, .. } if left => return Some((from.ground() + way * end).at_height(top)),
            Mode::Vault { .. } => {}
            Mode::Wall { .. } => (left, want.jump) = (true, holds),
            // Too far down: that is no line.
            Mode::Slide { .. } | Mode::Roll { .. } | Mode::Down { .. } | Mode::Rise { .. } | Mode::Dive { .. } | Mode::Crawl { .. } | Mode::Under { .. } => return None,
        }
        runner.step(place, moves, want, &mut did);
    }
    None
}

/// The share of the goes at a line that make it: from places round where it starts,
/// each a little to one side or the other of straight at where it ends. One who
/// `holds` jump puts feet on what walls there are.
pub fn share(town: &Town, moves: &Moves, from: Vec3, to: Vec3, holds: bool) -> f32 {
    let (mut goes, mut made) = (0, 0);
    let ahead = (to - from).ground().normalized();
    for back in 0..5 {
        for side in -2..=2 {
            let at = from.ground() - ahead * (back as f32 * 3.0) + ahead.perpendicular() * (side as f32 * 2.0);
            let Some(floor) = town.solids.floor(at.at_height(from.z + 4.0), 9.0) else {
                continue;
            };
            if !town.solids.fits(&RUNNER.body, floor.at) {
                continue;
            }
            for off in [-0.12, -0.05, 0.0, 0.05, 0.12] {
                let way = Vec2::from_angle((to.ground() - at).angle() + off);
                goes += 1;
                let long = (to - from).ground().length();
                if let Some(end) = go(town, moves, floor.at, way, to, holds)
                    && (end.z - to.z).abs() < 8.0
                    && (end.ground() - from.ground()).dot(ahead) > long * 0.5
                    && (end.ground() - to.ground()).length() < 26.0
                {
                    made += 1;
                }
            }
        }
    }
    made as f32 / (goes as f32).max(1.0)
}

/// A `when` of a dive or of the way under a bar that is over this is for one over a gap: the
/// jump comes at the edge, and the second press so many steps after it as is over this.
const GAP: f32 = 100.0;

/// How far off the end of a lane between two walls the last kick leaves for what is there, and
/// no more for the wall across.
pub(crate) const LAST: f32 = 26.0;

/// Whether a kick is due for one on the wall whose way out is `out`: after so many steps on it,
/// or for less than none as it ends that far ahead.
pub(crate) fn kick_due(town: &Town, at: Vec3, (way, out): (Vec2, Vec2), on: u32, when: f32) -> bool {
    let chest = at + (way * -when).at_height(8.0);
    if when > 0.0 { on as f32 >= when } else { on > 2 && town.solids.ray(chest, chest - (out * 6.0).at_height(0.0)).is_none() }
}

/// Which way one holds in the air on the way to the wall that is `into` from here: at it, or
/// for as long as it has not begun, to where one will be close by it.
pub(crate) fn across(town: &Town, runner: &Runner, way: Vec2, into: Vec2) -> Vec2 {
    let along = runner.vel.ground().dot(way);
    let off = |ahead: f32| {
        let chest = runner.pos + (way * ahead).at_height(8.0);
        town.solids.ray(chest, chest + (into * 20.0).at_height(0.0)).map(|hit| hit.share * 20.0)
    };
    let aside = match off(along * 0.2) {
        Some(_) => 0.8,
        None => {
            let far = [0.35, 0.5, 0.7].into_iter().find_map(|soon| off(along * soon)).map_or(0.0, |far| far - 4.0);
            (far * 2.0 - runner.vel.ground().dot(into)) * 0.03
        }
    };
    (way + into * aside.clamp(-0.8, 0.8)).normalized()
}

/// One go at a trick by its own move, which `when` times: how far out a swing is let
/// go of, how many steps on a wall a kick comes, how far off a wall the jump is. Where
/// their feet or their hands are next, once they have done it.
pub fn go_by(town: &Town, moves: &Moves, from: Vec3, way: Vec2, trick: &Trick, when: f32) -> Option<Vec3> {
    let place = town.place();
    let mut runner = Runner::new(from, way.angle());
    let (mut did, mut left, mut done, mut on, mut held) = (Vec::new(), false, false, 0, false);
    // The side the wall is on, for a run along one.
    let edge = |at: Vec3| town.solids.floor((at.ground() + way * 2.0).at_height(at.z + 1.0), 3.4).is_none();
    // Something over the way that a run would hit with its head, `far` ahead.
    let low = |at: Vec3, far: f32| {
        let head = at + vec3(0.0, 0.0, 12.0);
        town.solids.ray(head, head + (way * (far + RUNNER.body.radius)).at_height(0.0)).is_some()
    };
    let to = trick.to;
    let mut into = Vec2::ZERO;
    let (mut flown, mut walls) = (0, 0);
    // Those that go on over the ground from one to the next.
    let second = if when > GAP { (when - GAP) as i32 } else { 0 };
    let on_and_on = matches!(trick.by, By::Vault | By::Under | By::Dive | By::Bar);
    for step in 0..900 {
        let gap = to.ground() - runner.pos.ground();
        let toward = |lead: f32| {
            let gap = gap - runner.vel.ground() * lead;
            if gap.length() < 3.0 { Vec2::ZERO } else { gap.normalized() }
        };
        let mut want = Want { go: way, jump: false, drop: false, sprint: true };
        flown = if runner.mode == Mode::Air { flown + 1 } else { 0 };
        if on_and_on && done && gap.dot(way) < 4.0 {
            return Some(runner.pos.ground().at_height(to.z));
        }
        match runner.mode {
            Mode::Ground => {
                if left && done && !on_and_on {
                    return Some(runner.pos);
                }
                if step > 400 || left && !(on_and_on && (done || trick.by == By::Vault)) {
                    return None;
                }
                let least = if done && trick.by == By::Under { 0.2 } else if done { 0.5 } else { 0.9 };
                if step > 14 && runner.vel.length() < least * moves.run_speed {
                    return None;
                }
                if trick.by == By::Under {
                    want.drop = low(runner.pos, when);
                }
                want.jump = match trick.by {
                    By::Under => false,
                    By::Dive | By::Bar => {
                        // As a wall comes, or over a gap to it as the edge does.
                        let knee = runner.pos + vec3(0.0, 0.0, 5.0);
                        let near = town.solids.ray(knee, knee + (way * when).at_height(0.0)).is_some();
                        if when > GAP { edge(runner.pos) } else { near }
                    }
                    By::Vault => {
                        // A press only for what is too high to go over without.
                        let knee = runner.pos + vec3(0.0, 0.0, moves.vault_self + 0.5);
                        town.solids.ray(knee, knee + (way * (when + 4.0)).at_height(0.0)).is_some()
                    }
                    By::Off => {
                        let knee = runner.pos + vec3(0.0, 0.0, 6.0);
                        town.solids.ray(knee, knee + (way * 6.0).at_height(0.0)).is_some()
                    }
                    By::Up => {
                        let chest = runner.pos + vec3(0.0, 0.0, 10.0);
                        town.solids.ray(chest, chest + (way * when).at_height(0.0)).is_some()
                    }
                    By::Along | By::Swing => edge(runner.pos),
                    // In a lane with a floor, some way into it.
                    By::Between => edge(runner.pos) || step >= 45,
                };
                if want.jump && matches!(trick.by, By::Along | By::Between) {
                    let chest = runner.pos + (way * 14.0).at_height(8.0);
                    let at = |ahead: f32, aside: Vec2| {
                        let chest = chest + (way * ahead).at_height(0.0);
                        town.solids.ray(chest, chest + (aside * 40.0).at_height(0.0)).map_or(2.0, |hit| hit.share)
                    };
                    // The first of two lanes' walls may begin only where the jump comes to it.
                    let near = |aside: Vec2| if trick.by == By::Between { at(0.0, aside).min(at(36.0, aside)) } else { at(0.0, aside) };
                    let right = way.perpendicular();
                    into = if near(right) < near(-right) { right } else { -right };
                }
            }
            Mode::Vault { edge, from, .. } => {
                left |= trick.by != By::Vault;
                want.jump = trick.by == By::Off && (runner.pos - from).ground().length() > edge + when;
            }
            Mode::Air => {
                left = true;
                want.jump = held;
                // Sprint is let go of, and pressed anew.
                want.sprint = trick.by != By::Dive || flown > second.max(8);
                want.drop = trick.by == By::Bar && (second.max(6)..second.max(6) + 4).contains(&flown);
                want.go = match trick.by {
                    By::Dive | By::Bar => way,
                    By::Along if !done => (way + into * 0.8).normalized(),
                    By::Between if walls == 0 || gap.dot(way) > LAST => across(town, &runner, way, into),
                    By::Up | By::Vault => way,
                    _ => toward(0.2),
                };
            }
            Mode::Wall { out, .. } => {
                on += 1;
                want.go = way;
                into = if trick.by == By::Between { out } else { into };
                // Let go of the button, and press it anew.
                want.jump = trick.by == By::Up || if trick.by == By::Between { kick_due(town, runner.pos, (way, out), on, when) } else { on >= when as u32 };
            }
            Mode::Swing { angle, .. } if trick.by == By::Swing => {
                want.go = toward(0.0);
                want.jump = angle > when && !runner.held_jump;
            }
            Mode::Hang { .. } | Mode::Swing { .. } => {
                return done.then_some(runner.pos + vec3(0.0, 0.0, RUNNER.reach));
            }
            Mode::Way { .. } => left = true,
            Mode::Slide { .. } if trick.by == By::Under => {
                done = true;
                want.drop = low(runner.pos, 3.0) || !town.solids.fits(&RUNNER.body, runner.pos);
            }
            // The roll, as the ground comes.
            Mode::Dive { .. } if trick.by == By::Dive => {
                want.drop = runner.vel.z < 0.0 && town.solids.floor(runner.pos, 9.0).is_some();
            }
            Mode::Roll { .. } if trick.by == By::Dive => {}
            Mode::Under { .. } if trick.by == By::Bar => {}
            Mode::Slide { .. } | Mode::Roll { .. } | Mode::Down { .. } | Mode::Rise { .. } | Mode::Dive { .. } | Mode::Crawl { .. } | Mode::Under { .. } => return None,
        }
        held = match (trick.by, runner.mode) {
            (By::Along | By::Up | By::Between, Mode::Ground) => want.jump,
            (By::Along | By::Up, Mode::Air) => held && !done,
            // Held on after a kick, for the next wall.
            (By::Between, _) => want.jump,
            _ => false,
        };
        did.clear();
        runner.step(place, moves, want, &mut did);
        if did.contains(&Did::WallRan { up: false }) {
            on = if trick.by == By::Between { 0 } else { on };
            walls += 1;
        }
        done |= did.iter().any(|did| match trick.by {
            By::Vault => matches!(did, Did::Vaulted),
            By::Off => runner.mode == Mode::Air && *did == Did::Jumped,
            By::Along => *did == Did::WallRan { up: false },
            By::Between => walls > 1,
            By::Up => *did == Did::WallRan { up: true },
            By::Swing => *did == Did::Flew,
            By::Under => *did == Did::Slid,
            By::Dive => *did == Did::Rolled,
            By::Bar => *did == Did::WentUnder,
        });
        if runner.pos.z < -60.0 {
            return None;
        }
    }
    None
}

/// The share of the goes at a trick that make it, from places round where it starts,
/// timed as well as it can be.
pub fn does(town: &Town, moves: &Moves, trick: &Trick) -> f32 {
    timed(town, moves, trick).into_iter().map(|(_, share)| share).fold(0.0, f32::max)
}

/// The same for each of the times it can be done with.
pub fn timed(town: &Town, moves: &Moves, trick: &Trick) -> Vec<(f32, f32)> {
    let times: &[f32] = match trick.by {
        By::Vault => &[3.0, 6.0],
        By::Off => &[0.0, 2.0],
        By::Along => &[8.0, 16.0, 24.0, 32.0, 40.0, 48.0, 999.0],
        By::Between => &[6.0, 10.0, 14.0, 18.0, 22.0, 28.0, 36.0, -3.0, -7.0, -11.0],
        By::Up => &[7.0, 10.0, 13.0],
        By::Swing => &[0.3, 0.55, 0.8],
        By::Under => &[4.0, 9.0, 14.0],
        By::Dive => &[14.0, 18.0, 22.0, 26.0, 30.0, 34.0, GAP + 12.0, GAP + 20.0, GAP + 28.0, GAP + 34.0],
        By::Bar => &[11.0, 14.0, 17.0, 20.0, GAP + 14.0, GAP + 22.0, GAP + 28.0, GAP + 34.0, GAP + 40.0],
    };
    let ahead = (trick.to - trick.from).ground().normalized();
    let long = (trick.to - trick.from).ground().length();
    let mut shares = Vec::new();
    for &when in times {
        let (mut goes, mut made) = (0, 0);
        for back in 0..4 {
            for side in -1..=1 {
                let at = trick.from.ground() - ahead * (back as f32 * 2.3) + ahead.perpendicular() * (side as f32 * 1.5);
                let Some(floor) = town.solids.floor(at.at_height(trick.from.z + 4.0), 9.0) else {
                    continue;
                };
                if !town.solids.fits(&RUNNER.body, floor.at) {
                    continue;
                }
                for off in [-0.05, 0.0, 0.05] {
                    let way = Vec2::from_angle((trick.to.ground() - at).angle() + off);
                    goes += 1;
                    made += u32::from(go_by(town, moves, floor.at, way, trick, when).is_some_and(|end| {
                        (end.z - trick.to.z).abs() < 8.0
                            && (end - trick.from).ground().dot(ahead) > long * 0.5
                            && (end - trick.to).ground().length() < 26.0
                    }));
                }
            }
        }
        shares.push((when, made as f32 / (goes as f32).max(1.0)));
    }
    shares
}

/// How many steps long the time is in which a press makes a line, for one who comes
/// straight at it from `from` with sprint held: the least of three goes side by side. The
/// press is tapped, or held on where they `hold` jump. This says how hard it is for hands,
/// as `share` does for how fast one has to be: a press right at the edge is one step of it.
pub fn window(town: &Town, moves: &Moves, from: Vec3, to: Vec3, holds: bool) -> u32 {
    let ahead = (to - from).ground().normalized();
    (-1..=1)
        .map(|side| {
            let at = from.ground() + ahead.perpendicular() * (side as f32 * 1.5);
            let Some(floor) = town.solids.floor(at.at_height(from.z + 4.0), 9.0) else {
                return 0;
            };
            let way = (to.ground() - at).normalized();
            (0..120).filter(|&press| makes(town, moves, floor.at, way, to, press, holds)).count() as u32
        })
        .min()
        .unwrap_or(0)
}

/// Whether a press at step `press` of a run along `way` gets one from `from` to `to` with
/// nothing touched between.
fn makes(town: &Town, moves: &Moves, from: Vec3, way: Vec2, to: Vec3, press: u32, holds: bool) -> bool {
    let place = town.place();
    let mut runner = Runner::new(from, way.angle());
    let (mut did, mut left) = (Vec::new(), false);
    let there = |at: Vec3| (at.z - to.z).abs() < 8.0 && (at.ground() - to.ground()).length() < 26.0;
    for step in 0..400 {
        let jump = if holds { step >= press } else { (press..press + 4).contains(&step) };
        let mut want = Want { go: way, jump, drop: false, sprint: true };
        match runner.mode {
            Mode::Ground if left => return there(runner.pos),
            // Off the edge with no press, or none that did anything.
            _ if !left && (runner.pos.z < from.z - 9.0 || step > press + 40) => return false,
            Mode::Air => {
                left |= did.contains(&Did::Jumped);
                let gap = to.ground() - runner.pos.ground() - runner.vel.ground() * 0.2;
                want.go = if gap.length() < 3.0 { Vec2::ZERO } else { gap.normalized() };
            }
            Mode::Hang { .. } | Mode::Swing { .. } => return left && there(runner.pos + vec3(0.0, 0.0, RUNNER.reach)),
            Mode::Vault { from, way, end, top, .. } => return left && there((from.ground() + way * end).at_height(top)),
            Mode::Ground | Mode::Way { .. } | Mode::Wall { .. } => {}
            Mode::Slide { .. } | Mode::Roll { .. } | Mode::Down { .. } | Mode::Rise { .. } | Mode::Dive { .. } | Mode::Crawl { .. } | Mode::Under { .. } => return false,
        }
        runner.step(place, moves, want, &mut did);
    }
    false
}
