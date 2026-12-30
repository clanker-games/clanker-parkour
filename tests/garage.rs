//! The round garage: that its deck is run up and down at a sprint and nothing in it trips or
//! throws anyone, that no one goes over a rim they did not mean to, that the lane round it is
//! kicked along from wall to wall for as long as one likes, and that its land joins the island.

use engine::assets::Assets;
use engine::prelude::*;
use parkour::areas::narrows::CANAL;
use parkour::areas::{Area, LANDS, garage, underground, wet};
use parkour::geom::WALKABLE;
use parkour::runner::{Did, Mode, Runner, Want};
use parkour::shapes::{GARAGE, INNER, OUTER};
use parkour::town::town;
use parkour::{Tuning, World};

/// The middle of the garage on the island.
fn middle() -> Vec3 {
    (Area::Garage.at() + garage::MIDDLE).at_height(0.0)
}

/// How far round the middle a place is, in sides of the deck from where that begins.
fn side_of(at: Vec3) -> f32 {
    let turn = (at - middle()).ground().angle() / std::f32::consts::TAU * GARAGE.sides as f32;
    (turn - GARAGE.first as f32).rem_euclid(GARAGE.sides as f32)
}

fn far_of(at: Vec3) -> f32 {
    (at - middle()).ground().length()
}

/// The way along the deck, up it for a `way` of 1, at `at` for one who is to stay `far` out.
fn round(at: Vec3, far: f32, way: f32) -> Vec2 {
    let out = (at - middle()).ground();
    let along = out.normalized().perpendicular() * way;
    (along + out.normalized() * ((far - out.length()) * 0.12)).normalized()
}

#[test]
fn the_deck_is_run_from_the_street_to_the_roof_and_down_again_with_no_trip() {
    let (place, moves) = (town().place(), Tuning::default().moves);
    let last = GARAGE.turns - 1;
    for far in [48.0, 50.0, 53.0, 56.0, 60.0, 64.0] {
        for way in [1.0, -1.0] {
            let from = if way > 0.0 { GARAGE.on(0, 0.5, far, 0.0) } else { GARAGE.on(last, 47.0, far, 0.0) };
            let mut runner = Runner::new(middle() + from, 0.0);
            runner.heading = round(runner.pos, far, way).angle();
            let end = if way > 0.0 { GARAGE.on(last, 47.0, far, 0.0).z } else { 0.4 };
            let (mut did, mut steps) = (Vec::new(), 0);
            while (runner.pos.z - end) * way < 0.0 {
                let before = runner.pos;
                let want = Want { go: round(runner.pos, far, way), jump: false, drop: false, sprint: true };
                runner.step(place, &moves, want, &mut did);
                steps += 1;
                let said = format!("{far} out, {way}: step {steps} at side {:.1}, {:?}", side_of(runner.pos), runner.pos);
                assert_eq!(runner.mode, Mode::Ground, "{said}");
                // As much as the deck goes up or down, and no more.
                assert!((runner.pos.z - before.z).abs() < 0.35, "{said}, from {before:?}");
                assert!(steps < 40 || runner.vel.length() > moves.sprint_speed * 0.97, "{said}: {}", runner.vel.length());
                assert!(steps < 4000, "{said}");
            }
            assert!(did.is_empty(), "{far} out: {did:?}");
        }
    }
}

