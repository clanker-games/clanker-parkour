//! What the one who shows each stage of the training places does: `cargo run -q --release
//! --example drills`, or `-- DRILL` for one with every step of how it goes.

use parkour::drill::{ABOUT, COUNT, LESSONS, level, plays};
use parkour::{Tuning};

fn main() {
    let only: Option<usize> = std::env::args().nth(1).map(|text| text.parse().expect("a number"));
    let moves = Tuning::default().moves;
    for k in (0..COUNT).filter(|k| only.is_none_or(|only| only == *k)) {
        let level = level(k as u8);
        println!("{k} {}: {} parts, {} ledges", ABOUT[k].0, level.town.parts.len(), level.town.ledges.len());
        for (n, stage) in level.stages.iter().enumerate() {
            let mut last = String::new();
            let go = plays(level, n, |runner, step| {
                let mode = format!("{:?}", runner.mode);
                let mode = mode.split(' ').next().unwrap_or("").to_string();
                if only.is_some() && (mode != last || step % 60 == 0) {
                    println!("      {step:4} {mode:8} {:.1?}", (runner.pos.x, runner.pos.y, runner.pos.z));
                    last = mode;
                }
                (stage.play)(runner, step)
            }, &moves);
            println!("   {} {}: {} in {} steps, did {:b} of {:b}, ends {:.1?}", n, LESSONS[k].steps[n].name, if go.done { "done" } else { "NOT DONE" }, go.steps, go.did, stage.needs, go.end.pos);
        }
    }
}
