//! Ledges are found from the shape of things: which edges are, which are not,
//! where they end and what they go on to.

use engine::prelude::*;
use parkour::geom::Solids;
use parkour::ledge::{DEEPEST, Ledge, Ledges, LinkKind};
use parkour::runner::RUNNER;
use parkour::shapes::{BEDS, BOULDERS, PALE};
use parkour::town::{Form, Part, Town, paint};

/// The ground, a block 400 units a side with its top at 0.
fn ground() -> Solids {
    let mut solids = Solids::new();
    solids.add_block(vec3(0.0, 0.0, -5.0), vec3(400.0, 400.0, 10.0), 0.0);
    solids
}

fn found(mut solids: Solids) -> Vec<Ledge> {
    solids.finish();
    let ledges = Ledges::find(&solids, &RUNNER);
    // The ground's own edge is one: it is a drop too.
    ledges.iter().map(|(_, ledge)| *ledge).filter(|ledge| ledge.a.z > 0.5).collect()
}

fn lengths(ledges: &[Ledge]) -> Vec<f32> {
    let mut lengths: Vec<f32> = ledges.iter().map(|ledge| (ledge.length * 10.0).round() / 10.0).collect();
    lengths.sort_by(f32::total_cmp);
    lengths
}

#[test]
fn a_box_has_its_four_top_edges_linked_all_the_way_round() {
    for turn in [0.0, 0.3, 1.0, 2.5] {
        let mut solids = ground();
        solids.add_block(vec3(10.0, 20.0, 20.0), vec3(60.0, 40.0, 40.0), turn);
        let ledges = found(solids);
        assert_eq!(lengths(&ledges), [40.0, 40.0, 60.0, 60.0], "turned {turn}");
        for ledge in &ledges {
            assert!(ledge.hang && ledge.stand && ledge.a.z == 40.0 && ledge.depth == 8.0, "{ledge:?}");
            assert!((ledge.drop - 40.0).abs() < 0.01, "{ledge:?}");
            // Out is away from the box, and `b` is on the right of one who faces it.
            let middle = (ledge.a + ledge.b) * 0.5;
            assert!((middle.ground() - vec2(10.0, 20.0)).dot(ledge.out) > 0.0);
            assert!((ledge.b - ledge.a).ground().dot(ledge.along()) > 0.0);
            for link in [ledge.at_a, ledge.at_b] {
                assert_eq!(link.map(|link| link.kind), Some(LinkKind::Outer), "{ledge:?}");
            }
        }
    }
}

#[test]
fn a_step_a_buried_box_and_a_flush_seam_have_none() {
    // Lower than half a meter.
    let mut solids = ground();
    solids.add_block(vec3(0.0, 0.0, 1.5), vec3(40.0, 40.0, 3.0), 0.0);
    assert_eq!(found(solids), []);
    // Wholly inside a bigger one, which has its own four.
    let mut solids = ground();
    solids.add_block(vec3(0.0, 0.0, 20.0), vec3(60.0, 60.0, 40.0), 0.0);
    solids.add_block(vec3(5.0, 0.0, 10.0), vec3(20.0, 20.0, 20.0), 0.4);
    assert_eq!(lengths(&found(solids)), [60.0; 4]);
    // Two side by side at one height are one top: their long edges are joined and
    // the seam is no ledge.
    let mut solids = ground();
    solids.add_block(vec3(-20.0, 0.0, 20.0), vec3(40.0, 30.0, 40.0), 0.0);
    solids.add_block(vec3(20.0, 0.0, 20.0), vec3(40.0, 30.0, 40.0), 0.0);
    assert_eq!(lengths(&found(solids)), [30.0, 30.0, 80.0, 80.0]);
}

