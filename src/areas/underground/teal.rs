//! The teal line, out under the sea and back to the harbor: it has leaked for so long that most
//! of the track is under water. A hard one, for a sprint: from slab to slab, by the pipes, along
//! boards on the wall and over the roofs of a train that sank. Who falls in wades to the next
//! slab and climbs out, and has lost some seconds and no more.

use super::*;

const LOOK: Look = Look {
    tiles: ('w', -5),
    stripe: ('V', 0),
    vault: ('h', -6),
    floor: ('h', -4),
    light: Color::hex(0xc4_f2_e4),
    paint: paint::TEAL,
    rails: true,
};

/// The harbor gate, on the quay.
pub const GATE: Gate = Gate { at: vec2(432.0, 478.0), turn: 1, deep: 84.0, on: 24.0, color: paint::TEAL };

const STATION: Size = Size { half: 46.0, wall: 30.0, high: 57.0 };
/// How deep a trench is, and all of them have water in them.
const DEEP: f32 = 19.0;

pub(super) fn build(works: &mut Works) {
    let way = Vec2::from_angle(hall::TEAL);
    let at = HALL + (way * hall::OUT).at_height(0.0);
    let mut dig = Dig::new(works, LOOK, at, hall::TEAL, hall::SIZE);
    let t = &mut dig;
    t.begins(vec3(-74.0, 0.0, 0.0));
    t.leg(Go::Run, vec3(6.0, 0.0, 0.0));
    t.low(34.0);
    t.leg(Go::Vault, vec3(52.0, 0.0, 0.0));
    t.go(56.0);
    t.bend(-60.0, 120.0, 0.0);

    // From slab to slab.
    t.go(26.0);
    t.gap(62.0, DEEP, true);
    t.go(48.0);
    t.gap(64.0, DEEP, true);
    t.go(46.0);
    t.bend(90.0, 110.0, 0.0);

    // By two pipes over the deep end.
    t.go(18.0);
    t.under(Under::Trench(DEEP, true));
    t.bar(38.0, 22.0);
    t.bar(66.0, 22.0);
    t.go(98.0);
    t.under(Under::Floor);
    t.leg(Go::Swing, vec3(16.0, 0.0, 0.0));
    t.go(20.0);
    t.bend(90.0, 110.0, 0.0);

    // Under the sea. Along the boards, and over a train of which only the roofs are left.
    t.go(26.0);
    t.panels(12.0, 96.0, 1.0);
    t.under(Under::Trench(DEEP, true));
    t.go(108.0);
    t.under(Under::Floor);
    t.leg(Go::Along, vec3(18.0, 0.0, 0.0));
    t.go(50.0);
    t.under(Under::Trench(DEEP, true));
    t.car(vec3(54.0 + 48.0, 0.0, -14.0), 0.0, paint::TEAL);
    t.leg(Go::Leap, vec3(54.0 + 14.0, 0.0, ROOF - 14.0));
    t.car(vec3(54.0 + 96.0 + 58.0 + 48.0, 4.0, -18.0), 0.05, paint::WHITE);
    t.leg(Go::Leap, vec3(54.0 + 96.0 + 58.0 + 14.0, 2.0, ROOF - 18.0));
    t.go(54.0 + 96.0 + 58.0 + 96.0 + 50.0);
    t.under(Under::Floor);
    t.leg(Go::Leap, vec3(16.0, 0.0, 0.0));
    t.go(64.0);
    // Round, to where the way up is.
    let back = (t.place(Vec3::ZERO).y - GATE.foot().y) / 2.0;
    t.bend(180.0, back, 0.0);

    // Up out of the water to the quay.
    t.go(16.0);
    t.leg(Go::Run, Vec3::ZERO);
    t.shutter(34.0);
    t.leg(Go::Under, vec3(66.0, 0.0, 0.0));
    t.go(70.0);
    t.slope(150.0, 46.0);
    t.leg(Go::Run, vec3(6.0, 0.0, 0.0));
    t.size(STATION);
    let left = GATE.foot().x - t.place(Vec3::ZERO).x;
    t.station(left - 14.0);
    t.go(left);
    t.leg(Go::Run, vec3(-60.0, 0.0, 0.0));
    t.end();
    t.race("the teal line", Level::Hard);
    dig.done();
    GATE.build(works);
}
