//! How fast the races of the island's own are gone by their line, and by one who runs along the
//! ground instead, with two flags alone and by what the race asks: `cargo run -q --release --example beaten -- [TITLE ...]`.

use parkour::Tuning;
use parkour::areas::is_ground;
use parkour::race::{clock, trials};
use parkour::runner::{Mode, Runner};
use parkour::town::town;

#[path = "../tests/explore/mod.rs"]
#[allow(dead_code)]
mod explore;
#[path = "../tests/explore/afoot.rs"]
mod afoot;

fn main() {
    let only: Vec<String> = std::env::args().skip(1).collect();
    let (town, moves) = (town(), &Tuning::default().moves);
    let said = move |trial: &parkour::race::Trial| {
        let flow = town.flows.iter().find(|flow| flow.name == trial.name).expect("its line");
        let flown = explore::flows::fly(town, moves, &parkour::areas::Flow { from: trial.start.at, ..flow.clone() });
        let mut runner = Runner::new(trial.start.at, trial.start.heading);
        let (mut down, mut first, mut over) = (0, None, None);
        for (step, want) in flown.held.iter().enumerate() {
            runner.step(town.place(), moves, *want, &mut Vec::new());
            if matches!(runner.mode, Mode::Ground | Mode::Roll { .. } | Mode::Slide { .. }) && is_ground(runner.pos) {
                down += 1;
                first.get_or_insert(step);
            }
            if over.is_none() && step > 60 && parkour::race::is_there(runner.pos, trial.finish) {
                over = Some(step as u32 + 1);
            }
        }
        let steps = over.unwrap_or(flown.steps);
        let plain = parkour::race::Rules::default();
        let mut climbs = afoot::Climbs::default();
        let afoot = |rules: &parkour::race::Rules, climbs: Option<&mut afoot::Climbs>| match afoot::fastest(town, moves, (trial.start.at, rules, trial.finish), steps * 3 / 2, climbs) {
            Some(way) => format!("{} ({:.2})", clock(way.steps), way.steps as f32 / steps as f32),
            None => "over half as long again".to_string(),
        };
        let two = afoot(&plain, Some(&mut climbs));
        let ruled = afoot(&trial.rules, Some(&mut climbs));
        let feet = afoot(&trial.rules, None);
        let asks = format!("{} middle flags{}", trial.rules.by.len(), if trial.rules.no_ground { ", no ground" } else { "" });
        format!("{:<18} {:?} {}, on the ground {down} steps from {first:?} | along the ground with two flags alone {two} | {asks}: {ruled}, by feet alone {feet}", trial.title, trial.level, clock(steps))
    };
    let chosen: Vec<_> = trials().iter().filter(|trial| only.is_empty() || only.iter().any(|title| title == trial.title)).collect();
    std::thread::scope(|scope| {
        let all: Vec<_> = chosen.into_iter().map(|trial| scope.spawn(move || said(trial))).collect();
        all.into_iter().for_each(|one| println!("{}", one.join().expect("a line")));
    });
}
