//! The light of the scene, `[light]` of `tuning.toml`: the engine's soft light (its A227).

use engine::assets::Assets;
use engine::prelude::*;
use engine::{Op, rasterize_at};
use parkour::{Start, Tuning, Welcome, World};

fn world(start: Start) -> World {
    World::new(1, Tuning { start, welcome: Welcome::Never, ..Tuning::default() })
}

fn seen(world: &World) -> DrawList {
    let mut d = DrawList::new();
    world.draw_seat(0, &mut d);
    d
}

/// A corner is the darker place wherever one is: in the street, in the tag house and
/// under the ground, where there is little light. What walls throw is light, and is
/// left out here. In the day the darkest of things, a runner's clothes say, go as much
/// as 3 levels toward the color of the corners, which no one sees.
#[test]
fn a_corner_lightens_nothing() {
    let assets = Assets::of::<World>().unwrap();
    for start in [Start::Street, Start::Home, Start::Medina, Start::Taghouse, Start::Underground] {
        let mut world = world(start);
        world.tuning.light.bounce = 0.0;
        let picture = |world: &World| rasterize_at(&seen(world), assets, World::CANVAS_SIZE, Overlay::Off);
        let with = picture(&world);
        (world.tuning.light.corner, world.tuning.light.corner_within) = (0, 0);
        let without = picture(&world);
        let light = |color: Color| 2 * i32::from(color.r) + 5 * i32::from(color.g) + i32::from(color.b);
        let (mut darker, mut most) = (0, 0);
        for (x, y) in (0..World::CANVAS_SIZE.0).flat_map(|x| (0..World::CANVAS_SIZE.1).map(move |y| (x, y))) {
            let more = light(with.pixel(x, y)) - light(without.pixel(x, y));
            darker += i32::from(more < -16);
            most = most.max(more);
        }
        assert!(darker > 2000, "{start:?}: {darker} pixels have a corner's dark");
        let limit = if start == Start::Underground { 8 } else { 24 };
        assert!(most <= limit, "{start:?}: a pixel is {most} eighths of a level lighter");
    }
}

/// With all but the reach at 0 a scene has no word of soft light.
#[test]
fn soft_light_is_its_numbers() {
    let soft = |world: &World| {
        let d = seen(world);
        let scene = d.commands().iter().find_map(|command| match &command.op {
            Op::Scene { mood, shadows, .. } => Some((mood.corners.is_some(), shadows.as_ref().map(|shadows| (shadows.reach, shadows.spread)))),
            _ => None,
        });
        scene.expect("the scene")
    };
    let mut world = world(Start::Street);
    let own = world.tuning.light.clone();
    assert_eq!(soft(&world), (true, Some((own.shadow_reach, own.shadow_spread))));
    let light = &mut world.tuning.light;
    (light.shadow_spread, light.corner, light.corner_within, light.bounce) = (0.0, 0, 0, 0.0);
    assert_eq!(soft(&world), (false, Some((own.shadow_reach, 0.0))));
}

/// A shared world made before there was soft light is read, and has it.
#[test]
fn a_world_from_before_has_the_light_of_now() {
    let mut old = serde_json::to_value(Tuning::default()).unwrap();
    old.as_object_mut().unwrap().remove("light").expect("it is there");
    let read: Tuning = serde_json::from_value(old).expect("a world of v0.8");
    assert_eq!(read, Tuning::default());
}
