//! What a player who asks for directions sees: `cargo run -q --release --example guide -- START
//! "TITLE" EVERY` to out/guide/, from a start to one of the island's own races, the phone first
//! and then each EVERY steps of a run along the dots.

use engine::prelude::*;
use engine::{assets::Assets, rasterize_at};
use parkour::race::trials;
use parkour::{LEDGES, PHONE, SEATS, Start, Tuning, Welcome, World};

#[path = "../tests/explore/follow.rs"]
mod follow;

fn press(world: &mut World, input: Input, steps: usize) {
    for k in 0..=steps {
        let mut inputs = [Input::NONE; SEATS];
        inputs[0] = if k == 0 { input } else { Input::NONE };
        world.step_players(&inputs, &mut Vec::new());
    }
    world.check_invariants().expect("a sound world");
}

fn main() {
    let given: Vec<String> = std::env::args().skip(1).collect();
    let [from, title, every] = given.as_slice() else {
        panic!("a start, the title of a race and how many steps from one picture to the next");
    };
    let (_, start) = Start::ALL.into_iter().find(|(name, _)| name == from).expect("a start");
    let race = trials().iter().position(|trial| trial.title == title).expect("a race of the island's own");
    let every: usize = every.parse().expect("a number of steps");
    let assets = Assets::of::<World>().unwrap_or_else(|errors| panic!("{errors}"));
    std::fs::create_dir_all("out/guide").expect("a folder");
    let save = |name: &str, world: &World| {
        let mut d = DrawList::new();
        world.draw_seat(0, &mut d);
        d.name_marks(&engine::buttons::Names::begin(World::ACTIONS, engine::Device::Keyboard));
        engine::parts::check_gpu::<World>(&d).expect("a frame a graphics card draws");
        rasterize_at(&d, assets, World::CANVAS_SIZE, Overlay::Off).write_png(format!("out/guide/{name}.png"), 2).expect("a picture");
    };

    let mut world = World::new(1, Tuning { start, welcome: Welcome::Never, ..Tuning::default() });
    let key = |act: Act| Input { actions: act.bit(), ..Input::NONE };
    press(&mut world, Input { up: true, ..Input::NONE }, 30);
    press(&mut world, key(PHONE), 14);
    press(&mut world, key(LEDGES), 1);
    for _ in 0..race {
        press(&mut world, Input { down: true, ..Input::NONE }, 1);
    }
    save("phone-1", &world);
    press(&mut world, Input { right: true, ..Input::NONE }, 1);
    save("phone-2", &world);
    press(&mut world, Input { a: true, ..Input::NONE }, 40);
    save("asked", &world);
    let (mut mind, mut step) = (follow::Mind::default(), 0);
    let there = follow::follow(&mut world, &mut mind, true, 60 * 150, |world| {
        if step % every == 0 {
            save(&format!("run-{:03}", step / every), world);
        }
        step += 1;
    });
    save("end", &world);
    println!("{} after {step} steps, the dots laid anew {} times", if there.is_some() { "there" } else { "not there" }, mind.again);
}