#[test]
fn an_edge_under_a_flush_wall_is_cut_where_the_wall_stands() {
    // A narrower box on the front of a wide one, its face in line with the face
    // under it.
    let mut solids = ground();
    solids.add_block(vec3(0.0, 0.0, 20.0), vec3(100.0, 40.0, 40.0), 0.0);
    solids.add_block(vec3(0.0, 10.0, 60.0), vec3(30.0, 20.0, 40.0), 0.0);
    let ledges = found(solids);
    let front: Vec<&Ledge> = ledges.iter().filter(|l| l.a.z == 40.0 && l.out.y > 0.9).collect();
    assert_eq!(front.len(), 2, "{ledges:#?}");
    for ledge in front {
        assert!((ledge.length - 35.0).abs() < 0.2, "{ledge:?}");
        // At the wall's end the ledge stops: nothing to go on to.
        assert!(ledge.at_a.is_none() != ledge.at_b.is_none(), "{ledge:?}");
    }
}

#[test]
fn two_wings_meet_in_an_inner_corner() {
    let mut solids = ground();
    solids.add_block(vec3(0.0, 0.0, 20.0), vec3(100.0, 40.0, 40.0), 0.0);
    solids.add_block(vec3(-30.0, 50.0, 20.0), vec3(40.0, 60.0, 40.0), 0.0);
    let ledges = found(solids);
    let inner: Vec<&Ledge> = (ledges.iter())
        .filter(|l| [l.at_a, l.at_b].into_iter().flatten().any(|link| link.kind == LinkKind::Inner))
        .collect();
    assert_eq!(inner.len(), 2, "{ledges:#?}");
    let trims = inner.iter().flat_map(|l| [l.at_a, l.at_b]).flatten().map(|link| link.trim);
    let most = trims.fold(0.0, f32::max);
    assert!((most - RUNNER.out).abs() < 0.01, "a square corner trims what the body is out: {most}");
}

#[test]
fn a_sill_is_held_and_not_stood_on_and_a_pane_is_nothing() {
    let mut solids = ground();
    solids.add_block(vec3(0.0, 0.0, 40.0), vec3(100.0, 40.0, 80.0), 0.0);
    solids.add_block(vec3(0.0, 20.8, 30.0), vec3(10.0, 1.6, 1.0), 0.0);
    solids.add_block(vec3(30.0, 20.1, 30.0), vec3(10.0, 0.2, 14.0), 0.0);
    let ledges = found(solids);
    let sills: Vec<&Ledge> = ledges.iter().filter(|l| l.a.z < 79.0).collect();
    assert_eq!(sills.len(), 1, "{sills:#?}");
    assert!(sills[0].hang && !sills[0].stand && (sills[0].length - 10.0).abs() < 0.1);
}

#[test]
fn a_beam_close_over_an_edge_takes_it_and_one_higher_only_the_room_to_stand() {
    let over = |gap: f32| {
        let mut solids = ground();
        solids.add_block(vec3(0.0, 0.0, 20.0), vec3(60.0, 60.0, 40.0), 0.0);
        solids.add_block(vec3(0.0, 0.0, 40.0 + gap + 5.0), vec3(80.0, 80.0, 10.0), 0.0);
        found(solids).into_iter().filter(|l| l.a.z == 40.0).collect::<Vec<_>>()
    };
    assert_eq!(over(1.0), []);
    let low = over(8.0);
    assert!(low.len() == 4 && low.iter().all(|l| l.hang && !l.stand), "{low:#?}");
    assert!(over(20.0).iter().all(|l| l.hang && l.stand));
}

#[test]
fn a_gap_too_narrow_for_a_body_is_not_hung_in() {
    let mut solids = ground();
    solids.add_block(vec3(0.0, -23.0, 20.0), vec3(60.0, 40.0, 40.0), 0.0);
    solids.add_block(vec3(0.0, 0.0, 40.0), vec3(60.0, 0.1, 80.0), 0.0);
    let ledges = found(solids);
    let shut = ledges.iter().find(|l| l.a.z == 40.0 && l.out.y > 0.9).expect("hands still get there");
    assert!(!shut.hang && shut.stand, "{shut:?}");
}