#[test]
fn the_deck_has_no_step_and_no_seam_anywhere() {
    let solids = &town().solids;
    for turn in 0..GARAGE.turns {
        for k in 0..GARAGE.sides * 4 {
            let side = k as f32 / 4.0 + 0.13;
            for far in [41.0, 48.0, 55.0, 62.0] {
                let at = middle() + GARAGE.on(turn, side, far, 2.0);
                let hit = solids.floor(at, 4.0).unwrap_or_else(|| panic!("a hole at {at:?}"));
                assert!(hit.normal.z > 0.99 && (at.z - 2.0 - hit.at.z).abs() < 0.12, "turn {turn}, side {side}, {far} out: {hit:?}");
            }
        }
    }
    // The lines painted on it lie on it.
    let paint = Assets::of::<World>().expect("the assets").mesh("paint_bays").expect("a mesh");
    for corner in paint.corners() {
        let at = middle() + vec3(corner.x, corner.y, corner.height);
        let deck = solids.floor(at + vec3(0.0, 0.0, 1.0), 3.0).unwrap_or_else(|| panic!("paint over nothing at {at:?}")).at.z;
        assert!((0.1..0.6).contains(&(at.z - deck)), "paint {} over the deck at {at:?}", at.z - deck);
    }
    // A hand holds an edge at the rims and the end alone, and none across the deck.
    for (_, ledge) in town().ledges.iter() {
        let at = (ledge.a + ledge.b) * 0.5;
        let far = far_of(at);
        if !(46.0..66.0).contains(&far) || at.z < 0.5 || at.z > 96.0 {
            continue;
        }
        let over = town().solids.floor(at + vec3(0.0, 0.0, 0.5), 1.0).is_some_and(|hit| hit.normal.z >= WALKABLE);
        let deck = GARAGE.deck(side_of(at));
        let on = (0..GARAGE.turns).any(|turn| (at.z - deck - GARAGE.rise * turn as f32).abs() < 0.3);
        assert!(!(over && on) || side_of(at) < 0.1 || side_of(at) > 47.9, "a false ledge on the deck at {at:?}, {far} out, side {}", side_of(at));
    }
}

#[test]
fn no_one_runs_over_a_rim_by_mistake() {
    // At every angle at the low walls, on every turn, and nothing pressed. Where the ground is not
    // far down behind one it is gone over, as anywhere.
    let (place, moves) = (town().place(), Tuning::default().moves);
    let (mut held, mut over) = (0, 0);
    for (walls, outward) in [(&INNER[..], -1.0), (&OUTER[..], 1.0)] {
        for &(name, turn, from, to) in walls {
            for side in from + 2..to - 1 {
                for askew in [-0.9, 0.0, 0.9] {
                    let from = middle() + GARAGE.on(turn, side as f32 + 0.5, if outward > 0.0 { 72.0 } else { 62.0 }, 0.0);
                    let way = Vec2::from_angle(GARAGE.way(side as f32 + 0.5).angle() + askew + if outward > 0.0 { 0.0 } else { std::f32::consts::PI });
                    if !place.solids.fits(&parkour::runner::RUNNER.body, from) {
                        continue;
                    }
                    let mut runner = Runner::new(from, way.angle());
                    for _ in 0..90 {
                        runner.step(place, &moves, Want { go: way, jump: false, drop: false, sprint: true }, &mut Vec::new());
                        let (far, level) = (far_of(runner.pos), GARAGE.rise * turn as f32 + GARAGE.deck(side_of(runner.pos)));
                        // Through a gap beside the wall it is no longer the wall's to hold them.
                        let through = !walls.iter().any(|&(_, on, a, b)| on == turn && (a as f32 - 0.3..=b as f32 + 0.3).contains(&side_of(runner.pos)));
                        if through {
                            break;
                        }
                        if far < GARAGE.hole || far > GARAGE.face {
                            over += 1;
                            assert!(runner.pos.z < 0.0 || level < 22.0, "{name}, side {side}, {askew}: over it at {:?}", runner.pos);
                            break;
                        }
                    }
                    held += 1;
                }
            }
        }
    }
    println!("{held} runs at a rim, {over} over a low one");
    assert!(held > 400, "{held}");
}

