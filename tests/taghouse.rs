//! The tag house: that no one can be cornered on any of its floors, that there is more than one
//! way from each to the next, that nothing holds anyone, that whoever leaps down the shaft lands in
//! water, that a round of tag which begins in it stays in it, and what is seen from in there.

use std::collections::BTreeMap;

use engine::parts::check_gpu;
use engine::prelude::*;
use parkour::phone::Page;
use parkour::areas::taghouse::{self, FLOORS, HALF, MIDDLE, POOL, ROOF, SHAFT, floor_of, level};
use parkour::areas::{Area, in_water};
use parkour::runner::{Did, Mode, Moves, Runner, Want};
use parkour::tag::{Ask, FREE, HELD, Round};
use parkour::town::town;
use parkour::way::{By, net};
use parkour::{LEDGES, PHONE, SEATS, Start, Tuning, View, Welcome, World};

#[allow(dead_code)]
mod explore;
use explore::explore;

/// How near one who is it is passed by no one, a touch and a step more, and how far over or under
/// them is another floor.
const PASSES: f32 = 14.0;
const APART: f32 = 12.0;

/// The spots of the house, where one gets to from each, as [`net`] has it, and by a leap down the
/// shaft from its rim.
struct Spots {
    at: Vec<Vec3>,
    next: Vec<Vec<usize>>,
}

fn spots(by: impl Fn(By) -> bool) -> Spots {
    let all = net().spots(taghouse::inside);
    let own: BTreeMap<u32, usize> = all.iter().enumerate().map(|(k, (number, _))| (*number, k)).collect();
    let at: Vec<Vec3> = all.iter().map(|(_, at)| *at).collect();
    let off = |k: usize| (at[k] - MIDDLE.at_height(-16.0)).length();
    let pool = (0..at.len()).min_by(|a, b| off(*a).total_cmp(&off(*b))).expect("spots");
    let next = (all.iter())
        .map(|(number, at)| {
            let mut next: Vec<usize> = net().next(*number).filter(|(_, how, _)| by(*how)).filter_map(|(to, _, _)| own.get(&to).copied()).collect();
            let off = at.ground() - MIDDLE;
            // The edge of the shaft is a step or two away.
            if off.x.abs() < SHAFT.w / 2.0 + 10.0 && off.y.abs() < SHAFT.h / 2.0 + 10.0 && at.z > 20.0 {
                next.push(pool);
            }
            next
        })
        .collect();
    Spots { at, next }
}

/// The spots from which no way goes to the far end of the house that is not past who stands at `by`.
fn cut_off(spots: &Spots, by: Vec3, into: &[Vec<usize>]) -> Vec<Vec3> {
    let held = |k: usize| (spots.at[k] - by).ground().length() < PASSES && (spots.at[k].z - by.z).abs() < APART;
    let off = |k: usize| (spots.at[k] - by).length();
    let far = (0..spots.at.len()).max_by(|a, b| off(*a).total_cmp(&off(*b))).expect("spots");
    let mut been = vec![false; spots.at.len()];
    let mut open = vec![far];
    been[far] = true;
    while let Some(k) = open.pop() {
        for &from in &into[k] {
            if !been[from] && !held(from) {
                been[from] = true;
                open.push(from);
            }
        }
    }
    (0..spots.at.len()).filter(|k| !been[*k] && !held(*k)).map(|k| spots.at[k]).collect()
}

/// The most spots anyone is cut off in by one who stands anywhere in the house, and where from.
fn worst(by: impl Fn(By) -> bool) -> (usize, Vec3) {
    let spots = spots(by);
    assert!(spots.at.len() > 3000, "{} spots", spots.at.len());
    let mut into = vec![Vec::new(); spots.at.len()];
    for (k, next) in spots.next.iter().enumerate() {
        next.iter().for_each(|to| into[*to].push(k));
    }
    let all = spots.at.iter().step_by(2).map(|at| (cut_off(&spots, *at, &into).len(), *at));
    all.max_by_key(|one| one.0).expect("spots")
}

/// Wherever the one who is it stands, whoever is anywhere else gets away from them to the far end
/// of the house: by hands and by feet from every place, and on foot alone, with no climb and no
/// jump but the one down the shaft, from all but a corner of a square meter or ten.
#[test]
fn no_one_can_be_cornered_on_any_floor() {
    let (count, by) = worst(|_| true);
    assert!(count <= 4, "one at {:?} cuts off {count} spots", by - MIDDLE.at_height(0.0));
    let (count, by) = worst(|by| matches!(by, By::Walk | By::Drop));
    assert!(count <= 16, "on foot one at {:?} cuts off {count} spots", by - MIDDLE.at_height(0.0));
}

