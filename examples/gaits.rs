//! Draws the two ways to run side by side, and says what tells them apart in numbers:
//! `cargo run -q --release --example gaits` to `out/gaits/`, a sheet for a walk, a run and a
//! sprint in each style, a cycle in eight, from the side, from before and from behind. `-- clip`
//! writes both as they run off, run and sprint to `out/gaits/clip/`, sixty pictures a second:
//! `ffmpeg -framerate 60 -i out/gaits/clip/%04d.png out/gaits/clip.mp4`.

use std::collections::BTreeMap;

use engine::prelude::*;
use engine::{Framebuffer, Image, assets::Assets, rasterize_at};
use parkour::World;
use parkour::figure::{self, Joints};
use parkour::gait::Gait;
use parkour::geom::{Solids, unit};
use parkour::ledge::Ledges;
use parkour::look::{FIRST, RUNS};
use parkour::pose::{self, Frame, Style};
use parkour::runner::{Place, RUNNER, Runner};

const STYLES: [Style; 2] = [Style::Athletic, Style::Light];
/// From behind as a player sees it, from the side and from before, in degrees.
const SIDES: [f32; 3] = [180.0, 90.0, 0.0];

/// Each step of one who runs on over a level floor at the speed that `speed` has for it.
fn goes(style: Style, steps: usize, speed: impl Fn(usize) -> f32) -> Vec<(Runner, Gait)> {
    let mut solids = Solids::new();
    solids.add_block(vec3(1000.0, 0.0, -5.0), vec3(4000.0, 200.0, 10.0), 0.0);
    solids.finish();
    let ledges = Ledges::find(&solids, &RUNNER);
    let place = Place { solids: &solids, ledges: &ledges, wet: |_| false };
    let mut runner = Runner::new(Vec3::ZERO, 0.0);
    let mut gait = Gait::new(&runner, place);
    gait.style = style;
    (0..steps)
        .map(|step| {
            runner.vel = vec3(speed(step), 0.0, 0.0);
            runner.pos = runner.pos + runner.vel * DT;
            gait.step(&runner, place);
            (runner.clone(), gait.clone())
        })
        .collect()
}

fn tile(assets: &Assets, (runner, gait): &(Runner, Gait), who: usize, side: f32, size: (u32, u32)) -> Framebuffer {
    let mut d = DrawList::new();
    d.clear(Color::hex(0xcf_e0_ea));
    let at = runner.pos + vec3(0.0, 0.0, 7.0);
    let eye = at + (Vec2::from_angle(side.to_radians()) * 60.0).at_height(8.0);
    d.scene(Camera3::look(eye, at).height(17.8)).light(parkour::LIGHT).soft().tint(parkour::TINT.0, parkour::TINT.1).shadows(60.0);
    d.block(runner.pos + vec3(0.0, 0.0, -1.0), vec3(300.0, 300.0, 2.0), parkour::town::paint::CONCRETE);
    // Lines a meter apart over the way, by which one sees whether a foot slides.
    for k in -12..=12 {
        let x = ((runner.pos.x / 8.0).floor() + k as f32) * 8.0;
        d.block(vec3(x, 0.0, 0.0), vec3(0.4, 60.0, 0.04), parkour::town::paint::WHITE).no_shadow();
    }
    figure::draw(&mut d, runner, gait, &FIRST[who], 0, true);
    d.end_scene();
    rasterize_at(&d, assets, size, Overlay::Off)
}