#[test]
fn winding_does_not_matter_and_neither_does_the_order_of_corners() {
    // A house with a pitched roof, its triangles wound either way at random.
    let corners = [
        vec3(-20.0, -15.0, 0.0), vec3(20.0, -15.0, 0.0), vec3(20.0, 15.0, 0.0), vec3(-20.0, 15.0, 0.0),
        vec3(-20.0, -15.0, 30.0), vec3(20.0, -15.0, 30.0), vec3(20.0, 15.0, 30.0), vec3(-20.0, 15.0, 30.0),
        vec3(-20.0, 0.0, 38.0), vec3(20.0, 0.0, 38.0),
    ];
    let faces = [
        [0, 1, 2], [0, 2, 3], [0, 1, 5], [0, 5, 4], [3, 2, 6], [3, 6, 7],
        [0, 3, 7], [0, 7, 4], [1, 2, 6], [1, 6, 5], [4, 7, 8], [5, 6, 9],
        [4, 5, 9], [4, 9, 8], [7, 6, 9], [7, 9, 8],
    ];
    let mut rng = Rng::new(5);
    let mut seen = Vec::new();
    for _ in 0..8 {
        let mut solids = ground();
        let mixed = faces.map(|mut face| {
            face.rotate_left(rng.index(3));
            if rng.chance(0.5) {
                face.swap(0, 1);
            }
            face
        });
        let piece = solids.add(&corners, &mixed);
        assert!(solids.is_closed(piece));
        for tri in solids.tris().iter().filter(|tri| tri.piece == piece) {
            let middle = (tri.at[0] + tri.at[1] + tri.at[2]) * (1.0 / 3.0);
            assert!((middle - vec3(0.0, 0.0, 17.0)).dot(tri.normal) > 0.0, "{tri:?} faces in");
        }
        seen.push(lengths(&found(solids)));
    }
    // Two eaves, four slopes of the gables, and no ridge.
    assert_eq!(seen[0], [17.0, 17.0, 17.0, 17.0, 40.0, 40.0]);
    assert!(seen.iter().all(|other| *other == seen[0]), "{seen:?}");
}

#[test]
fn a_round_tower_is_one_ring() {
    let mut solids = ground();
    let sides = 16;
    let mut corners = vec![vec3(0.0, 0.0, 0.0), vec3(0.0, 0.0, 50.0)];
    for k in 0..sides {
        let at = Vec2::from_angle(std::f32::consts::TAU * k as f32 / sides as f32) * 20.0;
        corners.extend([at.at_height(0.0), at.at_height(50.0)]);
    }
    let mut faces = Vec::new();
    for k in 0..sides {
        let (a, b) = (2 + 2 * k, 2 + 2 * ((k + 1) % sides));
        faces.extend([[0, a, b], [1, a + 1, b + 1], [a, b, b + 1], [a, b + 1, a + 1]]);
    }
    solids.add(&corners, &faces);
    solids.finish();
    let ledges = Ledges::find(&solids, &RUNNER);
    let start = ledges.iter().find(|(_, l)| l.a.z == 50.0).expect("a ring").0;
    let mut at = start;
    for _ in 0..sides {
        let ledge = ledges.get(at).unwrap();
        assert!(ledge.hang && ledge.stand);
        at = ledge.at_b.expect("it goes on").to;
    }
    assert_eq!(at, start, "once round comes back");
}

#[test]
fn a_ledge_over_nothing_has_the_deepest_drop_and_finding_is_the_same_twice() {
    let make = || {
        let mut solids = Solids::new();
        solids.add_block(vec3(0.0, 0.0, 500.0), vec3(33.0, 21.0, 4.0), 0.7);
        solids.add_block(vec3(60.0, 0.0, 520.0), vec3(33.0, 21.0, 4.0), 0.2);
        solids.finish();
        Ledges::find(&solids, &RUNNER)
    };
    let ledges = make();
    assert_eq!(ledges.len(), 8);
    assert!(ledges.iter().all(|(_, ledge)| ledge.drop == DEEPEST));
    assert_eq!(ledges, make());
}

