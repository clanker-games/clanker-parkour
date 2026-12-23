//! What a runner does with a ledge: catches it, goes along it and round corners,
//! climbs, hops, leaps and drops, and what it leaves alone.

use engine::prelude::*;
use parkour::Tuning;
use parkour::geom::Solids;
use parkour::ledge::{Ledges, LinkKind};
use parkour::runner::{Did, Mode, Moves, Place, RUNNER, Runner, Want};

const NORTH: Vec2 = vec2(0.0, -1.0);
const SOUTH: Vec2 = vec2(0.0, 1.0);
const EAST: Vec2 = vec2(1.0, 0.0);

struct Yard {
    solids: Solids,
    ledges: Ledges,
    moves: Moves,
}

impl Yard {
    /// Boxes on a wide ground, each its middle on the ground and its size.
    fn of(boxes: &[(Vec2, Vec3)]) -> Yard {
        let mut solids = Solids::new();
        solids.add_block(vec3(0.0, 0.0, -5.0), vec3(900.0, 900.0, 10.0), 0.0);
        for (at, size) in boxes {
            solids.add_block(at.at_height(size.z / 2.0), *size, 0.0);
        }
        Yard::with(solids)
    }

    fn with(mut solids: Solids) -> Yard {
        solids.finish();
        let ledges = Ledges::find(&solids, &RUNNER);
        Yard { solids, ledges, moves: Tuning::default().moves }
    }

    fn step(&self, runner: &mut Runner, want: Want) -> Vec<Did> {
        let mut did = Vec::new();
        let place = Place { solids: &self.solids, ledges: &self.ledges };
        runner.step(place, &self.moves, want, &mut did);
        assert!(runner.pos.is_finite());
        did
    }

    /// Steps `count` times with the same thing held.
    fn hold(&self, runner: &mut Runner, want: Want, count: u32) -> Vec<Did> {
        (0..count).flat_map(|_| self.step(runner, want)).collect()
    }
}

fn go(way: Vec2) -> Want {
    Want { go: way, ..Want::default() }
}

fn jump(way: Vec2) -> Want {
    Want { go: way, jump: true, drop: false }
}

fn drop_with(way: Vec2) -> Want {
    Want { go: way, jump: false, drop: true }
}

fn stands(at: Vec3, way: Vec2) -> Runner {
    Runner::new(at, way.angle())
}

fn hangs(runner: &Runner) -> bool {
    matches!(runner.mode, Mode::Hang { .. })
}

/// A wall 24 high to the north, its face at y = 0.
fn wall() -> Yard {
    Yard::of(&[(vec2(0.0, -30.0), vec3(200.0, 60.0, 24.0))])
}

/// A runner who hangs from the wall at `x`.
fn on_wall(yard: &Yard, x: f32) -> Runner {
    let mut runner = stands(vec3(x, 5.0, 0.0), NORTH);
    yard.hold(&mut runner, jump(NORTH), 3);
    yard.hold(&mut runner, Want::default(), 60);
    assert!(hangs(&runner), "{runner:?}");
    runner
}

#[test]
fn a_jump_at_a_wall_out_of_reach_catches_its_top_and_a_push_climbs_it() {
    let yard = wall();
    let mut runner = stands(vec3(0.0, 40.0, 0.0), NORTH);
    yard.hold(&mut runner, go(NORTH), 40);
    let did = yard.hold(&mut runner, jump(NORTH), 120);
    assert!(matches!(did[..], [Did::Jumped, Did::Caught { .. }, Did::Climbed { .. }]), "{did:?}");
    assert_eq!((runner.mode, runner.pos.z), (Mode::Ground, 24.0));
    assert!(runner.pos.y < -10.0, "it runs on: {:?}", runner.pos);
}

#[test]
fn one_who_hangs_and_holds_nothing_stays_as_they_are() {
    let yard = wall();
    let mut runner = on_wall(&yard, 0.0);
    assert_eq!(runner.pos.z, 24.0 - RUNNER.reach);
    let before = runner.clone();
    yard.hold(&mut runner, Want::default(), 600);
    assert_eq!(runner, before);
}