/// The least and the most of what a viewer sees of a run, over some steps.
fn numbers(all: &[(Runner, Gait)]) -> BTreeMap<&'static str, (f32, f32)> {
    let mut range = BTreeMap::new();
    let turn = |right: Vec3| vec2(right.y, -right.x).angle().to_degrees();
    let bent = |a: Vec3, joint: Vec3, b: Vec3| {
        let (a, b) = (unit(a - joint), unit(b - joint));
        180.0 - 2.0 * vec2((a + b).length(), (a - b).length()).angle().to_degrees()
    };
    for (_, gait) in all {
        let j = Joints::of(&gait.shown, &Frame::level(Vec3::ZERO, 0.0));
        for (what, x) in [
            ("foot, out from the middle", j.ankles[1].y),
            ("hand, out from the middle", j.wrists[1].y),
            ("hand, up", j.wrists[1].z),
            ("elbow, out from the shoulder", j.elbows[1].y - j.shoulders[1].y),
            ("elbow, bent", bent(j.shoulders[1], j.elbows[1], j.wrists[1])),
            ("knee, up", j.knees[1].z),
            ("hips, turned", turn(j.hip_right)),
            ("hips, tilted", vec2(j.hip_right.y, j.hip_right.z).angle().to_degrees()),
            ("hips, aside", j.hips.y),
            ("hips, up", j.hips.z),
            ("shoulders, turned", turn(j.chest_right)),
        ] {
            let (least, most) = range.entry(what).or_insert((x, x));
            (*least, *most) = (least.min(x), most.max(x));
        }
    }
    range
}

fn sheets(assets: &Assets) {
    const TILE: (u32, u32) = (200, 260);
    for (name, speed) in [("walk", 14.0), ("run", 50.0), ("sprint", 68.0)] {
        let long = pose::stride(speed) / speed * 60.0;
        let [athletic, light] = STYLES.map(|style| {
            let all = goes(style, 400, |step| speed * (step as f32 / 60.0).min(1.0));
            let from = (200..).find(|&k| all[k].1.phase < all[k - 1].1.phase).expect("a cycle begins");
            let mut image = Image::new(TILE.0 * 8, TILE.1 * 3, Color::WHITE);
            for (row, side) in SIDES.into_iter().enumerate() {
                for k in 0..8 {
                    let seen = &all[from + (long * k as f32 / 8.0).round() as usize];
                    image.paste(TILE.0 * k, TILE.1 * row as u32, &tile(assets, seen, 0, side, TILE));
                }
            }
            let path = format!("out/gaits/{}-{name}.png", RUNS[style as usize].to_lowercase());
            image.write_png(&path, 1).expect("a picture");
            println!("{path}");
            numbers(&all[200..320])
        });
        println!("{name:32} {:>16} {:>16}", RUNS[0], RUNS[1]);
        for (what, (a, b)) in athletic {
            let (c, d) = light[what];
            println!("  {what:30} {a:7.2} to {b:6.2} {c:6.2} to {d:6.2}");
        }
    }
}

fn clip(assets: &Assets) {
    const TILE: (u32, u32) = (320, 340);
    std::fs::create_dir_all("out/gaits/clip").expect("a folder");
    // Off from standing, at a run, up to a sprint, and to a stand again, as the game has it.
    let speed = |step: usize| {
        let at = step as f32 * DT;
        match at {
            _ if at < 0.3 => 0.0,
            _ if at < 2.5 => ((at - 0.3) * 220.0).min(50.0),
            _ if at < 5.0 => (50.0 + (at - 2.5) * 60.0).min(68.0),
            _ => (68.0 - (at - 5.0) * 420.0).max(0.0),
        }
    };
    let runs = STYLES.map(|style| goes(style, 336, speed));
    for step in 0..336 {
        let mut image = Image::new(TILE.0 * 3, TILE.1 * 2, Color::WHITE);
        for (row, run) in runs.iter().enumerate() {
            for (column, side) in SIDES.into_iter().enumerate() {
                image.paste(TILE.0 * column as u32, TILE.1 * row as u32, &tile(assets, &run[step], 0, side, TILE));
            }
        }
        image.write_png(format!("out/gaits/clip/{step:04}.png"), 1).expect("a picture");
    }
}

fn main() {
    let assets = Assets::of::<World>().unwrap_or_else(|errors| panic!("{errors}"));
    std::fs::create_dir_all("out/gaits").expect("a folder");
    if std::env::args().nth(1).as_deref() == Some("clip") { clip(assets) } else { sheets(assets) }
}
