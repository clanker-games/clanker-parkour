//! Runs a [`Flow`] leg by leg, each from where the last one ended and as fast: every step
//! a press could come at is tried, and who gets there goes on.

use engine::prelude::*;
use parkour::areas::{Flow, Go};
use parkour::runner::{Did, Mode, Moves, RUNNER, Runner, Want};
use parkour::town::Town;

use super::{LAST, across, kick_due};

/// How many go on from the end of a leg.
const KEPT: usize = 6;

/// How a flow went.
#[derive(Clone, Debug, Default)]
pub struct Flown {
    /// Steps from the first to the last.
    pub steps: u32,
    /// For each leg, how many steps long the time is in which the press for it can come, or
    /// `None` where it wants none.
    pub windows: Vec<Option<u32>>,
    /// How often hands had to stop and climb.
    pub climbs: u32,
    /// Where it was given up, if it was: the leg, and where it began for the first who got
    /// so far.
    pub ended: Option<(usize, Vec3)>,
    /// What was held at each step, for `examples/flown.rs` to run it again.
    #[allow(dead_code)]
    pub held: Vec<Want>,
}

#[derive(Clone)]
pub struct One {
    pub runner: Runner,
    pub steps: u32,
    climbs: u32,
    held: Vec<Want>,
}

impl One {
    pub fn new(runner: Runner) -> One {
        One { runner, steps: 0, climbs: 0, held: Vec::new() }
    }
}

/// What the second press of a move may wait for: see `part`.
pub fn seconds(by: Go) -> &'static [f32] {
    match by {
        Go::Off => &[1.0, 5.0, 9.0],
        Go::Along => &[999.0, 6.0, 14.0, 22.0, 30.0, 38.0],
        Go::Between => &[8.0, 12.0, 16.0, 20.0, 26.0, 34.0, -4.0, -9.0],
        Go::Swing => &[0.25, 0.5, 0.8, 1.1],
        Go::Dive => &[8.0, 12.0, 17.0, 23.0],
        Go::Bar => &[6.0, 9.0, 12.0, 16.0, 20.0],
        _ => &[0.0],
    }
}

/// Runs `flow`, with sprint held all the way.
pub fn fly(town: &Town, moves: &Moves, flow: &Flow) -> Flown {
    let to = flow.legs[0].1;
    let mut on = vec![One::new(Runner::new(flow.from, (to - flow.from).ground().angle()))];
    let mut windows = Vec::new();
    // Who is this far down is out of the island, or far under a line of the underground.
    let low = flow.legs.iter().map(|leg| leg.1.z).fold(flow.from.z, f32::min).min(0.0) - 40.0;
    for (k, &(by, to)) in flow.legs.iter().enumerate() {
        let after = flow.legs.get(k + 1).map(|leg| leg.1);
        let mut there: Vec<One> = Vec::new();
        let mut best = 0;
        let free = matches!(by, Go::Run | Go::Roll | Go::Vault);
        let mut wants_none = false;
        let more = seconds(by);
        for (first, one) in on.iter().enumerate() {
            // A dive has two presses, and the second goes by when the first was.
            let mut any = [false; 100];
            for &second in more {
                if free && let Some(done) = leg(town, moves, one, by, (to, after, low), None, second) {
                    wants_none = true;
                    there.push(done);
                }
                if by == Go::Run {
                    continue;
                }
                let mut long = 0;
                for press in (0..100).step_by(if first == 0 { 1 } else { 3 }) {
                    match leg(town, moves, one, by, (to, after, low), Some(press), second) {
                        Some(done) => {
                            any[press as usize] = first == 0;
                            long += if first == 0 { 1 } else { 3 };
                            best = best.max(long);
                            there.push(done);
                        }
                        None => long = 0,
                    }
                }
            }
            if matches!(by, Go::Dive | Go::Bar) {
                best = best.max(any.split(|made| !made).map(<[bool]>::len).max().unwrap_or(0) as u32);
            }
        }
        if there.is_empty() {
            let steps = on[0].steps;
            return Flown { steps, windows, climbs: on[0].climbs, ended: Some((k, on[0].runner.pos)), held: on[0].held.clone() };
        }
        windows.push((!wants_none).then_some(best));
        // The fastest, and others who came another way.
        there.sort_by(|a, b| (a.steps + 30 * a.climbs).cmp(&(b.steps + 30 * b.climbs)).then(b.runner.vel.length().total_cmp(&a.runner.vel.length())));
        on.clear();
        for one in there {
            let new = |other: &One| (other.runner.pos - one.runner.pos).length() > 1.5 || (other.runner.vel - one.runner.vel).length() > 8.0;
            if on.len() < KEPT && on.iter().all(new) {
                on.push(one);
            }
        }
    }
    let one = on.swap_remove(0);
    Flown { steps: one.steps, windows, climbs: one.climbs, ended: None, held: one.held }
}

