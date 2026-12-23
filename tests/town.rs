//! The town: its files are what the code gives, its ledges are where a wall has
//! them, and every building made to be climbed is climbed.

use engine::prelude::*;
use parkour::Tuning;
use parkour::runner::{Mode, Runner, Want};
use parkour::shapes;
use parkour::town::{Building, Kind, Town, buildings, paint, town};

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
        let want = Want { go: wall, jump: step % 10 == 0, drop: false };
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
        parts.push(parkour::town::Part {
            form: parkour::town::Form::Block { size: vec3(400.0, 400.0, 10.0) },
            at: vec3(0.0, 0.0, -5.0),
            turn: 0.0,
            paint: paint::STONE,
            tag: ("ground", 0),
        });
        let town = Town::from_parts(parts, vec![building]);
        let up = (-8..=8).filter(|k| climbs(&town, &building, *k as f32 * 3.0) >= building.roof()).count();
        assert!(up > 0, "{building:?}");
    }
}

#[test]
fn a_town_is_the_same_each_time_it_is_made() {
    let again = Town::of(buildings(parkour::town::SEED));
    assert_eq!(again.parts, town().parts);
    assert_eq!(again.ledges, town().ledges);
    assert!(town().ledges.len() > 400, "{}", town().ledges.len());
}
