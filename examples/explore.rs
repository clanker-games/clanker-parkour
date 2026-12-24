//! What runners reach by presses alone in each area, or in those named:
//! `cargo run -q --release --example explore -- [AREA ...]`. `SLOW=1` is for a player
//! who never quite runs flat out, `RUN=1` for one who runs and never sprints, and else
//! they run and sprint.

use parkour::areas::Area;
use parkour::town::town;
use parkour::{Start, Tuning};

#[path = "../tests/explore/mod.rs"]
#[allow(dead_code)]
mod explore;

fn main() {
    let named: Vec<String> = std::env::args().skip(1).collect();
    let mut moves = Tuning::default().moves;
    if std::env::var_os("SLOW").is_some() {
        moves.run_speed *= parkour::areas::EASY;
        moves.sprint_speed = moves.run_speed;
    }
    if std::env::var_os("RUN").is_some() {
        moves.sprint_speed = moves.run_speed;
    }
    for (name, start) in Start::ALL {
        let street = (start == Start::Street).then_some(Area::Street);
        let Some(area) = start.area().or(street) else {
            continue;
        };
        if !named.is_empty() && !named.iter().any(|one| one == name) {
            continue;
        }
        let half = match name {
            "street" => engine::prelude::vec2(370.0, 200.0),
            "site" => engine::prelude::vec2(215.0, 236.0),
            _ => engine::prelude::vec2(215.0, 200.0),
        };
        let found = explore::explore(town(), &moves, start.slot(0).0, area.at(), half);
        let highest = found.places.iter().fold(0.0_f32, |z, p| z.max(p.z));
        println!("{name}: {} places, the highest {highest:.1}", found.places.len());
        for mark in town().marks.iter().filter(|mark| mark.area == area) {
            let near = (found.places.iter()).filter(|p| (p.ground() - mark.at.ground()).length() < 20.0).fold(-99.0_f32, |z, p| z.max(p.z));
            println!("  {} {:?} {}: {:.1}, and {near:.1} got to near it", if found.reached(mark.at) { "yes" } else { "NO " }, mark.level, mark.name, mark.at.z);
        }
        let lost = found.no_way_back(area.at(), half);
        for p in lost.iter().take(4) {
            let id = found.places.iter().position(|q| q == p).expect("it is one");
            println!("    {p:?} goes to {:?}", found.ways[id].iter().map(|&to| found.places[to as usize]).collect::<Vec<_>>());
        }
        println!("  {} with no way back {:?}", lost.len(), &lost[..lost.len().min(6)]);
        println!("  {} stuck {:?}", found.stuck.len(), &found.stuck[..found.stuck.len().min(6)]);
    }
}
