//! The orange line, north to the garage: it was still being dug when all was left as it stood,
//! boards, scaffold and all. A hard one, for hands and heads: through the gaps in what closes the
//! way, under pipes, from wall to wall up a shaft, and off a scaffold with a roll.

use super::*;

const LOOK: Look = Look {
    tiles: ('K', -6),
    stripe: ('O', 0),
    vault: ('f', 6),
    floor: ('K', -14),
    light: Color::hex(0xff_c0_78),
    paint: paint::ORANGE,
    rails: false,
};

/// The garage's gate, on its own land.
pub const GATE: Gate = Gate { at: vec2(45.0, -600.0), turn: 3, deep: 84.0, on: 16.0, color: paint::ORANGE };

/// How far down it goes under the scaffold: whoever does not take that has to climb out of it.
const PIT_DEEP: f32 = 27.0;
const STATION: Size = Size { half: 46.0, wall: 30.0, high: 57.0 };
/// The big hole, as high as there is ground over it.
const PIT: Size = Size { half: 44.0, wall: 54.0, high: 98.0 };
/// How long the lane is that one goes up from wall to wall.
const LANE: f32 = 130.0;

pub(super) fn build(works: &mut Works) {
    let way = Vec2::from_angle(hall::WORKS);
    let at = HALL + (way * hall::OUT).at_height(0.0);
    let mut dig = Dig::new(works, LOOK, at, hall::WORKS, hall::SIZE);
    let o = &mut dig;
    o.begins(vec3(-74.0, 0.0, 0.0));
    o.leg(Go::Run, vec3(6.0, 0.0, 0.0));

    // Through the boards that close it, and under a pipe.
    o.hole(52.0, 7.0, 11.5);
    o.leg(Go::Dive, vec3(98.0, 0.0, 0.0));
    o.pipe(156.0, 7.0, 16.0);
    o.leg(Go::Bar, vec3(186.0, 0.0, 0.0));
    o.go(192.0);
    o.bend(90.0, 110.0, 0.0);

    // Over what is dug out already, and at once under what hangs behind it.
    o.go(24.0);
    o.gap(62.0, 22.0, false);
    o.go(16.0);
    o.leg(Go::Run, Vec3::ZERO);
    o.shutter(30.0);
    o.leg(Go::Under, vec3(62.0, 0.0, 0.0));
    o.go(84.0);

    // Along what they had begun to line it with, where there is no floor yet.
    o.panels(2.0, 86.0, -1.0);
    o.under(Under::Trench(22.0, false));
    o.go(97.0);
    o.under(Under::Floor);
    o.leg(Go::Along, vec3(16.0, 0.0, 0.0));
    o.go(22.0);
    o.bend(-90.0, 110.0, 0.0);

    // Up the scaffold in the big hole, and off its end to where they had got to, with a roll.
    o.size(PIT);
    o.leg(Go::Run, vec3(14.0, 0.0, 0.0));
    o.go(14.0);
    o.scaffold(6.0, 100.0, 38.0, PIT_DEEP);
    o.leg(Go::Run, vec3(122.0, 0.0, 38.0));
    o.under(Under::Trench(PIT_DEEP, false));
    o.b().block(vec3(125.0, 0.0, -PIT_DEEP), vec3(12.0, PIT.half * 2.0, 13.0), paint::WOOD);
    o.go(131.0);
    o.under(Under::Floor);
    o.go(5.0);
    o.step(-24.0);
    o.leg(Go::Roll, vec3(62.0, 0.0, 0.0));
    o.go(110.0);
    o.size(hall::SIZE);
    o.leg(Go::Run, vec3(4.0, 0.0, 0.0));
    o.bend(-90.0, 110.0, 0.0);

    // From wall to wall, up to the next floor.
    o.size(Size { half: 28.0, wall: 46.0, high: 78.0 });
    o.go(20.0);
    o.lane(0.0, LANE, 22.0);
    o.go(LANE);
    o.step(22.0);
    o.leg(Go::Between, vec3(12.0, 0.0, 0.0));
    o.go(36.0);
    o.size(hall::SIZE);
    o.leg(Go::Run, vec3(6.0, 0.0, 0.0));
    let aside = (o.place(Vec3::ZERO).y - GATE.foot().y) / (2.0 * (1.0 - std::f32::consts::FRAC_1_SQRT_2));
    o.bend(45.0, aside, 24.0);
    o.bend(-45.0, aside, 24.0);

    // Through the last boards, and in.
    o.go(10.0);
    o.leg(Go::Run, Vec3::ZERO);
    o.hole(52.0, 7.0, 11.5);
    o.leg(Go::Dive, vec3(98.0, 0.0, 0.0));
    o.go(110.0);
    o.size(STATION);
    let left = o.place(Vec3::ZERO).x - GATE.foot().x;
    o.station(left - 14.0);
    o.go(left);
    o.leg(Go::Run, vec3(-60.0, 0.0, 0.0));
    o.end();
    o.race("the orange line", Level::Hard);
    dig.done();
    GATE.build(works);
}
