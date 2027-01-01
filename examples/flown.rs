//! Draws a flow as it is run, a runner every few steps of the way:
//! `cargo run -q --release --example flown -- "NAME" EVERY [X,Y,Z X,Y,Z [ANGLE]]`, from the
//! first place to the second, to `out/flown/NAME.png`, and says where each move begins.
//! `RUN=1` is with no sprint, and with no places it only says.

use engine::prelude::*;
use engine::{assets::Assets, rasterize_at};
use parkour::areas::underground;
use parkour::gait::Gait;
use parkour::runner::{Mode, Runner};
use parkour::town::town;
use parkour::{Tuning, World, figure};

#[path = "../tests/explore/mod.rs"]
#[allow(dead_code)]
mod explore;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [name, every, places @ ..] = &args[..] else {
        panic!("NAME EVERY [X,Y,Z X,Y,Z [ANGLE]]");
    };
    let mut moves = Tuning::default().moves;
    if std::env::var_os("RUN").is_some() {
        moves.sprint_speed = moves.run_speed;
    }
    let flow = town().flows.iter().find(|flow| flow.name == name).expect("a flow of that name");
    let flown = explore::flows::fly(town(), &moves, flow);
    println!("{:?}, {:.1} s, presses {:?}, ended {:?}", flow.area, flown.steps as f32 / 60.0, flown.windows, flown.ended);
    if let Some((leg, at)) = flown.ended {
        println!("leg {leg} is {:?}, and begins at {at:?}, off {:?} of its own", flow.legs[leg], at - flow.legs.get(leg.wrapping_sub(1)).map_or(flow.from, |leg| leg.1));
    }
    let mut runner = Runner::new(flow.from, (flow.legs[0].1 - flow.from).ground().angle());
    let mut gait = Gait::new(&runner, town().place());
    let every: usize = every.parse().expect("a number of steps");
    let (mut shown, mut before) = (Vec::new(), String::new());
    for (step, want) in flown.held.iter().enumerate() {
        if step % every == 0 {
            shown.push((runner.clone(), gait.clone()));
        }
        runner.step(town().place(), &moves, *want, &mut Vec::new());
        gait.step(&runner, town().place());
        let mode = format!("{:?}", runner.mode);
        let mode = mode.split([' ', '{']).next().unwrap_or_default().to_string();
        if mode != before {
            let off = runner.pos - flow.area.at().at_height(0.0);
            println!("  {step}: {mode} at {:.0},{:.0},{:.0}, {:.0} a second", off.x, off.y, off.z, runner.vel.ground().length());
            before = mode;
        }
        if matches!(runner.mode, Mode::Down { .. }) {
            println!("  down");
        }
    }
    let place = |text: &String| {
        let numbers: Vec<f32> = text.split(',').map(|n| n.parse().expect("a number")).collect();
        flow.area.at().at_height(0.0) + vec3(numbers[0], numbers[1], numbers[2])
    };
    let [from, at, rest @ ..] = places else { return };
    let (from, at) = (place(from), place(at));
    let angle = rest.first().map_or(0.8, |text| text.parse().expect("an angle"));
    let horizon = Color::hex(0xcf_e0_ea);
    let mut d = DrawList::new();
    let camera = Camera3::look(from, at).angle(angle);
    if from.z < -20.0 {
        underground::light(&mut d, &camera, horizon, underground::depth(from), &parkour::Tuning::default().light);
        underground::draw(&mut d, from, (at - from).ground().normalized());
    } else {
        d.clear(horizon);
        let scene = d.scene(camera).light(parkour::LIGHT).soft().tint(parkour::TINT.0, parkour::TINT.1);
        let scene = scene.sky(Color::hex(0x6f_a8_dc), horizon).shadows(420.0);
        scene.haze(horizon, 500.0, 1500.0);
        parkour::dress::draw_far(&mut d, 0);
    }
    town().draw(&mut d, from, 0);
    for (runner, gait) in &shown {
        figure::draw(&mut d, runner, gait, &parkour::look::FIRST[0], 0);
    }
    d.end_scene();
    let assets = Assets::of::<World>().unwrap_or_else(|errors| panic!("{errors}"));
    std::fs::create_dir_all("out/flown").expect("a folder");
    let path = format!("out/flown/{}.png", name.replace(' ', "_"));
    rasterize_at(&d, assets, (1280, 720), Overlay::Off).write_png(&path, 1).expect("a picture");
    println!("{path}");
}
