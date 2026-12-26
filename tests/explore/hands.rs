//! How a line goes for hands that are early and late: each press is meant for the middle of the
//! time it may come in, seen by where one is, and comes off that by a chance amount.

use engine::prelude::*;
use parkour::areas::{Flow, Go};
use parkour::runner::{Moves, Runner, Want};
use parkour::town::Town;

use super::flows::{Cue, One, part, seconds};

/// What one means to do at a leg, and who does it so.
pub struct Plan {
    /// How far from its end the press is meant for, how fast one goes there, and the second one.
    pub press: Option<(f32, f32, f32)>,
    #[allow(dead_code)]
    pub window: u32,
    /// How many steps there are for the second.
    #[allow(dead_code)]
    pub room: f32,
    pub from: One,
}

fn ends(flow: &Flow, k: usize) -> (Vec3, Option<Vec3>, f32) {
    let low = flow.legs.iter().map(|leg| leg.1.z).fold(flow.from.z, f32::min).min(0.0) - 40.0;
    (flow.legs[k].1, flow.legs.get(k + 1).map(|leg| leg.1), low)
}

/// What there is to do on a line, and who does all of it so at its end.
pub fn plans(town: &Town, moves: &Moves, flow: &Flow) -> (Vec<Plan>, One) {
    let mut one = One::new(Runner::new(flow.from, (flow.legs[0].1 - flow.from).ground().angle()));
    let mut plans = Vec::new();
    for (k, &(by, to)) in flow.legs.iter().enumerate() {
        let from = one.clone();
        if matches!(by, Go::Run | Go::Roll | Go::Vault) && let Ok(done) = part(town, moves, &one, by, ends(flow, k), None, 0.0) {
            plans.push(Plan { press: None, window: 0, room: 0.0, from });
            one = done;
            continue;
        }
        // The longest time a press may come in, of all there is for the second.
        let made = |second: f32| {
            let (mut best, mut long) = ((0, 0), 0);
            for press in 0..110 {
                long = if part(town, moves, &one, by, ends(flow, k), Some(Cue::Step(press)), second).is_ok() { long + 1 } else { 0 };
                if long > best.0 {
                    best = (long, press + 1 - long);
                }
            }
            best
        };
        let (mut second, (mut window, mut first)) = seconds(by).iter().map(|&second| (second, made(second))).max_by_key(|one| one.1.0).expect("one");
        assert!(window > 0, "{} leg {k} {by:?} is not made", flow.name);
        // The middle of what the second may be too.
        let mut room = 0.0;
        let step = slip(by);
        if step > 0.0 && second < 900.0 {
            let goes = |second: f32| part(town, moves, &one, by, ends(flow, k), Some(Cue::Step(first + window / 2)), second).is_ok();
            let reach = |way: f32| (1..40).take_while(|&n| goes(second + way * step * 0.5 * n as f32)).count() as f32 * 0.5 * step;
            let (more, less) = (reach(1.0), reach(-1.0));
            room = (more + less) / step;
            second += (more - less) * 0.5;
            (window, first) = made(second);
        }
        let press = first + window / 2;
        let mut runner = one.runner.clone();
        for _ in 0..press {
            runner.step(town.place(), moves, Want { go: (to - runner.pos).ground().normalized(), jump: false, drop: false, sprint: true }, &mut Vec::new());
        }
        let line = (to - one.runner.pos).ground().normalized();
        plans.push(Plan { press: Some(((to - runner.pos).ground().dot(line), runner.vel.ground().dot(line) / 60.0, second)), window, room, from });
        one = part(town, moves, &one, by, ends(flow, k), Some(Cue::Step(press)), second).unwrap_or_else(|_| panic!("{} leg {k}", flow.name));
    }
    (plans, one)
}

/// How much what the second press waits for goes on in a step.
fn slip(by: Go) -> f32 {
    match by {
        Go::Between => 1.6,
        Go::Swing => 0.05,
        Go::Along | Go::Off | Go::Dive | Go::Bar => 1.0,
        _ => 0.0,
    }
}

/// One go at a line by hands that are so many steps off, two times in three. `falls` is told of who
/// fell at which leg, and gives who goes on from the end of it.
pub fn by_hand((town, moves, flow): (&Town, &Moves, &Flow), plans: &[Plan], hand: f32, rng: &mut Rng, mut falls: impl FnMut(usize, &One, One) -> One) -> One {
    let mut one = plans[0].from.clone();
    for (k, plan) in plans.iter().enumerate() {
        let mut off = || ((0..12).map(|_| rng.f32()).sum::<f32>() - 6.0) * hand;
        let by = flow.legs[k].0;
        let (cue, second) = match plan.press {
            Some((gap, fast, second)) => {
                let late = off();
                // The dive, the grip of a pipe and the end of a wall are seen by where one is
                // too: who left late waits less for them.
                let less = if matches!(by, Go::Dive | Go::Bar | Go::Along) { late } else { 0.0 };
                (Some(Cue::Gap(gap - late * fast)), second - less + off() * slip(by))
            }
            None => (None, 0.0),
        };
        one = match part(town, moves, &one, by, ends(flow, k), cue, second) {
            Ok(done) => done,
            Err(lost) => falls(k, &one, lost),
        };
    }
    one
}