/// From every floor there are four ways up at least, two of them on foot, far apart from one
/// another, and as many down beside the shaft.
#[test]
fn there_are_four_ways_from_each_floor_to_the_next() {
    let own = spots(|_| true);
    for floor in 0..FLOORS {
        // Where one first is on the floor over it, who came from under it.
        let top = level(floor + 1);
        let mut ways: Vec<Vec3> = Vec::new();
        for (k, _) in own.at.iter().enumerate().filter(|(_, at)| at.z < top - 1.0 && at.z > top - 50.0) {
            for to in own.next[k].iter().map(|to| own.at[*to]).filter(|to| (to.z - top).abs() < 0.5) {
                if ways.iter().all(|way| (*way - to).length() > 45.0) {
                    ways.push(to);
                }
            }
        }
        // The roof has its stairs alone.
        let least = if floor + 1 == FLOORS { 2 } else { 4 };
        assert!(ways.len() >= least, "{} ways up from floor {}: {ways:?}", ways.len(), floor + 1);
    }
}

fn moves(sprints: bool) -> Moves {
    let mut moves = Tuning::default().moves;
    if !sprints {
        moves.sprint_speed = moves.run_speed;
    }
    moves
}

fn all_of_it(sprints: bool) {
    let half = HALF + vec2(6.0, 6.0);
    let found = explore(town(), &moves(sprints), Start::Taghouse.slot(0).0, MIDDLE, half);
    for mark in town().marks.iter().filter(|mark| mark.area == Area::Taghouse) {
        assert!(found.reached(mark.at), "no one gets to {}", mark.name);
    }
    assert_eq!(found.stuck, [], "held by nothing they can let go of");
    assert_eq!(found.no_way_back(MIDDLE, half), [], "no way back to the start");
}

#[test]
fn all_of_it_is_reached_and_left_again() {
    all_of_it(false);
}

#[test]
#[ignore = "as long as the other again: cargo test --release --test taghouse -- --ignored"]
fn a_sprint_leaves_no_one_stuck_in_it() {
    all_of_it(true);
}

/// Off every side of the shaft on every floor and off the roof, at a run and at a sprint, with a
/// jump and without: in the pool, on another floor or on a bar, and no one ever goes limp who ends
/// in the pool.
#[test]
fn whoever_leaps_down_the_shaft_lands_in_water() {
    let place = town().place();
    let (mut pool, mut all) = (0, 0);
    for floor in 1..=FLOORS {
        for (side, jumps, sprints) in (0..4).flat_map(|side| [(false, false), (true, false), (false, true), (true, true)].map(|(a, b)| (side, a, b))) {
            for aside in -4..=4 {
                let out = Vec2::from_angle(side as f32 * std::f32::consts::FRAC_PI_2);
                let (far, wide) = if side % 2 == 0 { (SHAFT.w / 2.0, SHAFT.h / 2.0) } else { (SHAFT.h / 2.0, SHAFT.w / 2.0) };
                let from = MIDDLE + out * (far + 8.0) + out.perpendicular() * (aside as f32 / 4.0 * (wide - 8.0));
                let from = from.at_height(level(floor));
                if !town().solids.fits(&parkour::runner::RUNNER.body, from) {
                    continue;
                }
                let mut runner = Runner::new(from, (out * -1.0).angle());
                runner.vel = (out * if sprints { -68.0 } else { -50.0 }).at_height(0.0);
                let mut did = Vec::new();
                for step in 0..400 {
                    let off = (runner.pos.ground() - MIDDLE).dot(out);
                    // Drop is held in the air, so that hands take nothing on the way.
                    let air = runner.mode == Mode::Air;
                    // And one steers for the middle, as whoever looks at the water does.
                    let miss = MIDDLE - runner.pos.ground() - runner.vel.ground() * 0.4;
                    let go = if !air { out * -1.0 } else if miss.length() > 4.0 { miss.normalized() } else { Vec2::ZERO };
                    let want = Want { go, jump: jumps && !air && off < far + 3.0 && step < 40, drop: air, sprint: sprints };
                    runner.step(place, &moves(true), want, &mut did);
                    if step > 20 && runner.mode != Mode::Air {
                        break;
                    }
                }
                all += 1;
                if std::env::var_os("P").is_some() { println!("{} side {side} j{jumps} s{sprints} {aside}: {:?} {:?}", floor + 1, runner.pos - MIDDLE.at_height(0.0), runner.mode); }
                if in_water(runner.pos) {
                    pool += 1;
                    assert!(!did.contains(&Did::Fell), "limp in the pool from floor {}, side {side}", floor + 1);
                }
            }
        }
    }
    assert!(pool * 10 >= all * 6, "{pool} of {all} in the pool");
}

