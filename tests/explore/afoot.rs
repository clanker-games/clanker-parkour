//! How fast one gets from flag to flag of a race who does not care for its line: along the
//! ground on their feet, round what stands there, down off what they are on, and up by jumps at
//! it and by hands wherever that helps. A leap from top to top is the line's own way, or as good
//! as that, and not theirs. [`fastest`] is a search over places, with real runners for every
//! climb, and is kinder to them than any hand would be: they turn at once, come to every climb at
//! a full sprint and know every way.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};

use engine::prelude::*;
use parkour::areas::{is_ground, underground};
use parkour::dive::DIVE;
use parkour::race::{ROUND, Rules, is_by, is_there};
use parkour::runner::{Mode, Moves, RUNNER, Runner, Want};
use parkour::town::Town;

/// From one place to the next on foot.
const STEP: f32 = 6.0;
/// What is no higher than this is gone up on at a run, by a jump or over it by a vault.
const LOW: f32 = 12.0;
/// What is this much over a place is up from it.
const UP: f32 = 5.0;
/// The most steps a climb takes from one place to stand to the next.
const CLIMB: u32 = 260;

type Key = (i32, i32, i32);

fn key(at: Vec3) -> Key {
    ((at.x / STEP).round() as i32, (at.y / STEP).round() as i32, (at.z / 4.0).round() as i32)
}

/// A way that was found: its steps, and the places it goes by.
#[derive(Clone, Debug)]
pub struct Way {
    pub steps: u32,
    #[allow(dead_code)]
    pub places: Vec<Vec3>,
}

/// The climbs there are from places, kept from one search to the next.
#[derive(Default)]
pub struct Climbs(BTreeMap<Key, Vec<Climb>>);

/// Steps that a runner loses to one who is at a full sprint at once, from rest and off a climb.
const OFF: (u32, u32) = (9, 6);

/// The way from `from` to `to` by what `rules` ask, or `None` for none that takes less than
/// `most` steps. With no `climbs` it is by feet alone, wherever the flags are.
pub fn fastest(town: &Town, moves: &Moves, (from, rules, to): (Vec3, &Rules, Vec3), most: u32, climbs: Option<&mut Climbs>) -> Option<Way> {
    let mut none = Climbs::default();
    let (climbs, Climbs(climbed)) = (climbs.is_some(), climbs.unwrap_or(&mut none));
    let by = &rules.by[..];
    let flags: Vec<Vec3> = by.iter().copied().chain([to]).collect();
    let all = (1_u32 << by.len()) - 1;
    // The middle flags that one at `at` goes by, with those they have been by.
    let passes = |at: Vec3, been: u32| by.iter().enumerate().fold(been, |been, (k, flag)| if is_by(at, *flag) { been | 1 << k } else { been });
    // The least that is still to come: straight by the flags that are left, whichever is first.
    let left = |at: Vec3, been: u32| {
        let straight = |a: Vec3, b: Vec3| ((a - b).ground().length() - 2.0 * ROUND).max(0.0);
        let least = tour(&by.iter().enumerate().filter(|(k, _)| been >> k & 1 == 0).map(|(_, flag)| *flag).collect::<Vec<_>>(), at, to, &straight);
        (least * SHORT / pace(moves) * 60.0) as u32
    };
    let mut open = BinaryHeap::from([Reverse((OFF.0 + left(from, 0), OFF.0, 0_usize))]);
    // Each place with who it was got to from, and the flags they had been by.
    let mut places: Vec<(Vec3, u32, usize)> = vec![(from, 0, 0)];
    let mut cost: BTreeMap<(Key, u32), u32> = BTreeMap::from([((key(from), 0), 0)]);
    let mut best: Option<(u32, usize)> = None;
    let mut done = std::collections::BTreeSet::new();
    while let Some(Reverse((least, steps, index))) = open.pop() {
        if least > most || best.is_some_and(|(best, _)| best <= least) {
            break;
        }
        let (at, been, _) = places[index];
        if !done.insert((key(at), been)) || rules.no_ground && Rules::is_up(from, been) && is_ground(at) {
            continue;
        }
        let mut goes = |at: Vec3, been: u32, steps: u32, ends: Option<u32>| {
            if let Some(ends) = ends
                && best.is_none_or(|(best, _)| ends < best)
            {
                places.push((at, been, index));
                best = Some((ends, places.len() - 1));
            }
            let least = cost.entry((key(at), been)).or_insert(u32::MAX);
            if steps < *least {
                *least = steps;
                places.push((at, been, index));
                open.push(Reverse((steps + left(at, been), steps, places.len() - 1)));
            }
        };
        for k in 0..16 {
            let way = Vec2::from_angle(std::f32::consts::TAU * k as f32 / 16.0);
            // Those between the eight are two steps long, so that they come to other places.
            let far = if k % 2 == 0 { STEP } else { STEP * 2.0 };
            let Some((there, took)) = walks(town, moves, at, way, far, climbs) else { continue };
            let been = passes(there, been);
            // Or by a jump, for a flag that is just over them.
            let up = there + vec3(0.0, 0.0, moves.jump_height);
            let jumps = if climbs { passes(up, been) } else { been };
            let ends = (been == all && is_there(there, to)).then_some(steps + took).or((climbs && jumps == all && is_there(up, to)).then_some(steps + took + 10));
            goes(there, been, steps + took, ends);
            if jumps != been {
                goes(there, jumps, steps + took + 30, None);
            }
        }
        // Over a line of the underground there is only the street to run along from stairs to
        // stairs, and nothing to gain by its roofs.
        let over = from.z < underground::DEEP && at.z > -1.0;
        if climbs && !over && has_edge_over(town, at) {
            let ways = climbed.entry(key(at)).or_insert_with(|| climb(town, moves, at));
            for up in ways.iter() {
                let mut been = been;
                let mut ends = None;
                for &(k, step) in &up.rings(&flags) {
                    if k < by.len() {
                        been |= 1 << k;
                    } else if been == all && ends.is_none() {
                        ends = Some(steps + step);
                    }
                }
                goes(up.to, been, steps + up.steps + OFF.1, ends);
            }
        }
    }
    let (steps, mut index) = best?;
    let mut way = vec![places[index].0];
    while index != 0 {
        index = places[index].2;
        way.push(places[index].0);
    }
    way.reverse();
    Some(Way { steps, places: way })
}