/// One go at a leg, with the press at step `press` of it. `second` is what the move wants
/// beside that: when a kick or a jump off a vault comes, or how far out a swing is let go of.
fn leg(town: &Town, moves: &Moves, from: &One, by: Go, ends: (Vec3, Option<Vec3>, f32), press: Option<u32>, second: f32) -> Option<One> {
    part(town, moves, from, by, ends, press.map(Cue::Step), second).ok()
}

/// When the press of a leg comes: at a step of it, or as one is so far from its end.
#[derive(Clone, Copy, Debug)]
pub enum Cue {
    Step(u32),
    #[allow(dead_code)]
    Gap(f32),
}

/// The same, with who did not get there as they were when that was plain.
// One of the two is as large as the other.
#[allow(clippy::result_large_err)]
pub fn part(town: &Town, moves: &Moves, from: &One, by: Go, (to, after, low): (Vec3, Option<Vec3>, f32), cue: Option<Cue>, second: f32) -> Result<One, One> {
    let mut one = from.clone();
    let mut press = if let Some(Cue::Step(step)) = cue { Some(step) } else { None };
    let place = town.place();
    let began = one.runner.pos;
    let line = (to - began).ground().normalized();
    let mut did: Vec<Did> = Vec::new();
    let (mut pressed, mut moved, mut on, mut down) = (false, false, 0_u32, 0_u32);
    let (mut into, mut walls) = (Vec2::ZERO, 0);
    let mut stood = began.z;
    let mut flown = 0_u32;
    for step in 0..420_u32 {
        let runner = &one.runner;
        let gap = (to - runner.pos).ground();
        if let Some(Cue::Gap(far)) = cue
            && press.is_none()
            && gap.dot(line) <= far
        {
            press = Some(step);
        }
        let done = match by {
            Go::Run => true,
            Go::Vault => moved || cue.is_none(),
            Go::Roll => true,
            _ => moved,
        };
        let stands = matches!(runner.mode, Mode::Ground) || by == Go::Roll && matches!(runner.mode, Mode::Roll { .. });
        if stands && done && gap.dot(line) < 3.0 && gap.dot(line.perpendicular()).abs() < 9.0 && (runner.pos.z - to.z).abs() < 4.0 {
            return Ok(one);
        }
        if stands && gap.dot(line) < -10.0 || runner.pos.z < low || matches!(runner.mode, Mode::Down { .. }) {
            return Err(one);
        }
        // Down on something between, that the move was to get them over.
        if stands && moved && !matches!(by, Go::Run | Go::Vault | Go::Under | Go::Dive | Go::Bar) && (runner.pos.z - to.z).abs() > 3.0 {
            return Err(one);
        }
        // From wall to wall no foot is on the ground until the last.
        if by == Go::Between && stands && walls > 0 && gap.dot(line) > LAST + 10.0 {
            return Err(one);
        }
        // Off the edge before the press, for what wants one.
        if runner.mode == Mode::Ground {
            stood = runner.pos.z;
        } else if runner.mode == Mode::Air && !moved && press.is_some_and(|press| step <= press) && runner.pos.z < stood - 5.0 {
            return Err(one);
        }
        // Back on the feet short of it, with a move that was to get there.
        if stands && pressed && done && press.is_some_and(|press| step > press + 150) {
            return Err(one);
        }
        let ahead = if gap.length() > 1.0 { gap.normalized() } else { line };
        let mut want = Want { go: ahead, jump: false, drop: false, sprint: true };
        flown = if runner.mode == Mode::Air { flown + 1 } else { 0 };
        let now = press.is_some_and(|press| step >= press);
        let tap = press.is_some_and(|press| (press..press + 3).contains(&step));
        match runner.mode {
            Mode::Ground => match by {
                Go::Run => {}
                Go::Leap | Go::Vault | Go::Swing | Go::Off | Go::Roll | Go::Dive | Go::Bar => want.jump = tap && !moved,
                Go::Along | Go::Between => {
                    want.jump = now && !moved;
                    if tap && into == Vec2::ZERO {
                        let chest = runner.pos + (line * 14.0).at_height(8.0);
                        let near = |aside: Vec2| town.solids.ray(chest, chest + (aside * 30.0).at_height(0.0)).map_or(2.0, |hit| hit.share);
                        let right = line.perpendicular();
                        into = if near(right) < near(-right) { right } else { -right };
                    }
                }
                Go::Up => want.jump = now && !moved,
                Go::Under => want.drop = now && !moved,
            },
            Mode::Slide { .. } => {
                moved = true;
                let head = runner.pos + vec3(0.0, 0.0, 12.0);
                want.drop = town.solids.ray(head, head + (line * 7.0).at_height(0.0)).is_some() || !town.solids.fits(&RUNNER.body, runner.pos) || step < press.unwrap_or(0) + 24;
            }
            Mode::Vault { from: start, edge, .. } => {
                moved |= by == Go::Vault;
                if by == Go::Off {
                    let over = (runner.pos - start).ground().length() > edge;
                    down += u32::from(over);
                    want.jump = over && down as f32 >= second;
                }
            }
            Mode::Air => {
                let lead = gap - runner.vel.ground() * 0.2;
                // Over where it ends, feet already turn to what comes next.
                want.go = if lead.length() > 3.0 { lead.normalized() } else { after.map_or(Vec2::ZERO, |after| (after - to).ground().normalized() * 0.2) };
                match by {
                    Go::Along if !moved => (want.go, want.jump) = ((line + into * 0.8).normalized(), true),
                    // Held on for the wall across, and at the end of them for what is there.
                    Go::Between if walls == 0 || gap.dot(line) > LAST => (want.go, want.jump) = (across(town, runner, line, into), true),
                    Go::Up if !moved => (want.go, want.jump) = (line, true),
                    // Sprint is let go of, and pressed anew.
                    Go::Dive if !moved => (want.go, want.sprint) = (line, flown as f32 > second),
                    Go::Bar if !moved => (want.go, want.drop) = (line, (second..second + 4.0).contains(&(flown as f32))),
                    _ => {}
                }
                if by == Go::Roll && runner.vel.z < 0.0 {
                    // As the ground comes.
                    let soon = -runner.vel.z * 0.15 + 2.0;
                    want.drop = town.solids.floor(runner.pos, soon).is_some();
                }
            }
            Mode::Wall { out, .. } if by == Go::Between => {
                on += 1;
                into = out;
                want.go = line;
                want.jump = on < 3 || kick_due(town, runner.pos, (line, out), on, second);
            }
            Mode::Wall { .. } => {
                on += 1;
                moved = true;
                want.go = if by == Go::Up { line } else { (line + into * 0.2).normalized() };
                want.jump = if on < 3 { true } else { on as f32 >= second && by == Go::Along || by == Go::Up };
                if by == Go::Along && on as f32 + 1.0 >= second && on as f32 - 1.0 < second {
                    // Let go of the button, to press it anew.
                    want.jump = on as f32 >= second;
                }
            }
            Mode::Swing { angle, .. } => {
                if by != Go::Swing {
                    return Err(one);
                }
                moved = true;
                want.go = line;
                want.jump = angle > second && !runner.held_jump;
            }
            // The roll, as the ground comes.
            Mode::Dive { .. } => want.drop = runner.vel.z < 0.0 && town.solids.floor(runner.pos, 9.0).is_some(),
            Mode::Hang { .. } => {
                want.jump = !runner.held_jump;
                // Up on what was caught, unless that is no way on.
                moved |= pressed;
                if !runner.held_jump {
                    one.climbs += 1;
                    if one.climbs > from.climbs + 3 {
                        return Err(one);
                    }
                }
            }
            Mode::Way { .. } | Mode::Roll { .. } | Mode::Rise { .. } | Mode::Down { .. } | Mode::Crawl { .. } | Mode::Under { .. } => {}
        }
        pressed |= now;
        did.clear();
        one.runner.step(place, moves, want, &mut did);
        one.steps += 1;
        one.held.push(want);
        moved |= match by {
            Go::Leap | Go::Roll => did.contains(&Did::Jumped),
            Go::Off => down > 0 && did.contains(&Did::Jumped),
            Go::Vault => did.contains(&Did::Vaulted),
            Go::Between => walls > 1 && did.contains(&Did::Kicked),
            Go::Dive => did.contains(&Did::Rolled),
            Go::Bar => did.contains(&Did::WentUnder),
            _ => false,
        };
        if by == Go::Between && did.contains(&Did::WallRan { up: false }) {
            (walls, on) = (walls + 1, 0);
        }
    }
    Err(one)
}