const NONE: Input = Input::NONE;
const A: Input = Input { a: true, ..NONE };

fn step(world: &mut World, held: &[(usize, Input)]) {
    let mut inputs: [Input; SEATS] = std::array::from_fn(|seat| if world.seat(seat).is_some() { NONE } else { Input::AWAY });
    for (seat, input) in held {
        inputs[*seat] = *input;
    }
    world.step_players(&inputs, &mut Vec::new());
    world.check_invariants().unwrap();
}

/// `players` friends, whom all see, at a start.
fn is_in(start: Start, players: usize) -> World {
    let mut world = World::new(1, Tuning { start, welcome: Welcome::Never, ..Tuning::default() });
    let inputs: Vec<Input> = (0..SEATS).map(|seat| if seat < players { Input { up: true, ..NONE } } else { Input::AWAY }).collect();
    world.step_players(&inputs, &mut Vec::new());
    world
}

fn press(world: &mut World, seat: usize, input: Input) {
    step(world, &[(seat, input)]);
    step(world, &[]);
}

/// On the phone's page of tag.
fn page(world: &mut World, seat: usize) {
    if world.seat(seat).unwrap().phone.is_none() {
        press(world, seat, NONE.holding(PHONE));
    }
    while world.seat(seat).unwrap().phone.as_ref().expect("a phone").page != Page::Tag {
        press(world, seat, NONE.holding(LEDGES));
    }
}

/// The first seat starts a round by their phone.
fn starts(world: &mut World) {
    page(world, 0);
    press(world, 0, A);
}

fn round(world: &World) -> &Round {
    world.tag.as_ref().expect("a round of tag")
}

fn at(world: &World, seat: usize) -> Vec3 {
    world.seat(seat).unwrap().runner.pos
}

fn put(world: &mut World, seat: usize, at: Vec3) {
    world.seats[seat].as_mut().unwrap().put(at, 0.0);
}

/// Eight on every floor and on the roof, wherever the one who starts it stands: all are put on that
/// floor, in the house and apart.
#[test]
fn a_round_that_begins_in_the_house_puts_all_of_them_in_it() {
    let spots = net().spots(taghouse::inside);
    for floor in 0..=FLOORS {
        let on: Vec<Vec3> = spots.iter().map(|(_, at)| *at).filter(|at| (at.z - level(floor)).abs() < 0.1).collect();
        assert!(on.len() > 400, "{} spots on floor {}", on.len(), floor + 1);
        for from in on.iter().step_by(on.len() / 12) {
            let mut world = is_in(Start::Street, SEATS);
            put(&mut world, 0, *from);
            starts(&mut world);
            assert!(round(&world).inside && round(&world).playing().count() == SEATS);
            for seat in 0..SEATS {
                let own = at(&world, seat);
                assert!(taghouse::inside(own), "seat {seat} at {own:?} for one at {from:?}");
                let apart = (0..seat).map(|other| (at(&world, other) - own).length()).fold(f32::INFINITY, f32::min);
                assert!(apart > 6.0, "seat {seat} is {apart} from another for one at {from:?}");
            }
        }
    }
}

#[test]
fn who_gets_out_of_a_round_in_the_house_is_back_at_the_door_and_so_is_who_joins() {
    let mut world = is_in(Start::Taghouse, 3);
    // The third is at a training place, and is not in it at first.
    world.seats[2].as_mut().unwrap().run = Some(parkour::drill::Run { drill: 0, ..Default::default() });
    starts(&mut world);
    assert!(round(&world).inside && !round(&world).plays(2));
    for (out, door) in [(vec3(-64.0, 130.0, 0.0), 0), (vec3(64.0, -112.0, 0.0), 1), (vec3(0.0, 150.0, 0.0), 0)] {
        put(&mut world, 1, MIDDLE.at_height(0.0) + out);
        step(&mut world, &[]);
        let own = world.seat(1).unwrap();
        assert!((own.runner.pos - taghouse::doors()[door].0).length() < 1.0 && own.flash > 0, "{:?}", own.runner.pos);
        assert!(round(&world).back(1) > 0 && round(&world).plays(1));
    }
    // Off the roof one falls first, as anyone would.
    put(&mut world, 1, (MIDDLE + vec2(0.0, HALF.y + 20.0)).at_height(ROOF));
    step(&mut world, &[]);
    assert!(at(&world, 1).z > ROOF - 10.0);
    (0..200).for_each(|_| step(&mut world, &[]));
    assert!(taghouse::inside(at(&world, 1)), "{:?}", at(&world, 1));
    // One who comes in from the other end of the island is at a door as well.
    world.seats[2].as_mut().unwrap().run = None;
    put(&mut world, 2, Start::Street.slot(2).0);
    page(&mut world, 2);
    press(&mut world, 2, A);
    assert!(round(&world).plays(2) && taghouse::inside(at(&world, 2)), "{:?}", at(&world, 2));
    // Whoever leaves it may go where they like.
    let mut left = world.clone();
    page(&mut left, 2);
    press(&mut left, 2, A);
    press(&mut left, 2, A);
    assert!(!round(&left).plays(2));
    put(&mut left, 2, Start::Street.slot(2).0);
    step(&mut left, &[]);
    assert!(!taghouse::inside(at(&left, 2)));
}