#[test]
fn a_catch_does_not_hang_on_where_the_jump_is_pressed() {
    // Every jump at a run from as far as a jump goes, straight at the wall or
    // askew, ends with hands on it.
    let yard = wall();
    for away in 0..25 {
        for askew in [-0.6, -0.3, 0.0, 0.3, 0.6] {
            let way = vec2(askew, -1.0).normalized();
            let mut runner = stands(vec3(0.0, 3.0 + away as f32, 0.0) - (way * 30.0).at_height(0.0), way);
            yard.hold(&mut runner, go(way), 37);
            let mut did = yard.hold(&mut runner, jump(way), 1);
            did.extend(yard.hold(&mut runner, go(way), 50));
            let caught = did.iter().any(|did| matches!(did, Did::Caught { .. }));
            assert!(caught, "from {away} away and {askew} askew: {did:?}");
        }
    }
}

#[test]
fn a_press_a_little_early_or_late_still_jumps() {
    let yard = wall();
    for early in 1..8 {
        let mut runner = stands(vec3(0.0, 60.0, 0.0), NORTH);
        yard.step(&mut runner, jump(Vec2::ZERO));
        let mut air = 1;
        let mut probe = runner.clone();
        while probe.mode == Mode::Air {
            yard.step(&mut probe, Want::default());
            air += 1;
        }
        yard.hold(&mut runner, Want::default(), air - early - 1);
        let mut did = yard.step(&mut runner, jump(Vec2::ZERO));
        did.extend(yard.hold(&mut runner, Want::default(), early + 2));
        assert!(did.contains(&Did::Jumped), "pressed {early} steps early: {did:?}");
    }
    for late in 1..6 {
        let mut runner = stands(vec3(0.0, -8.0, 24.0), SOUTH);
        while runner.mode == Mode::Ground {
            yard.step(&mut runner, go(SOUTH));
        }
        yard.hold(&mut runner, go(SOUTH), late - 1);
        assert_eq!(yard.step(&mut runner, jump(SOUTH)), [Did::Jumped], "pressed {late} steps late");
    }
}

#[test]
fn a_jump_that_clears_an_edge_lands_on_it_and_keeps_its_speed() {
    let yard = Yard::of(&[(vec2(0.0, -50.0), vec3(200.0, 100.0, 7.0))]);
    let mut runner = stands(vec3(0.0, 40.0, 0.0), NORTH);
    yard.hold(&mut runner, go(NORTH), 38);
    let did = yard.hold(&mut runner, jump(NORTH), 45);
    assert!(matches!(did[..], [Did::Jumped, Did::Landed { .. }]), "{did:?}");
    assert_eq!(runner.pos.z, 7.0);
    assert!(runner.vel.length() > 0.98 * yard.moves.run_speed, "{runner:?}");
}

#[test]
fn a_run_off_a_roof_or_away_from_a_wall_catches_nothing() {
    let yard = wall();
    let mut runner = stands(vec3(0.0, -20.0, 24.0), SOUTH);
    let did = yard.hold(&mut runner, go(SOUTH), 90);
    assert!(matches!(did[..], [Did::Landed { .. }]), "{did:?}");
    // A jump up beside the wall, facing along it.
    let mut runner = stands(vec3(0.0, 4.0, 0.0), EAST);
    let did = yard.hold(&mut runner, jump(EAST), 60);
    assert!(matches!(did[..], [Did::Jumped, Did::Landed { .. }]), "{did:?}");
}

#[test]
fn drop_at_an_edge_goes_down_to_hang_and_then_lets_go() {
    let yard = Yard::of(&[(vec2(0.0, -30.0), vec3(200.0, 60.0, 60.0))]);
    let mut runner = stands(vec3(0.0, -2.0, 60.0), SOUTH);
    assert_eq!(yard.step(&mut runner, drop_with(Vec2::ZERO)), [Did::Dropped]);
    yard.hold(&mut runner, Want::default(), 40);
    assert!(hangs(&runner), "{runner:?}");
    let mut did = yard.step(&mut runner, drop_with(Vec2::ZERO));
    did.extend(yard.hold(&mut runner, Want::default(), 80));
    assert!(matches!(did[..], [Did::Dropped, Did::Landed { .. }]), "{did:?}");
    // Away from any edge it is nothing.
    let mut runner = stands(vec3(0.0, -20.0, 60.0), SOUTH);
    assert_eq!(yard.hold(&mut runner, drop_with(Vec2::ZERO), 10), []);
}

