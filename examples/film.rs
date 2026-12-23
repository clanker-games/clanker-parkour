//! Draws a run from beside the runner, as strips of film, or from a place of its
//! own: `cargo run -q --example film -- NAME START "SCRIPT" FROM EVERY [SIDE FAR UP]`
//! to `out/film/NAME.png`. SIDE is degrees round from the way the runner's first
//! heading is, 90 their right, FAR and UP units. `LEDGES=1` marks the ledges.

use engine::prelude::*;
use engine::{assets::Assets, rasterize_at, sheet};
use parkour::marks;
use parkour::town::town;
use parkour::{Start, Tuning, World};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [name, start, script, from, every, rest @ ..] = &args[..] else {
        panic!("NAME START SCRIPT FROM EVERY [SIDE FAR UP]");
    };
    let start = [
        ("street", Start::Street),
        ("wall", Start::Wall),
        ("roof", Start::Roof),
        ("tower", Start::Tower),
        ("bridge", Start::Bridge),
    ]
    .into_iter()
    .find(|(word, _)| word == start)
    .expect("a start")
    .1;
    let number = |at: usize, or: f32| rest.get(at).map_or(or, |text| text.parse().expect("a number"));
    let (side, far, up) = (number(0, 90.0), number(1, 36.0), number(2, 10.0));
    let every: usize = every.parse().expect("a number of steps");
    let script = Script::parse_for::<World>(script).unwrap_or_else(|error| panic!("{error:?}"));
    let run = Run::<World>::new(1, Tuning { start, ..Tuning::default() }, script);
    let assets = Assets::of::<World>().unwrap_or_else(|errors| panic!("{errors}"));
    let mut runner = run.runner();
    let heading = start.slot(0).1 + side.to_radians();
    let mut tiles = Vec::new();
    for frame in (from.parse::<u64>().expect("a frame")..=run.end()).step_by(every).take(16) {
        runner.run_to(frame);
        let world = runner.state();
        let body = &world.seat(0).expect("the first seat").runner;
        let at = body.pos + vec3(0.0, 0.0, 9.0);
        let eye = at + (Vec2::from_angle(heading) * far).at_height(up);
        let mut d = DrawList::new();
        world.draw_scene(&Camera3::look(eye, at).angle(0.8), 0, &mut d);
        if std::env::var_os("LEDGES").is_some() {
            marks::draw(&mut d, town(), body.pos, body.ledge());
        }
        d.end_scene();
        tiles.push((frame, rasterize_at(&d, assets, World::CANVAS_SIZE, Overlay::Off)));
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