/// How one gets round the lane with a kick so many steps after feet are on each wall: how many
/// sides of the round they went from the first wall with no foot on the ground, the kicks, and
/// how high. No hands get to the top of either wall: that would be the end of it.
fn kicks(from: f32, way: f32, wait: u32, sprint: bool) -> (f32, u32, f32) {
    let (place, moves) = (town().place(), Tuning::default().moves);
    let lane = (GARAGE.face + GARAGE.wall) / 2.0;
    let mut runner = Runner::new(middle() + (GARAGE.way(from) * lane).at_height(0.0), 0.0);
    runner.heading = round(runner.pos, lane, way).angle();
    let (mut on, mut gone, mut kicked, mut highest, mut air) = (0, 0.0_f32, 0, 0.0_f32, false);
    let mut did = Vec::new();
    for step in 0..60 * 60 {
        let along = round(runner.pos, far_of(runner.pos), way);
        let out = (runner.pos - middle()).ground().normalized();
        let mut want = Want { go: along, jump: step >= 40, drop: false, sprint };
        match runner.mode {
            Mode::Wall { out: off, .. } => {
                on += 1;
                // The stick a little to the wall, and at the kick to the one across.
                want.go = if on >= wait { (along + off * 0.5).normalized() } else { (along - off * 0.2).normalized() };
                want.jump = on >= wait;
            }
            Mode::Air => {
                on = 0;
                // At the wall across from the last one, or at the outer one to begin with. Each kick
                // adds to the speed, and one who is fast has to turn in for the inner wall.
                let fast = runner.vel.ground().length() > 80.0;
                want.go = match runner.ran {
                    Some(last) if fast && last.dot(out) < 0.0 => (along + last * 3.0).normalized(),
                    Some(last) => (along + last * 0.45).normalized(),
                    None => (along + out * 0.6).normalized(),
                };
            }
            Mode::Ground if air => break,
            Mode::Ground => want.go = if step < 40 { along } else { (along + out * 0.6).normalized() },
            mode => panic!("{mode:?} at {:?}, after {kicked} kicks from {from}, way {way}, a kick after {wait}, sprint {sprint}", runner.pos),
        }
        let before = side_of(runner.pos);
        runner.step(place, &moves, want, &mut did);
        air |= did.iter().any(|did| matches!(did, Did::WallRan { up: false }));
        kicked += did.drain(..).filter(|did| *did == Did::Kicked).count() as u32;
        if air {
            let half = GARAGE.sides as f32 / 2.0;
            gone += ((side_of(runner.pos) - before + half).rem_euclid(half * 2.0) - half) * way;
            highest = highest.max(runner.pos.z);
        }
        if gone > GARAGE.sides as f32 * 3.0 {
            break;
        }
    }
    (gone, kicked, highest)
}

#[test]
fn the_lane_round_it_is_kicked_from_wall_to_wall_without_an_end() {
    let sides = GARAGE.sides as f32;
    let (mut goes, mut half, mut thrice) = (0, 0, 0);
    for sprint in [true, false] {
        for way in [1.0, -1.0] {
            for from in [4.0, 13.0, 22.0, 35.0] {
                for wait in [8, 12, 16, 20] {
                    let (gone, kicked, highest) = kicks(from, way, wait, sprint);
                    let said = format!("sprint {sprint}, way {way}, from {from}, a kick after {wait}: {:.2} rounds, {kicked} kicks, {highest:.1} up", gone / sides);
                    assert!(gone > sides * 0.3 && highest < 28.0, "{said}");
                    goes += 1;
                    half += u32::from(gone > sides / 2.0);
                    thrice += u32::from(gone > sides * 3.0);
                }
            }
        }
    }
    println!("{goes} goes, {half} half round or more, {thrice} three times round");
    assert!(half * 20 > goes * 19 && thrice * 10 > goes * 9, "{half} and {thrice} of {goes}");
}