#[test]
fn a_round_that_begins_elsewhere_goes_where_it_likes() {
    let mut world = is_in(Start::Street, 2);
    starts(&mut world);
    assert!(!round(&world).inside);
    put(&mut world, 1, Start::Taghouse.slot(1).0);
    step(&mut world, &[]);
    assert!(taghouse::inside(at(&world, 1)));
    put(&mut world, 1, taghouse::doors()[0].0 + vec3(0.0, 40.0, 0.0));
    step(&mut world, &[]);
    assert!(!taghouse::inside(at(&world, 1)) && round(&world).back(1) == 0);
    // And how far one is is not by floors there.
    assert_eq!(round(&world).floors(level_at(0), level_at(3)), 0);
}

/// A place in the garden's corner on every floor.
fn level_at(floor: usize) -> Vec3 {
    (MIDDLE + vec2(-60.0, -40.0)).at_height(level(floor))
}

/// The one who is it is sent after who is on their own floor before one who is right overhead, and
/// is told of floors where there are any between.
#[test]
fn the_nearest_is_by_floors() {
    let mut world = is_in(Start::Taghouse, 3);
    starts(&mut world);
    world.tag.as_mut().unwrap().it = 0;
    world.tag.as_mut().unwrap().since = FREE;
    put(&mut world, 0, level_at(1));
    put(&mut world, 1, level_at(2));
    put(&mut world, 2, level_at(1) + vec3(0.0, 80.0, 0.0));
    let sought = |world: &World| round(world).sought(0, &world.seats).map(|(player, far, _)| (player.seat, far.round())).unwrap();
    assert_eq!(sought(&world), (2, 80.0));
    put(&mut world, 2, level_at(3));
    assert_eq!(sought(&world), (1, 64.0));
    let texts = |world: &World| {
        let mut d = DrawList::new();
        world.draw_seat(0, &mut d);
        check_gpu::<World>(&d).unwrap();
        format!("{:?}", d.commands())
    };
    assert!(texts(&world).contains("Blue is 1 floor up"), "it is not said");
    put(&mut world, 0, level_at(0));
    assert!(texts(&world).contains("Blue is 2 floors up"));
    world.tag.as_mut().unwrap().since = HELD;
    assert!(texts(&world).contains("This round stays in the tag house"));
}

#[test]
fn a_floor_is_told_by_its_height() {
    for floor in 0..=FLOORS {
        assert_eq!(floor_of(level(floor)), floor);
        assert_eq!(floor_of(level(floor) + 30.0), floor);
    }
    assert_eq!(floor_of(-15.0), 0);
    assert!(in_water(MIDDLE.at_height(-15.8)) && POOL.contains(MIDDLE) && !in_water(MIDDLE.at_height(0.0)));
}

/// From every floor, every way round: what the graphics card can draw, with no more lamps than
/// there is light for, and fewer things than the street has.
#[test]
fn what_is_seen_in_it_can_be_drawn() {
    let count = |world: &World| {
        let mut d = DrawList::new();
        world.draw_seat(0, &mut d);
        check_gpu::<World>(&d).unwrap();
        d.commands().len()
    };
    let street = count(&is_in(Start::Street, 1));
    let mut world = is_in(Start::Taghouse, 1);
    for (floor, view) in (0..=FLOORS).flat_map(|floor| [(floor, View::Behind), (floor, View::Eyes)]) {
        for (x, y) in [(-90.0, 40.0), (50.0, -36.0), (-62.0, 80.0)] {
            put(&mut world, 0, (MIDDLE + vec2(x, y)).at_height(level(floor)));
            for turn in 0..8 {
                let own = world.seats[0].as_mut().unwrap();
                (own.view, own.heading) = (view, turn as f32 * 0.8 - 3.0);
                let things = count(&world);
                assert!(things < street, "{things} things on floor {} and {street} in the street", floor + 1);
            }
        }
    }
    let _ = Ask::Join;
}
