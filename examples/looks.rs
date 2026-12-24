//! Draws people side by side in what there is to wear: `cargo run -q --release --example
//! looks` to `out/look/looks-*.png`, the four as they begin, and each choice of each row.

use engine::prelude::*;
use engine::{assets::Assets, rasterize_at};
use parkour::gait::Gait;
use parkour::look::{FIRST, Look, Row};
use parkour::runner::Runner;
use parkour::town::town;
use parkour::{World, figure};

fn main() {
    let mut sheets: Vec<(String, Vec<Look>)> = vec![("four".into(), FIRST.to_vec())];
    for (k, row) in Row::ALL.into_iter().enumerate() {
        let one = |to: usize| {
            let mut look = FIRST[to % 4];
            look.set(row, to);
            // Hair wants to be seen, and a hat's color a hat.
            match row {
                Row::Hair | Row::Dye => look.set(Row::Hat, 0),
                Row::HatColor => look.set(Row::Hat, 1 + to % 5),
                _ => {}
            }
            look
        };
        sheets.push((format!("{k}-{row:?}").to_lowercase(), (0..row.count()).map(one).collect()));
    }
    let assets = Assets::of::<World>().unwrap_or_else(|errors| panic!("{errors}"));
    std::fs::create_dir_all("out/look").expect("a folder");
    let runner = Runner::new(Vec3::ZERO, 0.0);
    let gait = Gait::new(&runner, town().place());
    for (name, looks) in sheets {
        let mut d = DrawList::new();
        d.clear(Color::hex(0xcf_e0_ea));
        let wide = looks.len() as f32 * 5.2;
        let eye = vec3(24.0 + wide * 0.62, 0.0, 12.0);
        d.scene(Camera3::look(eye, vec3(0.0, 0.0, 7.4)).angle(0.62)).light(parkour::LIGHT).soft().tint(parkour::TINT.0, parkour::TINT.1).shadows(60.0);
        d.block(vec3(0.0, 0.0, -1.0), vec3(300.0, 300.0, 2.0), parkour::town::paint::CONCRETE);
        for (k, look) in looks.iter().enumerate() {
            let y = (k as f32 - (looks.len() as f32 - 1.0) / 2.0) * 5.2;
            for (back, turn) in [(0.0, 0.35), (-13.0, 3.5)] {
                let mut there = runner.clone();
                (there.pos, there.heading) = (vec3(back, y, 0.0), turn);
                let mut gait = gait.clone();
                gait.facing = turn;
                figure::draw(&mut d, &there, &gait, look, k, true);
            }
        }
        d.end_scene();
        rasterize_at(&d, assets, (1280, 720), Overlay::Off).write_png(format!("out/look/looks-{name}.png"), 1).expect("a picture");
    }
}