/// A tall wall with a shelf at each height.
fn shelves(heights: &[f32]) -> Yard {
    let mut solids = Solids::new();
    solids.add_block(vec3(0.0, 0.0, -5.0), vec3(400.0, 400.0, 10.0), 0.0);
    solids.add_block(vec3(0.0, -30.0, 60.0), vec3(100.0, 60.0, 120.0), 0.0);
    for height in heights {
        solids.add_block(vec3(0.0, 0.8, height - 0.6), vec3(40.0, 1.6, 1.2), 0.0);
    }
    Yard::with(solids)
}

#[test]
fn hops_go_up_shelf_by_shelf_and_taps_of_drop_come_down_the_same_way() {
    let yard = shelves(&[24.0, 33.0, 43.0, 54.0]);
    let mut runner = on_wall(&yard, 0.0);
    let height = |runner: &Runner| runner.pos.z + RUNNER.reach;
    let mut seen = vec![height(&runner)];
    for _ in 0..4 {
        yard.hold(&mut runner, jump(Vec2::ZERO), 5);
        yard.hold(&mut runner, Want::default(), 60);
        seen.push(height(&runner));
    }
    // The fifth hop finds nothing and comes back to the shelf it left.
    assert_eq!(seen, [24.0, 33.0, 43.0, 54.0, 54.0]);
    let mut seen = Vec::new();
    for _ in 0..3 {
        yard.hold(&mut runner, drop_with(Vec2::ZERO), 3);
        yard.hold(&mut runner, Want::default(), 60);
        seen.push(height(&runner));
    }
    assert_eq!(seen, [43.0, 33.0, 24.0]);
    // Held, it falls past them all.
    let mut runner = on_wall(&yard, 0.0);
    yard.hold(&mut runner, jump(Vec2::ZERO), 5);
    yard.hold(&mut runner, Want::default(), 60);
    let did = yard.hold(&mut runner, drop_with(Vec2::ZERO), 90);
    assert!(matches!(did[..], [Did::Dropped, Did::Landed { .. }]), "{did:?}");
}

#[test]
fn a_leap_back_goes_over_an_alley_to_the_other_wall() {
    let yard = Yard::of(&[
        (vec2(0.0, -30.0), vec3(100.0, 60.0, 24.0)),
        (vec2(0.0, 52.0), vec3(100.0, 60.0, 24.0)),
    ]);
    let mut runner = on_wall(&yard, 0.0);
    let mut did = yard.hold(&mut runner, jump(SOUTH), 2);
    did.extend(yard.hold(&mut runner, go(SOUTH), 25));
    // Caught low enough, it is up and over at once.
    assert!(matches!(did[..], [Did::Leapt, Did::Caught { .. } | Did::Climbed { .. }]), "{did:?}");
    let ledge = yard.ledges.get(runner.ledge().unwrap()).unwrap();
    assert!(ledge.out.y < -0.9 && ledge.a.y > 20.0, "the wall it leapt to: {ledge:?}");
}

#[test]
fn a_leap_along_crosses_to_the_next_shelf() {
    let mut solids = Solids::new();
    solids.add_block(vec3(0.0, 0.0, -5.0), vec3(400.0, 400.0, 10.0), 0.0);
    solids.add_block(vec3(0.0, -30.0, 60.0), vec3(200.0, 60.0, 120.0), 0.0);
    for x in [-14.0, 14.0] {
        solids.add_block(vec3(x, 0.8, 23.4), vec3(12.0, 1.6, 1.2), 0.0);
    }
    let yard = Yard::with(solids);
    let mut runner = on_wall(&yard, -10.0);
    // One who faces north has east on the right.
    yard.hold(&mut runner, go(EAST), 60);
    assert!((runner.pos.x - (-8.0 - 1.4)).abs() < 0.01, "stops at the shelf's end: {}", runner.pos.x);
    let from = runner.ledge();
    let mut did = yard.hold(&mut runner, jump(EAST), 2);
    did.extend(yard.hold(&mut runner, go(EAST), 30));
    assert!(matches!(did[..], [Did::Leapt, Did::Caught { .. }]), "{did:?}");
    assert!(runner.ledge() != from && runner.pos.x > 8.0);
}

