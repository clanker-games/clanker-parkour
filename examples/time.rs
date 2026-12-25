//! How long the game's parts take, which no test measures:
//! `cargo run -q --release --example time`.

// A clock, to time what is done. Nothing here is the game's state.
#![allow(clippy::disallowed_types)]

use std::time::Instant;

use engine::assets::Assets;
use engine::prelude::*;
use engine::rasterize_at;
use parkour::ledge::Ledges;
use parkour::runner::RUNNER;
use parkour::town::{Town, buildings, town};
use parkour::{SEATS, Start, Tuning, World};

fn main() {
    let ms = |from: Instant| from.elapsed().as_secs_f64() * 1000.0;
    for (name, make) in [("the street alone", Town::of as fn(_) -> _), ("the island", Town::whole)] {
        let start = Instant::now();
        let made = make(buildings(1));
        println!("{name} made: {:.1} ms, {} parts, {} triangles", ms(start), made.parts.len(), made.solids.tris().len());
        let start = Instant::now();
        let found = Ledges::find(&made.solids, &RUNNER);
        println!("  its {} ledges found: {:.1} ms", found.len(), ms(start));
    }

    let easy = town().marks.iter().filter(|mark| mark.level == parkour::areas::Level::Easy).count();
    println!("{} marks in the areas, {easy} of them easy, and {} lines", town().marks.len(), town().lines.len());
    let assets = Assets::of::<World>().unwrap_or_else(|errors| panic!("{errors}"));
    for (name, start) in Start::ALL {
        let world = World::new(1, Tuning { start, ..Tuning::default() });
        let (mut listed, mut drawn, mut count) = (f64::INFINITY, f64::INFINITY, 0);
        for _ in 0..10 {
            let start = Instant::now();
            let mut d = DrawList::new();
            world.draw(&mut d);
            listed = listed.min(ms(start));
            std::hint::black_box(rasterize_at(&d, assets, World::CANVAS_SIZE, Overlay::Off));
            drawn = drawn.min(ms(start));
            count = d.commands().len();
        }
        println!("a frame from {name}: {count} commands listed in {listed:.2} ms, and drawn at 640x360 by the CPU {drawn:.1} ms");
    }

    let mut world = World::new(1, Tuning { start: Start::Wall, ..Tuning::default() });
    let mut steps = Vec::new();
    for frame in 0..6000 {
        let hold = |seat: usize| {
            let at = frame + seat * 37;
            Input { up: at % 300 < 200, a: at % 40 < 3, left: at % 300 > 220, ..Input::NONE }
        };
        let inputs: [Input; SEATS] = std::array::from_fn(hold);
        let start = Instant::now();
        world.step_players(&inputs, &mut Vec::new());
        steps.push(ms(start));
    }
    steps.sort_by(f64::total_cmp);
    println!("a step of eight: median {:.4} ms, one in a hundred over {:.4}, most {:.4}", steps[3000], steps[5940], steps[5999]);
}