/// `far` straight on by feet: along the level, down off an edge, and up what is no higher than a
/// step, or with `jumps` what a jump gets on. The place, and the steps it takes at a sprint.
fn walks(town: &Town, moves: &Moves, from: Vec3, way: Vec2, far: f32, jumps: bool) -> Option<(Vec3, u32)> {
    let mut at = from;
    let mut more = 0.0;
    let parts = (far / 2.0).ceil();
    for _ in 0..parts as u32 {
        let next = at.ground() + way * (far / parts);
        let over = if jumps { LOW } else { RUNNER.body.lift };
        // What is low is run over with no press at all.
        let hit = town.solids.floor(next.at_height(at.z + over + 0.1), 400.0)?;
        if hit.at.z > at.z + RUNNER.body.lift {
            more += 8.0;
        }
        let fall = (at.z - hit.at.z).max(0.0);
        if fall > 100.0 && !(town.place().wet)(hit.at) {
            return None;
        }
        if fall > 4.0 {
            // Half of the time in the air is as good as running.
            more += 0.5 * 60.0 * (2.0 * fall / moves.gravity).sqrt();
        }
        let mut there = next.at_height(hit.at.z);
        // In a tunnel what hangs over all of the way is slid under and dived through, which costs
        // a real one some ten steps. On the island there is a way round.
        let stands = town.solids.fits(&RUNNER.body, there);
        let slips = !stands && there.z < underground::DEEP && town.solids.fits(&DIVE, there);
        if slips {
            more += 2.0;
        } else if !stands {
            // Up on what is low, whose side a body meets before its middle is over it.
            // Not on the island, where the trails of low boulders would then be gone along by feet
            // from top to top over gaps this looks no nearer at.
            let deep = at.z < underground::DEEP;
            let on = town.solids.floor((next + way * (RUNNER.body.radius + 0.4)).at_height(at.z + over + 0.1), 400.0);
            if let Some(on) = on.filter(|on| deep && on.at.z > at.z + RUNNER.body.lift && (town.solids.fits(&RUNNER.body, on.at) || town.solids.fits(&DIVE, on.at))) {
                more += 8.0;
                at = on.at;
                continue;
            }
            // Right beside a wall or an edge a body is pushed off it.
            let push = town.solids.push(&RUNNER.body, there)?;
            there = there + (push.way.ground() * (push.depth + 0.05).min(3.0)).at_height(0.0);
            if !town.solids.fits(&RUNNER.body, there) {
                return None;
            }
        }
        at = there;
    }
    let level = (at - from).ground().length();
    if level < far * 0.4 {
        return None;
    }
    // The ways there are here are a little longer than the straight ones.
    Some((at, (level * SHORT / pace(moves) * 60.0 + more).ceil() as u32))
}