/// Goes along to the right for `steps`, and gives the most a step moved the body.
fn along(yard: &Yard, runner: &mut Runner, steps: u32) -> f32 {
    let mut most: f32 = 0.0;
    for _ in 0..steps {
        let Mode::Hang { ledge, along, round } = runner.mode else {
            panic!("{runner:?}");
        };
        let (_, out) = parkour::runner::hold(&yard.ledges, ledge, along, round).unwrap();
        let before = runner.pos;
        yard.step(runner, go(-out.perpendicular()));
        most = most.max((runner.pos - before).length());
    }
    most
}

#[test]
fn hands_go_all_the_way_round_a_building_without_a_jerk() {
    // Two wings, so there are corners out and one in.
    let yard = Yard::of(&[
        (vec2(0.0, -30.0), vec3(100.0, 60.0, 24.0)),
        (vec2(-30.0, 10.0), vec3(40.0, 40.0, 24.0)),
    ]);
    let kinds: Vec<LinkKind> =
        yard.ledges.iter().filter(|(_, l)| l.a.z == 24.0).filter_map(|(_, l)| Some(l.at_b?.kind)).collect();
    assert_eq!(kinds.iter().filter(|kind| **kind == LinkKind::Inner).count(), 1, "{kinds:?}");
    assert_eq!(kinds.iter().filter(|kind| **kind == LinkKind::Outer).count(), 5, "{kinds:?}");
    let mut runner = on_wall(&yard, 40.0);
    let start = (runner.pos, runner.ledge());
    let mut visited = vec![runner.ledge()];
    let mut back = None;
    for step in 0..1600 {
        let most = along(&yard, &mut runner, 1);
        assert!(most < yard.moves.along_speed * DT * 1.5, "step {step} moved {most}: {runner:?}");
        if visited.last() != Some(&runner.ledge()) {
            visited.push(runner.ledge());
        }
        if step > 60 && runner.ledge() == start.1 && (runner.pos - start.0).length() < 0.4 {
            back = Some(step);
            break;
        }
    }
    assert!(back.is_some(), "it did not come round: {visited:?}");
    assert_eq!(visited.len(), 7, "{visited:?}");
}

#[test]
fn a_thin_wall_or_a_ledge_behind_it_is_not_reached_through() {
    // A shelf on the far side of a wall that is higher.
    let yard = Yard::of(&[
        (vec2(0.0, -4.0), vec3(200.0, 1.0, 60.0)),
        (vec2(0.0, -30.0), vec3(200.0, 50.0, 24.0)),
    ]);
    let mut runner = stands(vec3(0.0, 0.0, 0.0), NORTH);
    let did = yard.hold(&mut runner, jump(NORTH), 60);
    assert!(matches!(did[..], [Did::Jumped, Did::Landed { .. }]), "{did:?}");
}

#[test]
fn a_climb_needs_room_and_says_no_by_staying() {
    // A slab over the wall, high enough for hands and not for a body.
    let mut solids = Solids::new();
    solids.add_block(vec3(0.0, 0.0, -5.0), vec3(400.0, 400.0, 10.0), 0.0);
    solids.add_block(vec3(0.0, -30.0, 12.0), vec3(100.0, 60.0, 24.0), 0.0);
    solids.add_block(vec3(0.0, -30.0, 35.0), vec3(100.0, 60.0, 6.0), 0.0);
    let yard = Yard::with(solids);
    let mut runner = on_wall(&yard, 0.0);
    yard.hold(&mut runner, go(NORTH), 120);
    assert!(hangs(&runner), "{runner:?}");
}

#[test]
fn friends_share_a_place_on_a_ledge_and_none_moves_another() {
    let yard = wall();
    let alone = on_wall(&yard, 0.0);
    // Four at once in the same place, each climbing at a moment of their own.
    let mut friends: Vec<Runner> = (0..4).map(|_| on_wall(&yard, 0.0)).collect();
    assert!(friends.iter().all(|friend| *friend == alone));
    for step in 0..150 {
        for (index, friend) in friends.iter_mut().enumerate() {
            let up = friend.pos.z == 24.0;
            let want = if step >= index * 20 && !up { go(NORTH) } else { Want::default() };
            yard.step(friend, want);
        }
        for (index, friend) in friends.iter().enumerate() {
            assert!(step >= index * 20 || *friend == alone, "friend {index} was moved at step {step}");
        }
    }
    assert!(friends.iter().all(|friend| friend.pos.z == 24.0));
}
