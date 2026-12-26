//! A race of the island's own as its runners see it: `cargo run -q --release --example ride --
//! "TITLE" [EVERY [SEAT]]`. Eight go one behind the other, the best way there is known to run it,
//! and a picture is written every so many steps by the eyes of one of them, to `out/ride/`.

use engine::prelude::*;
use engine::{assets::Assets, rasterize_at};
use parkour::race::{Course, trials};
use parkour::runner::{Runner, Want};
use parkour::town::town;
use parkour::{DROP, SEATS, SPRINT, Start, Tuning, USE, World};

#[path = "../tests/explore/mod.rs"]
#[allow(dead_code)]
mod explore;

/// Steps from one runner to the next.
const APART: usize = 14;

fn input_of(want: Want) -> Input {
    let mut input = Input { a: want.jump, up: want.go.length() > 0.5, ..Input::NONE };
    for (held, act) in [(want.drop, DROP), (want.sprint, SPRINT)] {
        input.actions |= if held { act.bit() } else { 0 };
    }
    input
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let title = args.first().expect("the title of a race");
    let number = |k: usize, or: usize| args.get(k).map_or(or, |text| text.parse().expect("a number"));
    let (every, seat) = (number(1, 60), number(2, 4));
    let k = trials().iter().position(|trial| trial.title == title).expect("a race of that title");
    let trial = &trials()[k];
    let moves = Tuning::default().moves;
    let flow = town().flows.iter().find(|flow| flow.name == trial.name).expect("its line");
    let held = explore::flows::fly(town(), &moves, &parkour::areas::Flow { from: trial.start.at, ..flow.clone() }).held;

    let assets = Assets::of::<World>().unwrap_or_else(|errors| panic!("{errors}"));
    let folder = format!("out/ride/{}", title.replace(' ', "_"));
    std::fs::create_dir_all(&folder).expect("a folder");
    let mut world = World::new(1, Tuning { start: Start::Underground, ..Tuning::default() });
    let step = |world: &mut World, inputs: &[Input; SEATS]| world.step_players(inputs, &mut Vec::new());
    for _ in 0..2 {
        step(&mut world, &[Input { up: true, ..Input::NONE }; SEATS]);
    }
    for own in world.seats.iter_mut().flatten() {
        (own.racing, own.runner, own.heading) = (None, Runner::new(trial.start.at, trial.start.heading), trial.start.heading);
    }
    step(&mut world, &[Input { actions: USE.bit(), ..Input::NONE }; SEATS]);
    for _ in 0..10 {
        step(&mut world, &[Input::NONE; SEATS]);
    }
    assert!(world.seats.iter().flatten().all(|own| own.racing.as_ref().is_some_and(|racing| racing.course == Some(Course::Trial(k as u8)))), "not all are on the mark");
    // Where each has to be, whatever a button makes of it.
    let mut exact: Vec<Runner> = vec![Runner::new(trial.start.at, trial.start.heading); SEATS];
    for now in 0..held.len() + seat * APART + 60 {
        let mut inputs = [Input::NONE; SEATS];
        for index in 0..SEATS {
            let Some(want) = now.checked_sub(index * APART).and_then(|at| held.get(at)) else { continue };
            let own = world.seats[index].as_mut().expect("in");
            own.runner = exact[index].clone();
            if want.go != Vec2::ZERO {
                // The view goes round with the way, as a hand does it.
                let off = parkour::runner::wrapped(want.go.angle() - own.heading);
                own.heading += off;
            }
            exact[index].step(town().place(), &moves, *want, &mut Vec::new());
            inputs[index] = input_of(*want);
        }
        step(&mut world, &inputs);
        if now % every == 0 {
            let mut d = DrawList::new();
            world.draw_seat(seat as u32, &mut d);
            d.name_marks(&engine::buttons::Names::begin(World::ACTIONS, engine::Device::Keyboard));
            rasterize_at(&d, assets, World::CANVAS_SIZE, Overlay::Off).write_png(format!("{folder}/{:04}.png", now / every), 2).expect("a picture");
        }
    }
    println!("{folder}");
}