/// How much of the ways there are here a straight one would be.
const SHORT: f32 = 0.97;

fn pace(moves: &Moves) -> f32 {
    moves.sprint_speed.max(moves.run_speed)
}

/// The least way from `at` by all of `flags` to `to`.
fn tour(flags: &[Vec3], at: Vec3, to: Vec3, straight: &impl Fn(Vec3, Vec3) -> f32) -> f32 {
    let on = |k: usize| {
        let rest: Vec<Vec3> = flags.iter().enumerate().filter(|(other, _)| *other != k).map(|(_, flag)| *flag).collect();
        straight(at, flags[k]) + tour(&rest, flags[k], to, straight)
    };
    (0..flags.len()).map(on).reduce(f32::min).unwrap_or_else(|| straight(at, to))
}

/// Whether there is an edge near `at` that hands could get one up on from there.
fn has_edge_over(town: &Town, at: Vec3) -> bool {
    let high = |z: f32| (at.z + LOW..at.z + 38.0).contains(&z);
    town.ledges.near(at.ground(), 22.0).into_iter().filter_map(|id| town.ledges.get(id)).any(|ledge| {
        let nearest = ledge.a.ground() + (ledge.b - ledge.a).ground() * (ledge.nearest(at.ground()) / ledge.length);
        (high(ledge.a.z) || high(ledge.b.z)) && (nearest - at.ground()).length() < 22.0
    })
}

/// What hands get one to from a place: where they stand next, in how many steps, and where they
/// were on the way.
pub struct Climb {
    to: Vec3,
    steps: u32,
    seen: Vec<Vec3>,
}

impl Climb {
    /// The flags they go by on the way, by their number, with the step at each.
    fn rings(&self, flags: &[Vec3]) -> Vec<(usize, u32)> {
        let mut rings: Vec<(usize, u32)> = (flags.iter().enumerate())
            .filter_map(|(k, flag)| self.seen.iter().position(|at| if k + 1 < flags.len() { is_by(*at, *flag) } else { is_there(*at, *flag) }).map(|step| (k, step as u32 + 1)))
            .collect();
        rings.sort_by_key(|(_, step)| *step);
        rings
    }
}

/// Every climb from `at` to what is higher, all round: off a full sprint from the ground, and off
/// what a climb leaves one from what is up already.
fn climb(town: &Town, moves: &Moves, at: Vec3) -> Vec<Climb> {
    let place = town.place();
    let mut all: Vec<Climb> = Vec::new();
    for k in 0..16 {
        let way = Vec2::from_angle(std::f32::consts::TAU * k as f32 / 16.0);
        // A press at once, one as something comes or the ground ends, and the same held on, for
        // feet to go on walls.
        for (waits, holds) in [(false, false), (true, false), (false, true), (true, true)] {
            let mut runner = Runner::new(at, way.angle());
            runner.vel = (way * if is_ground(at) { moves.sprint_speed } else { moves.run_speed * moves.climb_speed }).at_height(0.0);
            let (mut left, mut seen, mut did) = (false, Vec::new(), Vec::new());
            for step in 0..CLIMB {
                let mut want = Want { go: way, jump: false, drop: false, sprint: true };
                match runner.mode {
                    Mode::Ground if left => break,
                    Mode::Ground => {
                        let ahead = (runner.pos.ground() + way * 2.6).at_height(runner.pos.z + 1.0);
                        let chest = runner.pos + vec3(0.0, 0.0, 9.0);
                        let wall = town.solids.ray(chest, chest + (way * 11.0).at_height(0.0)).is_some();
                        want.jump = !waits || wall || town.solids.floor(ahead, 4.4).is_none();
                        if step > 20 {
                            break;
                        }
                    }
                    Mode::Hang { .. } | Mode::Swing { .. } => (left, want.jump) = (true, !runner.held_jump),
                    Mode::Down { .. } => break,
                    _ => (left, want.jump) = (true, holds),
                }
                did.clear();
                runner.step(place, moves, want, &mut did);
                seen.push(runner.pos);
            }
            if left && runner.mode == Mode::Ground && runner.pos.z > at.z + UP {
                let steps = seen.len() as u32;
                match all.iter_mut().find(|other| key(other.to) == key(runner.pos)) {
                    Some(other) if other.steps <= steps => {}
                    Some(other) => *other = Climb { to: runner.pos, steps, seen },
                    None => all.push(Climb { to: runner.pos, steps, seen }),
                }
            }
        }
    }
    all
}
