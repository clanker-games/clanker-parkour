//! Draws a run from beside the runner, as strips of film, or from a place of its
//! own: `cargo run -q --example film -- NAME START "SCRIPT" FROM EVERY [SIDE FAR UP]`
//! to `out/film/NAME.png`. SIDE is degrees round from the way the runner's first
//! heading is, 90 their right, FAR and UP units. START is a start of `tuning.toml` or
//! a place, `X,Y,Z,DEGREES`. `LEDGES=1` marks the ledges.

use engine::prelude::*;
use engine::{assets::Assets, rasterize_at, sheet};
use parkour::marks;
use parkour::town::town;
use parkour::{Start, Tuning, Welcome, World};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [name, start, script, from, every, rest @ ..] = &args[..] else {
        panic!("NAME START SCRIPT FROM EVERY [SIDE FAR UP]");
    };
    let place: Vec<f32> = start.split(',').filter_map(|text| text.parse().ok()).collect();
    let start = Start::ALL.into_iter().find(|(word, _)| word == start).map_or(Start::Home, |(_, start)| start);
    let number = |at: usize, or: f32| rest.get(at).map_or(or, |text| text.parse().expect("a number"));
    let (side, far, up) = (number(0, 90.0), number(1, 36.0), number(2, 10.0));
    let every: usize = every.parse().expect("a number of steps");
    let script = Script::parse_for::<World>(script).unwrap_or_else(|error| panic!("{error:?}"));
    let assets = Assets::of::<World>().unwrap_or_else(|errors| panic!("{errors}"));
    let mut world = World::new(1, Tuning { start, welcome: Welcome::Never, ..Tuning::default() });
    let mut first = start.slot(0).1;
    if let [x, y, z, turn] = place[..] {
        first = turn.to_radians();
        let seat = world.seats[0].as_mut().expect("the first seat");
        seat.runner = parkour::runner::Runner::new(vec3(x, y, z), first);
        seat.gait = parkour::gait::Gait::new(&seat.runner, town().place());
        seat.heading = first;
    }
    let heading = first + side.to_radians();
    let from: usize = from.parse().expect("a frame");
    let mut tiles = Vec::new();
    let mut events = Vec::new();
    for frame in 0..=script.len() as usize {
        if frame > 0 {
            world.step(&script.input_at(frame as u64 - 1), &mut events);
        }
        if frame < from || !(frame - from).is_multiple_of(every) || tiles.len() == 16 {
            continue;
        }
        let body = &world.seat(0).expect("the first seat").runner;
        let at = body.pos + vec3(0.0, 0.0, 9.0);
        let eye = at + (Vec2::from_angle(heading) * far).at_height(up);
        let mut d = DrawList::new();
        world.draw_scene(&Camera3::look(eye, at).angle(0.8), 0, &mut d);
        if std::env::var_os("LEDGES").is_some() {
            marks::draw(&mut d, town(), body.pos, body.ledge());
        }
        d.end_scene();
        tiles.push((frame as u64, rasterize_at(&d, assets, World::CANVAS_SIZE, Overlay::Off)));
    }
    std::fs::create_dir_all("out/film").expect("a folder");
    let path = format!("out/film/{name}.png");
    let wrote = match &tiles[..] {
        [(_, one)] => one.write_png(&path, 2),
        many => sheet::build(many).write_png(&path, 1),
    };
    wrote.expect("a picture");
    println!("{path}");
}
