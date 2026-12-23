//! The game: its assets folder is its asset list, and the world clears the
//! canvas with the tuning's color on every frame.

use std::path::Path;

use engine::assets::check_folder;
use engine::parts::check_gpu;
use engine::prelude::*;
use parkour::{Tuning, World};

#[test]
fn the_assets_folder_is_the_asset_list_and_it_loads() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    if let Err(problems) = check_folder(&folder, World::ASSETS) {
        panic!("assets:\n{problems}");
    }
}

#[test]
fn the_world_clears_the_canvas_with_the_tuning_s_color() {
    let tuning = Tuning::default();
    let bg = tuning.bg_color;
    let script = Script::parse_inline("right:30 a:30").expect("a valid inline script");
    let run = Run::<World>::new(1, tuning, script);
    let mut runner = run.runner();
    runner.run_to(run.end());
    let world = runner.into_state();

    let mut list = DrawList::new();
    world.draw(&mut list);
    let ops: Vec<&Op> = list.commands().iter().map(|command| &command.op).collect();
    assert_eq!(ops, [&Op::Clear { color: bg }]);

    let frame = render(&world, Overlay::Off);
    for y in 0..CANVAS_H {
        for x in 0..CANVAS_W {
            assert_eq!(frame.pixel(x, y), bg, "pixel {x},{y}");
        }
    }
}

/// A game in 3D is drawn by the GPU in its window. Once the game has scenes,
/// give the script what brings each kind of screen up.
#[test]
fn every_frame_with_a_scene_is_drawn_on_the_gpu() {
    let script = Script::parse_inline("wait:30 right:30 a:30 start:30").expect("a valid script");
    let run = Run::<World>::new(1, Tuning::default(), script);
    let mut runner = run.runner();
    for frame in 0..=run.end() {
        runner.run_to(frame);
        let mut list = DrawList::new();
        runner.state().draw(&mut list);
        if let Err(why) = check_gpu::<World>(&list) {
            panic!("frame {frame}: {why}");
        }
    }
}
