//! How often each line is made, at a full run and at an easy one:
//! `cargo run -q --release --example lines`.

use engine::prelude::*;
use parkour::Tuning;
use parkour::runner::Moves;
use parkour::town::{Form, Part, Town, paint, town};

#[path = "../tests/explore/mod.rs"]
#[allow(dead_code)]
mod explore;

fn main() {
    let moves = Tuning::default().moves;
    let mut most = moves.clone();
    most.run_speed *= parkour::areas::HARD;
    let mut slow = moves.clone();
    slow.run_speed *= parkour::areas::EASY;
    // How far a run goes at all, from box to box, by how much higher the far one is.
    for up in [-24.0, -12.0, 0.0, 8.0, 14.0] {
        let far = |moves: &Moves| {
            let mut far = 0.0;
            for wide in 10..80 {
                let gap = wide as f32;
                let block = |x: f32, top: f32| {
                    Part::new(Form::Block { size: vec3(80.0, 80.0, top) }, vec3(x, 0.0, top / 2.0), 0.0, paint::STONE, ("box", 0))
                };
                let town = Town::from_parts(vec![block(-40.0, 60.0), block(gap + 40.0, 60.0 + up)], Vec::new());
                if explore::share(&town, moves, vec3(-14.0, 0.0, 60.0), vec3(gap + 14.0, 0.0, 60.0 + up), false) > 0.3 {
                    far = gap;
                }
            }
            far
        };
        println!("{up} up: a gap of {}, and slowly {}", far(&moves), far(&slow));
    }
    for line in &town().lines {
        let of = |moves| explore::share(town(), moves, line.from, line.to, false) * 100.0;
        let held = |moves| explore::share(town(), moves, line.from, line.to, true) * 100.0;
        println!("{:?} {:?} {}: {:.0} of 100, a little slower {:.0}, slowly {:.0}, and with jump held {:.0} {:.0} {:.0}", line.area, line.level, line.name, of(&moves), of(&most), of(&slow), held(&moves), held(&most), held(&slow));
    }
}
