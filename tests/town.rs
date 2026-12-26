//! The town: its files are what the code gives, its ledges are where a wall has
//! them, and every building made to be climbed is climbed.

use engine::prelude::*;
use parkour::Tuning;
use parkour::drill::{COUNT, level};
use parkour::runner::{Mode, Runner, Want};
use parkour::shapes;
use parkour::town::{Building, Form, Kind, Part, Town, buildings, paint, town};

#[test]
fn the_mesh_file_is_what_the_code_gives() {
    let file = include_str!("../assets/town.mesh").replace("\r\n", "\n");
    assert!(file == shapes::text(), "run `cargo run -q --example shapes`");
}

/// Climbs a building's front from the street `along` from its middle: runs at it
/// and presses jump each time it stands or hangs. Gives where it got to.
fn climbs(town: &Town, building: &Building, along: f32) -> f32 {
    let from = building.front(along, 14.0).at_height(3.0);
    let at = town.solids.floor(from, 10.0).expect("a street").at;
    let wall = (building.front(along, 0.0) - building.front(along, 14.0)).normalized();
    let mut runner = Runner::new(at, wall.angle());
    let moves = Tuning::default().moves;
    let mut highest: f32 = 0.0;
    for step in 0..1500 {
        // A press every sixth of a second.
        let want = Want { go: wall, jump: step % 10 == 0, drop: false, sprint: false };
        runner.step(town.place(), &moves, want, &mut Vec::new());
        if runner.mode == Mode::Ground {
            highest = highest.max(runner.pos.z);
            if highest >= building.roof() {
                break;
            }
        }
    }
    highest
}

#[test]
fn every_building_made_to_be_climbed_is_and_a_blank_one_is_not() {
    let town = town();
    for building in &town.buildings {
        let ways: Vec<f32> = (-8..=8).map(|k| climbs(town, building, k as f32 * 3.0)).collect();
        let up = ways.iter().filter(|high| **high >= building.roof()).count();
        println!("{:?} {} floors: {up} of {} ways", building.kind, building.floors, ways.len());
        assert_eq!(up > 0, building.kind.climbs(), "{building:?}: {ways:?}");
    }
}

#[test]
fn buildings_of_any_height_and_turn_are_climbed_alone_on_a_field() {
    let mut rng = Rng::new(3);
    for _ in 0..12 {
        let kind = Kind::ALL[rng.index(5)];
        let floors = rng.range_i32(2, if kind == Kind::Steps { 4 } else { 6 }) as u32;
        let turn = rng.range_f32(-3.1, 3.1);
        let building = Building { kind, at: vec2(0.0, 0.0), turn, floors, paint: paint::BRICK };
        let mut parts = Vec::new();
        building.build(0, &mut parts);
        let ground = Form::Block { size: vec3(400.0, 400.0, 10.0) };
        parts.push(Part::new(ground, vec3(0.0, 0.0, -5.0), 0.0, paint::STONE, ("ground", 0)));
        let town = Town::from_parts(parts, vec![building]);
        let up = (-8..=8).filter(|k| climbs(&town, &building, *k as f32 * 3.0) >= building.roof()).count();
        assert!(up > 0, "{building:?}");
    }
}

#[test]
fn a_town_is_the_same_each_time_it_is_made() {
    let again = Town::whole(buildings(parkour::town::SEED));
    assert_eq!(again.parts, town().parts);
    assert_eq!(again.ledges, town().ledges);
    assert!(town().ledges.len() > 400, "{}", town().ledges.len());
}

#[test]
fn no_two_faces_of_two_colors_are_in_one_plane_and_flicker() {
    // Of the blocks that stand square: their six sides against each other's.
    let square = |part: &&Part| part.tilt == 0.0 && part.turn.abs() < 1e-3 && part.tag.0 != "building";
    let boxes: Vec<(Vec3, Vec3, &Part)> = (town().parts.iter().chain(&town().dress).filter(square))
        .filter_map(|part| match part.form {
            Form::Block { size } => Some((part.at - size * 0.5, part.at + size * 0.5, part)),
            Form::Solid { .. } => None,
        })
        .collect();
    let mut found = Vec::new();
    for (index, (low, high, one)) in boxes.iter().enumerate() {
        for (low2, high2, two) in &boxes[..index] {
            if one.paint == two.paint {
                continue;
            }
            let sides = |v: &Vec3| [v.x, v.y, v.z];
            let (a, b, c, d) = (sides(low), sides(high), sides(low2), sides(high2));
            // How far they are over each other along each way.
            let over: [f32; 3] = std::array::from_fn(|k| b[k].min(d[k]) - a[k].max(c[k]));
            for k in 0..3 {
                let (u, v) = (over[(k + 1) % 3], over[(k + 2) % 3]);
                let seen = |z: f32| k != 2 || z > 0.0;
                let flush = (b[k] - d[k]).abs() < 0.04 && seen(b[k]) || (a[k] - c[k]).abs() < 0.04 && k != 2;
                if flush && over[k] > 0.0 && u > 0.6 && v > 0.6 {
                    found.push((one.tag.0, one.at, one.form, two.tag.0, two.at, two.form));
                }
            }
        }
    }
    assert!(found.is_empty(), "{} pairs: {:?}", found.len(), &found[..found.len().min(20)]);
}

/// A block that is thinner than nothing is not drawn and is still in the way.
#[test]
fn every_block_has_a_size() {
    let places = (0..COUNT).map(|k| &level(k as u8).town).chain([town()]);
    for part in places.flat_map(|town| town.parts.iter().chain(&town.dress)) {
        if let Form::Block { size } = part.form {
            assert!(size.x > 0.0 && size.y > 0.0 && size.z > 0.0, "{:?} at {:?} is {size:?}", part.tag, part.at);
        }
        assert!(part.scale > 0.0, "{:?} at {:?} is {} times its size", part.tag, part.at, part.scale);
    }
}
