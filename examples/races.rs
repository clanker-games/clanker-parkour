//! What a player sees of races, by their own eyes: `cargo run -q --release --example races` to
//! out/races/. A first flag, the way that is marked out, a flag with its times, a go beside the
//! pale runner of the best, the end of one, the phone's list, and flags from the air.

use engine::prelude::*;
use engine::{assets::Assets, rasterize_at};
use parkour::race::{Course, trials};
use parkour::runner::{Runner, Want};
use parkour::town::town;
use parkour::{DROP, FLAG, LEDGES, PHONE, SEATS, SPRINT, Start, Tuning, USE, World};

#[path = "../tests/explore/mod.rs"]
#[allow(dead_code)]
mod explore;

fn holds(world: &mut World, index: usize, input: Input, steps: usize) {
    for _ in 0..steps {
        let mut inputs = [Input::NONE; SEATS];
        inputs[index] = input;
        world.step_players(&inputs, &mut Vec::new());
    }
    world.check_invariants().expect("a sound world");
}

fn press(world: &mut World, index: usize, act: Act) {
    holds(world, index, Input { actions: act.bit(), ..Input::NONE }, 1);
    holds(world, index, Input::NONE, 1);
}

fn input_of(want: Want) -> Input {
    let mut input = Input { a: want.jump, up: want.go.length() > 0.5, ..Input::NONE };
    for (held, act) in [(want.drop, DROP), (want.sprint, SPRINT)] {
        input.actions |= if held { act.bit() } else { 0 };
    }
    input
}

/// Seat `index` runs the race `trial` by what `held` has, `late` steps after the start.
fn goes(world: &mut World, index: usize, held: &[Want], late: usize, steps: usize) {
    holds(world, index, Input { up: true, ..Input::NONE }, late.min(1));
    let mut exact = world.seat(index).expect("in").runner.clone();
    for want in held.iter().take(steps) {
        let own = world.seats[index].as_mut().expect("in");
        own.runner = exact.clone();
        if want.go != Vec2::ZERO {
            own.heading = want.go.angle();
        }
        exact.step(town().place(), &Tuning::default().moves, *want, &mut Vec::new());
        holds(world, index, input_of(*want), 1);
    }
}

fn to(world: &mut World, index: usize, course: Course) {
    let (start, _) = world.races.ends(course).expect("a race");
    let own = world.seats[index].as_mut().expect("in");
    (own.racing, own.runner, own.heading) = (None, Runner::new(start.at, start.heading), start.heading);
    press(world, index, USE);
    holds(world, index, Input::NONE, 10);
}

