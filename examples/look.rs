//! Draws the island from any place, with no game on it:
//! `cargo run -q --release --example look -- NAME X,Y,Z X,Y,Z [ANGLE]`, from the first
//! place to the second, to `out/look/NAME.png`. `all` for the places is the whole
//! island from the air, and an area's name is that area. `LEDGES=1` marks the ledges
//! near what is looked at, and `WHO="X,Y,Z,TOWARD ..."` has friends stand under those
//! places, each turned by so many degrees.

use engine::prelude::*;
use engine::{assets::Assets, rasterize_at};
use parkour::areas::{Area, taghouse, underground};
use parkour::gait::Gait;
use parkour::town::town;
use parkour::runner::Runner;
use parkour::{Start, World, figure, marks};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [name, places @ ..] = &args[..] else {
        panic!("NAME X,Y,Z X,Y,Z [ANGLE]");
    };
    let place = |text: &str| {
        let numbers: Vec<f32> = text.split(',').map(|n| n.parse().expect("a number")).collect();
        vec3(numbers[0], numbers[1], numbers[2])
    };
    let from_above = |area: Area| (area.at().at_height(0.0) + vec3(-150.0, 330.0, 300.0), area.at().at_height(20.0));
    let ((from, at), angle) = match places {
        [one] if one == "all" => ((vec3(-190.0, 1010.0, 830.0), vec3(10.0, 95.0, 0.0)), 0.9),
        [one] => {
            let start = Start::ALL.into_iter().find(|(name, _)| name == one).expect("an area").1;
            (from_above(start.area().expect("an area")), 0.75)
        }
        [from, at] => ((place(from), place(at)), 0.9),
        [from, at, angle] => ((place(from), place(at)), angle.parse().expect("an angle")),
        _ => panic!("too many places"),
    };
    let far = (from - at).length() > 600.0;
    let horizon = Color::hex(0xcf_e0_ea);
    let mut d = DrawList::new();
    if from.z < -20.0 || taghouse::within_it(from) > 0.0 {
        // Down in the underground or in the tag house, by its own light.
        let camera = Camera3::look(from, at).angle(angle);
        underground::light(&mut d, &camera, horizon, underground::depth(from), &parkour::Tuning::default().light);
        town().draw(&mut d, from, 0);
        underground::draw(&mut d, from, (at - from).ground().normalized());
        taghouse::draw(&mut d, from);
        d.end_scene();
        return save(&d, name);
    }
    d.clear(horizon);
    let scene = d.scene(Camera3::look(from, at).angle(angle)).light(parkour::LIGHT).soft().tint(parkour::TINT.0, parkour::TINT.1);
    let scene = scene.sky(Color::hex(0x6f_a8_dc), horizon).shadows(if far { 1000.0 } else { 420.0 });
    if !far {
        scene.haze(horizon, 500.0, 1500.0);
    }
    let tick = std::env::var("TICK").map_or(0, |tick| tick.parse().expect("a step"));
    town().draw(&mut d, if far { at } else { from }, tick);
    parkour::dress::draw_far(&mut d, tick);
    parkour::home::draw(&mut d, from, tick);
    for (seat, one) in std::env::var("WHO").unwrap_or_default().split_whitespace().enumerate() {
        let at = place(one);
        let toward: f32 = one.split(',').nth(3).expect("a way to face").parse().expect("degrees");
        let floor = town().solids.floor(at, 60.0).expect("a floor under them").at;
        let runner = Runner::new(floor, toward.to_radians());
        figure::draw(&mut d, &runner, &Gait::new(&runner, town().place()), &parkour::look::FIRST[seat % 4], seat % 4);
    }
    if std::env::var_os("LEDGES").is_some() {
        marks::draw(&mut d, town(), at, None);
    }
    d.end_scene();
    save(&d, name);
}

fn save(d: &DrawList, name: &str) {
    let assets = Assets::of::<World>().unwrap_or_else(|errors| panic!("{errors}"));
    std::fs::create_dir_all("out/look").expect("a folder");
    let path = format!("out/look/{name}.png");
    rasterize_at(d, assets, (1280, 720), Overlay::Off).write_png(&path, 1).expect("a picture");
    println!("{path}");
}
