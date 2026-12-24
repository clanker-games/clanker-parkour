//! How often each line is made, at a full run and at an easy one:
//! `cargo run -q --release --example lines`, with how far a jump, a wall, a bar and a
//! vault get one, or `-- named` for what the areas name alone.

use engine::prelude::*;
use parkour::Tuning;
use parkour::areas::{Area, By, Level, Trick};
use parkour::runner::Moves;
use parkour::town::{Form, Part, Town, paint, town};

#[path = "../tests/explore/mod.rs"]
#[allow(dead_code)]
mod explore;

fn main() {
    let named = std::env::args().any(|arg| arg == "named");
    let moves = Tuning::default().moves;
    let mut most = moves.clone();
    most.run_speed *= parkour::areas::HARD;
    let mut slow = moves.clone();
    slow.run_speed *= parkour::areas::EASY;
    // How far a run goes at all, from box to box, by how much higher the far one is.
    for up in [-24.0, -12.0, 0.0, 8.0, 14.0].into_iter().filter(|_| !named) {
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
    // How far a run along a wall and a bar half way get one, from top to top.
    let block = |at: Vec3, size: Vec3| Part::new(Form::Block { size }, at, 0.0, paint::STONE, ("box", 0));
    for by in [By::Along, By::Swing, By::Off].into_iter().filter(|_| !named) {
        for up in [-10.0, 0.0, 8.0] {
            let far = |moves: &Moves| {
                let mut far = 0.0;
                for wide in 20..70 {
                    let gap = 2.0 * wide as f32;
                    let mut parts = vec![
                        block(vec3(-40.0, 0.0, 30.0), vec3(80.0, 60.0, 60.0)),
                        block(vec3(gap + 40.0, 0.0, 30.0 + up / 2.0), vec3(80.0, 60.0, 60.0 + up)),
                    ];
                    match by {
                        By::Along => parts.push(block(vec3(gap / 2.0, 30.0, 60.0), vec3(gap + 40.0, 40.0, 120.0))),
                        By::Swing => parts.push(block(vec3(gap / 2.0, 0.0, 81.3), vec3(1.4, 40.0, 1.4))),
                        _ => parts.push(block(vec3(-1.2, 0.0, 64.0), vec3(2.4, 60.0, 8.0))),
                    }
                    let town = Town::from_parts(parts, Vec::new());
                    let trick = Trick {
                        area: Area::Park, name: "", by, level: Level::Easy,
                        from: vec3(-26.0, 4.0, 60.0), to: vec3(gap + 10.0, 4.0, 60.0 + up),
                    };
                    if explore::does(&town, moves, &trick) > 0.5 {
                        far = gap;
                    }
                }
                far
            };
            println!("{by:?}, {up} up: a gap of {}, a little slower {}, and slowly {}", far(&moves), far(&most), far(&slow));
        }
    }
    let at = |at: Vec3| format!("{:.0},{:.0},{:.0}", at.x, at.y, at.z);
    for trick in &town().tricks {
        let of = |moves| explore::does(town(), moves, trick) * 100.0;
        let jump = explore::share(town(), &moves, trick.from, trick.to, false) * 100.0;
        println!("{:?} {:?} {:?}, {}, {} to {}: {:.0} of 100, a little slower {:.0}, slowly {:.0}, and by a jump {jump:.0}", trick.area, trick.by, trick.level, trick.name, at(trick.from), at(trick.to), of(&moves), of(&most), of(&slow));
    }
    for line in &town().lines {
        let of = |moves| explore::share(town(), moves, line.from, line.to, false) * 100.0;
        let held = |moves| explore::share(town(), moves, line.from, line.to, true) * 100.0;
        println!("{:?} {:?} {}: {:.0} of 100, a little slower {:.0}, slowly {:.0}, and with jump held {:.0} {:.0} {:.0}", line.area, line.level, line.name, of(&moves), of(&most), of(&slow), held(&moves), held(&most), held(&slow));
    }
}