#[test]
fn a_rough_rock_has_one_ring_of_ledges_that_goes_all_the_way_round() {
    let names = BOULDERS.iter().map(|(name, _)| *name).chain(BEDS).chain(PALE);
    for (index, name) in names.enumerate() {
        for scale in [0.8, 1.0, 1.7] {
            let ground = Form::Block { size: vec3(400.0, 400.0, 10.0) };
            let mut rock = Part::new(Form::Solid { name }, Vec3::ZERO, index as f32, paint::STONE, ("rock", 1));
            rock.scale = scale;
            let parts = vec![Part::new(ground, vec3(0.0, 0.0, -5.0), 0.0, paint::STONE, ("ground", 0)), rock];
            let town = Town::from_parts(parts, Vec::new());
            let ring: Vec<u32> = town.ledges.iter().filter(|(_, ledge)| ledge.a.z > 0.5).map(|(id, _)| id).collect();
            assert!(ring.len() >= 9, "{name}: {}", ring.len());
            let mut at = ring[0];
            for _ in 0..ring.len() {
                let ledge = town.ledges.get(at).unwrap();
                assert!(ledge.stand, "{name}, {scale}: {ledge:?}");
                at = ledge.at_b.unwrap_or_else(|| panic!("{name}, {scale}: it ends at {ledge:?}")).to;
            }
            // Round all of them and back, so none is apart from the ring.
            assert_eq!(at, ring[0], "{name}, {scale}");
        }
    }
}

#[test]
fn ledges_are_the_same_by_any_number_of_threads() {
    // A piece of the underground too, whose things have many faces.
    let town = parkour::town::town();
    let mut solids = Solids::new();
    for part in town.parts.iter().filter(|part| part.hard && part.at.z > 0.0).step_by(3) {
        if let Form::Block { size } = part.form {
            solids.add_block(part.at, size, part.turn);
        }
    }
    solids.finish();
    let one = Ledges::find_by(1, &solids, &RUNNER);
    assert!(one.len() > 300);
    for threads in [2, 3, 8] {
        assert!(Ledges::find_by(threads, &solids, &RUNNER) == one, "{threads} threads");
    }
}

#[test]
fn one_is_inside_a_thing_of_many_faces_as_in_one_of_few() {
    // Three round towers, one in another and one beside them, once with few sides and once with
    // so many that they are asked by the grid.
    let made = |sides: usize| {
        let mut solids = ground();
        for (at, wide, high) in [(vec3(0.0, 0.0, 0.0), 40.0, 90.0), (vec3(3.0, 2.0, 0.0), 14.0, 30.0), (vec3(90.0, 0.0, 10.0), 20.0, 50.0)] {
            let rim = |z: f32| (0..sides).map(move |k| at + (Vec2::from_angle(std::f32::consts::TAU * k as f32 / sides as f32) * wide).at_height(z));
            let corners: Vec<Vec3> = rim(0.0).chain(rim(high)).chain([at, at + vec3(0.0, 0.0, high)]).collect();
            let mut faces = Vec::new();
            for k in 0..sides {
                let next = (k + 1) % sides;
                faces.extend([[k, next, sides * 2], [sides + k, sides + next, sides * 2 + 1], [k, next, sides + next], [k, sides + next, sides + k]]);
            }
            solids.add(&corners, &faces);
        }
        solids.finish();
        solids
    };
    let (few, many) = (made(12), made(120));
    let mut asked = 0;
    for k in 0..6000 {
        let at = vec3((k * 37 % 190) as f32 - 60.3, (k * 61 % 110) as f32 - 55.2, (k * 13 % 115) as f32 - 7.6);
        let within = |middle: Vec2, wide: f32, low: f32, high: f32| {
            let off = (at.ground() - middle).length();
            // Between a round wall and one of few sides either may be right.
            ((off - wide).abs() > wide * 0.04 + 0.1 || at.z < low || at.z > high).then_some(off < wide && at.z > low && at.z < high)
        };
        let known = [within(vec2(0.0, 0.0), 40.0, 0.0, 90.0), within(vec2(3.0, 2.0), 14.0, 0.0, 30.0), within(vec2(90.0, 0.0), 20.0, 10.0, 60.0)];
        if let [Some(one), Some(two), Some(three)] = known {
            let inside = one || two || three;
            asked += u32::from(inside);
            // Under 0 is the ground.
            if at.z > 0.0 {
                assert_eq!((few.inside(at), many.inside(at)), (inside, inside), "{at:?}");
            }
        }
    }
    assert!(asked > 500, "{asked}");
}
