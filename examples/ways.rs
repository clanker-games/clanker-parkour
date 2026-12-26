//! Writes `src/ways.net`, the ways on foot all over the island and under it that directions to a
//! race are found on: `cargo run -q --release --example ways`, some ten seconds, after any change
//! to what stands or to how a runner moves. Then it says how large it is, how long a way takes
//! to find and which of the places to get to no way leads up to.

// A clock, to time what is done. Nothing here is the game's state.
#![allow(clippy::disallowed_types)]

use std::time::Instant;

use parkour::race::trials;
use parkour::town::town;
use parkour::way::{By, Net};
use parkour::{Start, home, net};

fn main() -> std::io::Result<()> {
    let threads = std::thread::available_parallelism().map_or(4, |count| count.get());
    let (home, _) = home::slot(0);
    let begun = Instant::now();
    let bytes = net::made(town(), home, threads);
    std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/src/ways.net"), &bytes)?;
    let (spots, others) = net_size(&bytes);
    println!("{} bytes in {:.1} s: {spots} spots, {others} ways between them that are not on foot", bytes.len(), begun.elapsed().as_secs_f32());

    let begun = Instant::now();
    let net = Net::read(&bytes).expect("the net just made");
    println!("read in {:.1} ms", begun.elapsed().as_secs_f32() * 1000.0);

    let mut took = Vec::new();
    for trial in trials() {
        for (from, start) in Start::ALL {
            let begun = Instant::now();
            let way = net.straight(start.slot(0).0, trial.start.at);
            took.push((begun.elapsed().as_secs_f32() * 1000.0, from, trial.title));
            let way = way.unwrap_or_default();
            if from == "home" {
                let long: f32 = way.windows(2).map(|two| (two[1].at - two[0].at).length()).sum();
                let climbs = way.iter().filter(|turn| turn.by == By::Climb).count();
                println!("{:<18} {:4.0} m from home, {climbs} climbs", trial.title, long / 8.0);
            }
        }
    }
    took.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (worst, from, to) = took[took.len() - 1];
    println!("a way takes {:.1} ms, and at the most {worst:.1} ms, from {from} to {to}", took[took.len() / 2].0);

    for mark in &town().marks {
        let end = net.straight(home, mark.at).and_then(|way| way.last().copied()).expect("a way to under it");
        let off = end.at - mark.at;
        if off.ground().length() > 12.0 || off.z.abs() > 12.0 {
            println!("no way up to {}: it ends {:.0} m beside it and {:.0} m under it", mark.name, off.ground().length() / 8.0, -off.z / 8.0);
        }
    }
    Ok(())
}

fn net_size(bytes: &[u8]) -> (usize, usize) {
    Net::read(bytes).expect("the net just made").size()
}
