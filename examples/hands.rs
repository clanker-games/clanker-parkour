//! How the lines of the underground go for hands that are early and late:
//! `cargo run -q --release --example hands -- [RUNS] ["NAME" ...]`. Each press is meant for the middle
//! of the time it may come in, seen by where one is, and comes off that by a chance amount. It says
//! at which legs they fall, how often, and what a fall costs by the quickest way back up.

use engine::prelude::*;
use parkour::areas::{Area, Flow};
use parkour::race::{Rules, is_by, trials};
use parkour::runner::{Mode, Moves, Want};
use parkour::town::{Town, town};
use parkour::Tuning;

#[path = "../tests/explore/mod.rs"]
#[allow(dead_code)]
mod explore;
#[path = "../tests/explore/afoot.rs"]
#[allow(dead_code)]
mod afoot;
use explore::hands::{by_hand, plans};

/// How far off a press comes, in steps, of two in three: a good hand, a usual one and a new one.
const HANDS: [f32; 3] = [2.0, 4.0, 6.0];

fn told(town: &Town, moves: &Moves, flow: &Flow, runs: usize) -> String {
    let (plans, last) = plans(town, moves, flow);
    let mut said = format!("{} {:?}, {:.1} s with no press off\n", flow.name, flow.level, last.steps as f32 / 60.0);
    let flags = &trials().iter().find(|trial| trial.name == flow.name).expect("its race").rules.by;
    let mut climbs = afoot::Climbs::default();
    let mut rng = Rng::new(7);
    let mut table: Vec<[(usize, Vec<u32>); 3]> = flow.legs.iter().map(|_| Default::default()).collect();
    for (h, hand) in HANDS.into_iter().enumerate() {
        let (mut clean, mut fell, mut times) = (0, 0, Vec::new());
        for _ in 0..runs {
            let mut falls = 0;
            let one = by_hand((town, moves, flow), &plans, hand, &mut rng, |k, one, mut lost| {
                let plan = &plans[k];
                falls += 1;
                table[k][h].0 += 1;
                // Until they stand or lie somewhere, and then the quickest way there is.
                for _ in 0..200 {
                    if matches!(lost.runner.mode, Mode::Ground) {
                        break;
                    }
                    let drop = matches!(lost.runner.mode, Mode::Hang { .. } | Mode::Swing { .. });
                    lost.runner.step(town.place(), moves, Want { go: Vec2::ZERO, jump: false, drop, sprint: false }, &mut Vec::new());
                    lost.steps += 1;
                }
                let next = plans.get(k + 1).map_or(&last, |plan| &plan.from);
                let kept = &mut table[k][h].1;
                let cost = if kept.len() < 5 {
                    // Back on where they fell, a little before it or after, whichever is
                    // quickest, but by the middle flags.
                    let at = |j: usize| plans.get(j).map_or(&last, |plan| &plan.from);
                    let mut least = 2400;
                    for j in (k.saturating_sub(5)..=(k + 6).min(plans.len())).rev() {
                        if (k + 1..j).any(|m| flags.iter().any(|flag| is_by(at(m).runner.pos, *flag))) {
                            continue;
                        }
                        // What is done again, or done without.
                        let again = next.steps as i32 - at(j).steps as i32;
                        let most = (least as i32 - again).max(0) as u32;
                        if let Some(way) = afoot::fastest(town, moves, (lost.runner.pos, &Rules::default(), at(j).runner.pos), most, Some(&mut climbs)) {
                            least = least.min((way.steps as i32 + again).max(0) as u32);
                        }
                    }
                    // And up to speed again.
                    let cost = (lost.steps - one.steps + least + 30).saturating_sub(next.steps - plan.from.steps);
                    kept.push(cost);
                    cost
                } else {
                    kept.iter().sum::<u32>() / kept.len() as u32
                };
                let steps = one.steps + next.steps - plan.from.steps + cost;
                let mut one = next.clone();
                one.steps = steps;
                one
            });
            clean += usize::from(falls == 0);
            fell += falls;
            times.push(one.steps);
        }
        times.sort_unstable();
        said += &format!("  presses off by {:.0} ms: {}% with no fall, {:.1} falls a run, {:.1} s in the middle, {:.1} at the slow end\n", hand * 1000.0 / 60.0, clean * 100 / runs, fell as f32 / runs as f32, times[runs / 2] as f32 / 60.0, times[runs * 9 / 10] as f32 / 60.0);
    }
    for (k, row) in table.iter().enumerate() {
        if plans[k].press.is_none() && row.iter().all(|one| one.0 == 0) {
            continue;
        }
        let all: Vec<u32> = row.iter().flat_map(|one| one.1.iter().copied()).collect();
        let costs = if all.is_empty() { String::new() } else { format!("costs {:.1} s, {:.1} at most", all.iter().sum::<u32>() as f32 / all.len() as f32 / 60.0, *all.iter().max().unwrap() as f32 / 60.0) };
        let share = row.iter().map(|one| format!("{:>3}%", one.0 * 100 / runs)).collect::<Vec<_>>().join(" ");
        said += &format!("  {k:>2} {:<7} window {:>3} {:>3.0}  falls {share}  {costs}\n", format!("{:?}", flow.legs[k].0), plans[k].window, plans[k].room);
    }
    said
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let runs = args.first().and_then(|text| text.parse().ok()).unwrap_or(200);
    args.retain(|text| text.parse::<usize>().is_err());
    let moves = &Tuning::default().moves;
    let town = town();
    let flows: Vec<&Flow> = town.flows.iter().filter(|flow| if args.is_empty() { flow.area == Area::Underground } else { args.iter().any(|name| name == flow.name) }).collect();
    std::thread::scope(|scope| {
        let all: Vec<_> = flows.into_iter().map(|flow| scope.spawn(move || told(town, moves, flow, runs))).collect();
        all.into_iter().for_each(|one| println!("{}", one.join().expect("a line")));
    });
}
