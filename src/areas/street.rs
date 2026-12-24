//! What stands on the street in the middle: a row of traffic to go along the tops of, a
//! light over it for a bar, and boards on poles that make the road narrow enough to be
//! jumped from a roof. The road between is left as it is.

use super::*;

/// How high a bus is: a jump gets hands on it.
const BUS: f32 = 22.0;
/// The lane they stand in, from the middle of the road.
const LANE: f32 = 23.5;

pub(super) fn build(b: &mut Build) {
    // A flat trailer to step up from, two buses and a lorry as long as both.
    b.block(vec3(-252.0, LANE, 7.0), vec3(26.0, 15.0, 3.0), paint::WOOD);
    b.block(vec3(-252.0, LANE, 0.0), vec3(20.0, 9.0, 7.0), paint::SLATE);
    for (from, to, color) in [(-226.0, -150.0, paint::GOLD), (-66.0, 34.0, paint::ORANGE), (98.0, 164.0, paint::TEAL)] {
        b.block(vec3((from + to) / 2.0, LANE, 2.6), vec3(to - from, 17.0, BUS - 2.6), color);
        b.block(vec3((from + to) / 2.0, LANE, 0.0), vec3(to - from - 10.0, 12.0, 2.6), paint::ROAD);
    }
    // The light, over the walk between them, and its arm half way across the gap.
    b.block(vec3(-108.0, 37.0, 0.0), vec3(1.8, 1.8, 50.0), paint::SLATE);
    b.plank(vec3(-108.0, 37.0, 44.0), vec3(-108.0, 8.0, 44.0), 1.4, 1.4, paint::SLATE);
    // Boards on poles before the south side, across from the wings of the corner house.
    for (z, deep) in [(24.0, 26.0), (48.0, 18.0)] {
        b.block(vec3(148.0, 47.0 + deep / 2.0, z - 1.6), vec3(26.0, deep, 1.6), paint::WOOD);
    }
    for (x, y) in [(136.0, 48.0), (160.0, 48.0), (136.0, 64.0), (160.0, 64.0)] {
        b.block(vec3(x, y, 0.0), vec3(1.4, 1.4, 46.4), paint::BAMBOO);
    }
    b.mark("the top of the bus", Level::Easy, vec3(-190.0, LANE, BUS));
    b.mark("the footbridge", Level::Easy, vec3(20.0, 0.0, 48.0));
    b.mark("the roof of the round tower", Level::Easy, vec3(-75.0, -76.0, 124.0));
    b.mark("the boards over the road", Level::Easy, vec3(148.0, 54.0, 48.0));

    b.line("from the trailer to the bus", Level::Easy, vec3(-262.0, LANE, 10.0), vec3(-212.0, LANE, BUS));
    b.line("from the lorry to the bus", Level::Hard, vec3(-10.0, LANE, BUS), vec3(112.0, LANE, BUS));
    b.line("over the road", Level::Wild, vec3(139.0, -100.0, 96.0), vec3(147.0, 57.0, 48.0));
    b.trick("the light over the walk", By::Swing, Level::Hard, vec3(-180.0, LANE, BUS), vec3(-52.0, LANE, BUS));
    b.flow("down the street over the traffic", Level::Hard, vec3(-296.0, 14.0, 0.0), &[
        (Go::Leap, vec3(-250.0, LANE, 10.0)),
        (Go::Leap, vec3(-214.0, LANE, BUS)),
        (Go::Swing, vec3(-52.0, LANE, BUS)),
        (Go::Leap, vec3(111.0, LANE, BUS)),
        (Go::Leap, vec3(214.0, 16.0, 0.0)),
        (Go::Run, vec3(300.0, 10.0, 0.0)),
    ]);

    // Works in the other lane with a slot between their boards, and a barrier at the end.
    b.slot(vec3(-14.0, -20.0, 0.0), 14.0, (10.0, 7.5, 12.0), paint::ORANGE, paint::WHITE);
    b.trick("the works in the road", By::Dive, Level::Easy, vec3(-54.0, -20.0, 0.0), vec3(52.0, -20.0, 0.0));
    b.under_bar(vec3(292.0, -21.0, 0.0), 14.0, (7.0, 16.0), [paint::STONE, paint::ORANGE, paint::GOLD, paint::SLATE]);
    b.trick("the barrier at the end", By::Bar, Level::Easy, vec3(260.0, -21.0, 0.0), vec3(324.0, -21.0, 0.0));
}
