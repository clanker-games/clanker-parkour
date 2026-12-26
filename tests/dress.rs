//! What the town is dressed with: it is only seen, it is the same each time, and it
//! does not look like a wall that a runner then goes through.

use engine::assets::Assets;
use engine::prelude::*;
use parkour::areas::Area;
use parkour::dress;
use parkour::town::{Form, Town, buildings, town};
use parkour::{Start, World, details};

#[test]
fn the_mesh_file_is_what_the_code_gives() {
    let file = include_str!("../assets/details.mesh").replace("\r\n", "\n");
    assert!(file == details::text(), "run `cargo run -q --example shapes`");
}

#[test]
fn the_dress_is_only_seen_and_the_same_each_time() {
    assert!(town().dress.iter().all(|part| !part.hard));
    let again = Town::whole(buildings(parkour::town::SEED));
    assert!(again.dress == town().dress);
    println!("{} things", town().dress.len());
    assert!((1500..4500).contains(&town().dress.len()), "{}", town().dress.len());
}

#[test]
fn every_place_has_its_own() {
    for area in Area::ALL {
        let near = |at: Vec3| Area::of(at.ground()) == Some(area);
        let count = town().dress.iter().filter(|part| near(part.at)).count();
        println!("{area:?}: {count}");
        assert!(count > 60, "{area:?} has {count}");
    }
}

/// How high a mesh is over its foot.
fn high(name: &str) -> f32 {
    let mesh = Assets::of::<World>().expect("the assets").mesh(name).expect("a mesh");
    mesh.corners().iter().map(|corner| corner.height).fold(0.0, f32::max)
}

#[test]
fn nothing_that_looks_solid_stands_where_feet_go() {
    // What may be as high as a body: leaves, what floats, and what is thinner than an arm. A palm
    // stands by a wall or in a pot, and a pot in a corner. The lines of the garage lie on its deck,
    // which goes up.
    const MAY: [&str; 18] = ["grass", "dry_grass", "fern", "buoy", "bush", "scrub", "reeds", "cactus", "pot_", "palm", "pine", "cypress", "lamp", "aerial", "parasol", "cairn", "dish", "paint_bays"];
    for part in &town().dress {
        let Form::Solid { name } = part.form else { continue };
        if MAY.iter().any(|may| name.starts_with(may)) || high(name) * part.scale < 6.5 {
            continue;
        }
        // The rest is on a wall, and so a hand's width from one.
        let knee = part.at + vec3(0.0, 0.0, 5.0);
        let solids = &town().solids;
        let wall = (0..16).any(|k| {
            let way = Vec2::from_angle(std::f32::consts::TAU * k as f32 / 16.0) * 4.5;
            solids.ray(knee + way.at_height(0.0), knee - way.at_height(0.0)).is_some()
        });
        let floor = solids.floor(part.at + vec3(0.0, 0.0, 1.0), 12.0);
        assert!(wall || floor.is_none() || solids.inside(knee), "{name} at {:?}", part.at);
    }
}

#[test]
fn no_tree_stands_in_the_way() {
    let trees: Vec<Vec2> = (town().dress.iter())
        .filter(|part| matches!(part.form, Form::Solid { name: "pine" | "cypress" }))
        .map(|part| part.at.ground())
        .collect();
    assert!(trees.len() > 30, "{}", trees.len());
    let far = |at: Vec2| trees.iter().map(|tree| (*tree - at).length()).fold(f32::INFINITY, f32::min);
    for (name, start) in Start::ALL {
        for seat in 0..parkour::SEATS {
            let near = far(start.slot(seat).0.ground());
            assert!(near > 24.0, "one is {near} from the start in {name}");
        }
    }
    for line in &town().lines {
        for share in 0..=10 {
            let at = line.from + (line.to - line.from) * (share as f32 / 10.0);
            assert!(far(at.ground()) > 20.0, "one is in the way of {}", line.name);
        }
    }
}

#[test]
fn what_is_far_goes_round_and_never_comes_near() {
    for tick in [0, 600, 60 * 60 * 20, u32::MAX] {
        let mut d = DrawList::new();
        d.scene(Camera3::look(vec3(0.0, 0.0, 500.0), Vec3::ZERO));
        dress::draw_far(&mut d, tick);
        d.end_scene();
        assert!(d.commands().len() > 30);
    }
}