fn main() {
    let assets = Assets::of::<World>().unwrap_or_else(|errors| panic!("{errors}"));
    std::fs::create_dir_all("out/races").expect("a folder");
    let write = |name: &str, d: &DrawList| {
        let path = format!("out/races/{name}.png");
        rasterize_at(d, assets, World::CANVAS_SIZE, Overlay::Off).write_png(&path, 2).expect("a picture");
        println!("{path}");
    };
    let save = |name: &str, world: &World, index: u32| {
        let mut d = DrawList::new();
        world.draw_seat(index, &mut d);
        d.name_marks(&engine::buttons::Names::begin(World::ACTIONS, engine::Device::Keyboard));
        engine::parts::check_gpu::<World>(&d).expect("what the graphics card can draw");
        write(name, &d);
    };
    let mut world = World::new(1, Tuning { start: Start::Medina, ..Tuning::default() });
    for index in 0..SEATS {
        holds(&mut world, index, Input { up: true, ..Input::NONE }, 2);
    }
    holds(&mut world, 0, Input::NONE, 30);
    save("before", &world, 0);
    press(&mut world, 0, FLAG);
    holds(&mut world, 0, Input::NONE, 10);
    save("first-flag", &world, 0);
    save("friend-sees-it", &world, 1);

    // Along the street and over the first bus, by one who sprints, and then with him one who runs.
    let mut street = World::new(1, Tuning { start: Start::Street, ..Tuning::default() });
    for index in 0..SEATS {
        holds(&mut street, index, Input { up: true, ..Input::NONE }, 2);
    }
    holds(&mut street, 1, Input::NONE, 20);
    let fast = Input { up: true, actions: SPRINT.bit(), ..Input::NONE };
    press(&mut street, 1, FLAG);
    holds(&mut street, 1, fast, 60);
    holds(&mut street, 1, Input { a: true, ..fast }, 6);
    holds(&mut street, 1, fast, 70);
    save("on-the-way", &street, 1);
    holds(&mut street, 1, fast, 100);
    press(&mut street, 1, FLAG);
    holds(&mut street, 1, Input::NONE, 25);
    save("second-flag", &street, 1);
    save("friend-is-told", &street, 0);
    let planted = Course::Planted(street.races.planted[0].id);
    to(&mut street, 0, planted);
    for (name, steps) in [("chase-1", 74), ("chase-2", 40), ("chase-3", 60)] {
        holds(&mut street, 0, Input { up: true, ..Input::NONE }, steps);
        save(name, &street, 0);
    }
    holds(&mut street, 0, fast, 200);
    save("chase-done", &street, 0);

    // A race of the island's own: two have been, and the third goes beside the best.
    let k = trials().iter().position(|trial| trial.title == "White houses").expect("a trial");
    let course = Course::Trial(k as u8);
    let flow = town().flows.iter().find(|flow| flow.name == trials()[k].name).expect("its line");
    let flow = parkour::areas::Flow { from: trials()[k].start.at, ..flow.clone() };
    let held = explore::flows::fly(town(), &Tuning::default().moves, &flow).held;
    to(&mut world, 1, course);
    goes(&mut world, 1, &held, 0, 400);
    to(&mut world, 2, course);
    goes(&mut world, 2, &held, 1, 400);
    holds(&mut world, 0, Input::NONE, 400);
    let own = world.seats[0].as_mut().expect("in");
    (own.racing, own.runner, own.heading) = (None, Runner::new(trials()[k].start.at, trials()[k].start.heading), trials()[k].start.heading);
    holds(&mut world, 0, Input::NONE, 10);
    save("at-the-flag", &world, 0);
    press(&mut world, 0, USE);
    holds(&mut world, 0, Input::NONE, 20);
    save("on-the-mark", &world, 0);
    // A little late off the mark, so that the best is ahead.
    let mut slow = vec![Want { go: held[0].go * 0.6, ..Want::default() }; 2];
    slow.extend(&held);
    for want in &mut slow[..40] {
        want.sprint = false;
    }
    for (name, steps) in [("beside-the-best-1", 70), ("beside-the-best-2", 120), ("beside-the-best-3", 180)] {
        let mut world = world.clone();
        goes(&mut world, 0, &slow, 0, steps);
        save(name, &world, 0);
    }
    let mut end = world.clone();
    goes(&mut end, 0, &held, 0, 400);
    holds(&mut end, 0, Input::NONE, 10);
    save("done", &end, 0);
    press(&mut world, 0, PHONE);
    press(&mut world, 0, LEDGES);
    holds(&mut world, 0, Input::NONE, 20);
    save("phone", &world, 0);

    // A race that asks more than two flags: marked out over the flats with one in the middle, the
    // ground forbidden in it, and tried by a friend, who misses the flag and then comes down.
    let mut roofs = World::new(1, Tuning { start: Start::Concrete, ..Tuning::default() });
    for index in 0..SEATS {
        holds(&mut roofs, index, Input { up: true, ..Input::NONE }, 2);
    }
    let flow = town().flows.iter().find(|flow| flow.name == "off the flats and out to sea").expect("its line").clone();
    let held = explore::flows::fly(town(), &Tuning::default().moves, &flow).held;
    let heading = (flow.legs[0].1 - flow.from).ground().angle();
    let own = roofs.seats[1].as_mut().expect("in");
    (own.runner, own.heading) = (Runner::new(flow.from, heading), heading);
    holds(&mut roofs, 1, Input::NONE, 10);
    press(&mut roofs, 1, FLAG);
    let half = held.iter().scan(Runner::new(flow.from, heading), |runner, want| {
        runner.step(town().place(), &Tuning::default().moves, *want, &mut Vec::new());
        Some(runner.pos)
    });
    let half = half.take_while(|at| (*at - flow.legs[0].1).ground().length() > 4.0).count();
    goes(&mut roofs, 1, &held, 0, half);
    save("middle-before", &roofs, 1);
    press(&mut roofs, 1, USE);
    holds(&mut roofs, 1, Input::NONE, 20);
    save("middle-planted", &roofs, 1);
    let own = roofs.seats[1].as_mut().expect("in");
    own.runner = Runner::new(flow.legs[2].1, 0.6);
    own.heading = 0.6;
    holds(&mut roofs, 1, Input::NONE, 10);
    press(&mut roofs, 1, FLAG);
    holds(&mut roofs, 1, Input::NONE, 10);
    save("never-touched", &roofs, 1);
    press(&mut roofs, 1, LEDGES);
    save("ground-forbidden", &roofs, 1);
    let ruled = Course::Planted(roofs.races.planted[0].id);
    let own = roofs.seats[0].as_mut().expect("in");
    (own.runner, own.heading) = (Runner::new(flow.from, heading), heading);
    holds(&mut roofs, 0, Input::NONE, 10);
    save("at-a-ruled-flag", &roofs, 0);
    to(&mut roofs, 0, ruled);
    save("on-a-ruled-mark", &roofs, 0);
    goes(&mut roofs, 0, &held, 0, half / 2);
    save("to-the-middle", &roofs, 0);
    let mut by = roofs.clone();
    let own = by.seats[0].as_mut().expect("in");
    own.runner = Runner::new(flow.legs[0].1, heading);
    holds(&mut by, 0, Input::NONE, 6);
    save("by-the-middle", &by, 0);
    let own = roofs.seats[0].as_mut().expect("in");
    own.runner = Runner::new(flow.legs[2].1, 0.6);
    holds(&mut roofs, 0, Input::NONE, 6);
    save("missed-a-flag", &roofs, 0);
    let own = roofs.seats[0].as_mut().expect("in");
    (own.runner, own.heading) = (Runner::new(Start::Concrete.slot(0).0, heading), heading);
    holds(&mut roofs, 0, Input { up: true, ..Input::NONE }, 12);
    save("touched-the-ground", &roofs, 0);
    holds(&mut roofs, 0, Input { up: true, ..Input::NONE }, 60);
    save("back-on-the-mark", &roofs, 0);

    // The same races in a shared world that is opened again: one time is of an older island,
    // one of someone who is as blue as the best, and one race has lost its ground.
    let mut kept = end.races.kept();
    let mut other = kept.trials[0].runs[0].clone();
    (other.who, other.steps) = (other.who + 50, other.steps + 31);
    kept.trials[0].runs.push(other);
    let faster = parkour::runner::Moves { sprint_speed: 80.0, ..Tuning::default().moves };
    kept.trials[0].runs[1].ground = parkour::older::Ground::of(&kept.trials[0].runs[1].track, &town().solids, &faster);
    let mut lost = street.races.planted[0].clone();
    lost.finish.z += 300.0;
    kept.flags = vec![street.races.planted[0].clone(), lost];
    (kept.flags[0].id, kept.flags[1].id) = (1, 2);
    let mut world_again = World::load(1, Tuning::default(), &Save::of(&kept)).unwrap();
    for index in 0..SEATS {
        holds(&mut world_again, index, Input { up: true, ..Input::NONE }, 2);
    }
    let at = |world: &mut World, course: Course| {
        let (start, _) = world.races.ends(course).unwrap();
        world.seats[0].as_mut().unwrap().put(start.at, start.heading);
        holds(world, 0, Input::NONE, 10);
    };
    at(&mut world_again, course);
    save("a-world-again", &world_again, 0);
    press(&mut world_again, 0, PHONE);
    press(&mut world_again, 0, LEDGES);
    holds(&mut world_again, 0, Input::NONE, 5);
    save("a-world-on-the-phone", &world_again, 0);
    press(&mut world_again, 0, PHONE);
    world_again.races.planted.remove(0);
    at(&mut world_again, Course::Planted(2));
    save("lost-ground", &world_again, 0);
    // Every race of the island's own from the air, with its flags.
    for (k, trial) in trials().iter().enumerate() {
        let mut world = World::new(1, Tuning::default());
        (1..SEATS).for_each(|index| world.seats[index] = None);
        holds(&mut world, 0, Input { up: true, ..Input::NONE }, 2);
        to(&mut world, 0, Course::Trial(k as u8));
        let places: Vec<Vec3> = trial.rules.by.iter().copied().chain([trial.start.at, trial.finish]).collect();
        let (low, high) = places.iter().fold((places[0], places[0]), |(low, high), at| (vec3(low.x.min(at.x), low.y.min(at.y), low.z.min(at.z)), vec3(high.x.max(at.x), high.y.max(at.y), high.z.max(at.z))));
        let (middle, wide) = ((low + high) * 0.5, (high - low).length().max(120.0));
        let mut d = DrawList::new();
        world.draw_scene(&Camera3::look(middle + vec3(0.12, 0.62, 0.68) * wide, middle).angle(0.95), 0, &mut d);
        d.end_scene();
        write(&format!("trial-{k:02}"), &d);
    }

    let mut d = DrawList::new();
    let (from, at) = (vec3(-330.0, -140.0, 190.0), vec3(-120.0, -420.0, 40.0));
    world.seats[0] = None;
    world.draw_scene(&Camera3::look(from, at).angle(0.9), 0, &mut d);
    d.end_scene();
    write("from-the-air", &d);
}