/// One go round the lane by keys, which give the way of the view or 45 degrees off it and nothing
/// between: how many walls it was, up to 40, and whether hands ended it. The view goes round some
/// steps late and is off by a little, and each kick comes some time after feet are on the wall.
fn by_keys(seed: u64, way: f32, sprint: bool) -> (u32, bool) {
    const LATE: usize = 8;
    let (place, moves) = (town().place(), Tuning::default().moves);
    let mut rng = Rng::new(seed);
    let lane = (GARAGE.face + GARAGE.wall) / 2.0;
    let mut runner = Runner::new(middle() + (GARAGE.way(rng.range_f32(0.0, 48.0)) * lane).at_height(0.0), 0.0);
    runner.heading = round(runner.pos, lane, way).angle();
    let outward = (runner.pos - middle()).ground();
    // The side of the next wall: the outer one is the first.
    let mut into = outward.dot(round(runner.pos, lane, way).perpendicular()).signum();
    let (mut views, mut off) = (Vec::new(), 0.0);
    let (first, mut wait) = (rng.range_i32(35, 60), rng.range_i32(10, 26));
    let (mut on, mut walls, mut air, mut did) = (0, 0, false, Vec::new());
    for step in 0..60 * 60 {
        if step % 30 == 0 {
            off = rng.range_f32(-0.12, 0.12);
        }
        let along = round(runner.pos, far_of(runner.pos), way);
        views.push(along.angle() + off);
        let ahead = Vec2::from_angle(views[views.len().saturating_sub(1 + LATE)]);
        let aside = |into: f32| (ahead + ahead.perpendicular() * into).normalized();
        let mut want = Want { go: ahead, jump: false, drop: false, sprint };
        match runner.mode {
            Mode::Ground if air => return (walls, false),
            Mode::Ground if step < first => {}
            Mode::Ground => (want.go, want.jump) = (aside(into), true),
            Mode::Air => (want.go, want.jump, air) = (aside(into), true, true),
            // Up it, and not along it.
            Mode::Wall { side: 0.0, .. } => return (walls, false),
            Mode::Wall { out, .. } => {
                on += 1;
                into = out.dot(along.perpendicular()).signum();
                // The side key a little before the kick, and jump let go of before that.
                want.go = if on >= wait - 2 { aside(into) } else { ahead };
                want.jump = on < wait - 3 || on >= wait;
            }
            _ => return (walls, true),
        }
        did.clear();
        runner.step(place, &moves, want, &mut did);
        if did.contains(&Did::WallRan { up: false }) {
            walls += 1;
            (on, wait) = (0, rng.range_i32(10, 26));
            if walls == 40 {
                break;
            }
        }
    }
    (walls, false)
}

#[test]
fn it_is_gone_round_by_keys_too() {
    for sprint in [true, false] {
        for way in [1.0, -1.0] {
            let goes: Vec<(u32, bool)> = (0..200).map(|seed| by_keys(seed, way, sprint)).collect();
            let share = |least: u32| goes.iter().filter(|go| go.0 >= least).count() * 100 / goes.len();
            let hands = goes.iter().filter(|go| go.1).count();
            println!("sprint {sprint}, way {way}: of 100, {} are on 3 walls or more and {} on 40, and {hands} of all end by the hands", share(3), share(40));
            assert!(hands == 0 && share(3) > 75 && share(40) > 40, "sprint {sprint}, way {way}: {hands}, {}, {}", share(3), share(40));
        }
    }
}

#[test]
fn its_land_joins_the_island_with_no_water_between() {
    let [isle, north, west] = LANDS;
    for k in 1..80 {
        let x = west.x + (west.w + north.w) * k as f32 / 80.0;
        for y in [isle.y - 30.0, isle.y - 0.5, isle.y, isle.y + 0.5, isle.y + 20.0] {
            let at = vec2(x, y);
            assert!(!wet(at), "water at {at:?}");
            // But for the stairs down, which are walled round.
            let stairs = underground::mouths().iter().any(|mouth| mouth.open.contains(at));
            assert!(stairs || town().solids.floor(at.at_height(2.0), 2.5).is_some(), "a gap at {at:?}");
        }
    }
    assert!(wet(vec2(west.x - 5.0, -700.0)) && wet(vec2(200.0, north.y - 5.0)) && wet(vec2(north.x + north.w + 5.0, -700.0)));
    // No water is drawn over land but in the canal, which is dug, and no foam where the two meet.
    for part in town().parts.iter().filter(|part| part.tag.0 == "water" && part.at.z > underground::DEEP) {
        let parkour::town::Form::Block { size } = part.form else { continue };
        let (low, high) = (part.at - size * 0.5, part.at + size * 0.5);
        let over = |land: Rect| low.x.max(land.x) < high.x.min(land.x + land.w) - 0.1 && low.y.max(land.y) < high.y.min(land.y + land.h) - 0.1;
        let canal = low.ground() == vec2(CANAL.x, CANAL.y) && high.ground() == vec2(CANAL.x + CANAL.w, CANAL.y + CANAL.h);
        assert!(!over(north) || canal, "{part:?}");
    }
    let foam = town().dress.iter().filter(|part| matches!(part.form, parkour::town::Form::Solid { name } if name.starts_with("shore")));
    for part in foam {
        let at = part.at.ground();
        assert!((at.y - isle.y).abs() > 3.0 || !(20.0..380.0).contains(&at.x), "foam between the two at {at:?}");
    }
}
