//! What a player sees at home and in the training places, by their own eyes with all that is
//! written over it: `cargo run -q --release --example seen` to out/seen/. The mirror and the
//! computer with their menus, and every stage of every place from its pad with the ghost on
//! its way.

use engine::prelude::*;
use engine::{assets::Assets, rasterize_at, sheet};
use parkour::drill::{COUNT, level};
use parkour::home::{Thing, place};
use parkour::look::Row;
use parkour::runner::Runner;
use parkour::{SEATS, Seat, Tuning, USE, Welcome, World};

fn holds(world: &mut World, inputs: [Input; SEATS], steps: usize) {
    for _ in 0..steps {
        world.step_players(&inputs, &mut Vec::new());
    }
    world.check_invariants().expect("a sound world");
}

fn press(world: &mut World, input: Input) {
    holds(world, std::array::from_fn(|seat| if seat == 0 { input } else { Input::NONE }), 1);
    holds(world, [Input::NONE; SEATS], 1);
}

fn uses() -> Input {
    Input { actions: USE.bit(), ..Input::NONE }
}

/// Four who are here, the first at one of the things at home.
fn at(thing: Thing) -> World {
    let mut world = World::new(1, Tuning { welcome: Welcome::Never, ..Tuning::default() });
    holds(&mut world, [Input { up: true, ..Input::NONE }; SEATS], 3);
    let (at, heading) = thing.stand();
    let own = world.seats[0].as_mut().expect("the first");
    own.runner = Runner::new(at, heading);
    own.heading = heading;
    holds(&mut world, [Input::NONE; SEATS], 40);
    world
}

/// One who is new, some steps after they came in.
fn newcomer(steps: usize) -> World {
    let mut world = World::new(1, Tuning::default());
    holds(&mut world, [Input::NONE; SEATS], steps);
    world
}

/// Stands somewhere at home and looks a way.
fn looks(world: &mut World, x: f32, y: f32, heading: f32) {
    let own: &mut Seat = world.seats[0].as_mut().expect("the first");
    own.runner = Runner::new(place(vec3(x, y, 0.5)), heading);
    own.heading = heading;
    holds(world, [Input::NONE; SEATS], 40);
}

fn main() {
    let assets = Assets::of::<World>().unwrap_or_else(|errors| panic!("{errors}"));
    std::fs::create_dir_all("out/seen").expect("a folder");
    let shot = |world: &World| {
        let mut d = DrawList::new();
        world.draw_seat(0, &mut d);
        d.name_marks(&engine::buttons::Names::begin(World::ACTIONS, engine::Device::Keyboard));
        engine::parts::check_gpu::<World>(&d).expect("what the graphics card can draw");
        rasterize_at(&d, assets, World::CANVAS_SIZE, Overlay::Off)
    };
    let save = |name: &str, world: &World| {
        let path = format!("out/seen/{name}.png");
        shot(world).write_png(&path, 2).expect("a picture");
        println!("{path}");
    };
    // What a new player meets: the room, the computer, the other choice, the way they look then,
    // and the room from the door.
    save("new-0-room", &newcomer(12));
    let mut world = newcomer(60);
    save("new-1-computer", &world);
    press(&mut world, Input { up: true, ..Input::NONE });
    save("new-2-just-play", &world);
    press(&mut world, Input { a: true, ..Input::NONE });
    holds(&mut world, [Input::NONE; SEATS], 30);
    save("new-3-played", &world);
    looks(&mut world, 6.0, 12.0, std::f32::consts::FRAC_PI_2);
    save("new-4-from-the-door", &world);
    looks(&mut world, 8.0, 14.0, -std::f32::consts::FRAC_PI_2);
    save("new-5-signs", &world);
    looks(&mut world, 24.0, 20.0, -2.4);
    save("new-6-computer-sign", &world);
    if std::env::args().any(|arg| arg == "new") {
        return;
    }
    for thing in Thing::ALL {
        let name = format!("{thing:?}").to_lowercase();
        let mut world = at(thing);
        save(&format!("{name}-near"), &world);
        press(&mut world, uses());
        holds(&mut world, [Input::NONE; SEATS], 40);
        save(&name, &world);
        if thing == Thing::Mirror {
            for (row, turns) in [(Row::Top, 3), (Row::TopColor, 7), (Row::Legs, 2), (Row::Hat, 1)] {
                let to = Row::ALL.iter().position(|one| *one == row).expect("a row");
                while world.seat(0).and_then(|seat| seat.menu.as_ref()).expect("open").row as usize != to {
                    press(&mut world, Input { down: true, ..Input::NONE });
                }
                for _ in 0..turns {
                    press(&mut world, Input { right: true, ..Input::NONE });
                }
            }
            holds(&mut world, [Input { look: (-1, 1), ..Input::NONE }; SEATS], 60);
            save("mirror-dressed", &world);
            // How one runs is the last row, and they run on the spot there.
            press(&mut world, Input { b: true, ..Input::NONE });
            press(&mut world, uses());
            press(&mut world, Input { up: true, ..Input::NONE });
            holds(&mut world, [Input::NONE; SEATS], 50);
            save("mirror-run", &world);
        }
    }
    let mut tiles = Vec::new();
    for k in 0..COUNT {
        let mut world = at(Thing::Computer);
        world.seats[0].as_mut().expect("the first").learnt = 0b0001_0000_0111;
        press(&mut world, uses());
        while world.seat(0).and_then(|seat| seat.menu.as_ref()).expect("open").row as usize != k {
            press(&mut world, Input { down: true, ..Input::NONE });
        }
        if k == 6 {
            save("computer-wall-runs", &world);
        }
        press(&mut world, Input { a: true, ..Input::NONE });
        for (n, stage) in level(k as u8).stages.iter().enumerate() {
            let own = world.seats[0].as_mut().expect("the first");
            let run = own.run.as_mut().expect("at a drill");
            assert_eq!(run.at(), n);
            run.since = 30 + stage.ghost.len() as u32;
            own.runner = Runner::new(stage.pad, 0.0);
            holds(&mut world, [Input::NONE; SEATS], 20);
            world.seats[0].as_mut().expect("the first").heading = 0.0;
            tiles.push(((k * 10 + n) as u64, shot(&world)));
            // On to the next as if this were done.
            let own = world.seats[0].as_mut().expect("the first");
            own.runner = Runner::new(stage.middle(), 0.0);
            own.run.as_mut().expect("at a drill").did = u32::MAX;
            holds(&mut world, [Input::NONE; SEATS], 2);
        }
    }
    for (k, tiles) in tiles.chunks(9).enumerate() {
        let path = format!("out/seen/drills-{k}.png");
        sheet::build(tiles).write_png(&path, 1).expect("a picture");
        println!("{path}");
    }
}
