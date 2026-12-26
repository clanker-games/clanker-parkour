//! The gold line, once round under the west of the city and back up to the end of the street:
//! the old main line, wide and warm, with its trains left standing where they were. The easy
//! one, all of it done at a run too: over barriers, along the roofs of a train, over trenches
//! where the track fell in, through a station with no way up any more, and up to the west gate.

use super::*;

const LOOK: Look = Look {
    tiles: ('V', -6),
    stripe: ('3', 0),
    vault: ('m', -4),
    floor: ('h', -6),
    light: Color::hex(0xff_d4_8c),
    paint: paint::GOLD,
    rails: true,
};

/// The west gate, by which one comes up at the other end of the street.
pub const GATE: Gate = Gate { at: vec2(-366.0, 46.0), turn: 1, deep: 84.0, on: 24.0, color: paint::GOLD };

/// How wide the two stations are to each side, and how high.
const STATION: Size = Size { half: 46.0, wall: 30.0, high: 57.0 };

pub(super) fn build(works: &mut Works) {
    let way = Vec2::from_angle(hall::GOLD);
    let at = HALL + (way * hall::OUT).at_height(0.0);
    let mut dig = Dig::new(works, LOOK, at, hall::GOLD, hall::SIZE);
    let g = &mut dig;
    g.begins(vec3(-74.0, 0.0, 0.0));
    g.leg(Go::Run, vec3(6.0, 0.0, 0.0));

    // Out of the hall to the west, over what kept people out.
    g.low(36.0);
    g.leg(Go::Vault, vec3(56.0, 0.0, 0.0));
    g.low(88.0);
    g.leg(Go::Vault, vec3(106.0, 0.0, 0.0));
    g.go(107.0);
    g.bend(90.0, 120.0, 0.0);

    // North under the old town: a train, up by the boxes beside it, along its roofs and off its
    // end. Who falls off climbs on beside it, over all that was
    // left there, and the roofs are the quick way.
    g.leg(Go::Run, vec3(4.0, 0.0, 0.0));
    g.boxes(44.0, 0.0);
    g.leg(Go::Leap, vec3(44.0, 0.0, 12.0));
    let mut x = 62.0;
    for (color, gap) in [(paint::GOLD, 30.0), (paint::WHITE, 32.0), (paint::GOLD, 0.0)] {
        g.car(vec3(x + 48.0, 0.0, 0.0), 0.0, color);
        g.leg(Go::Leap, vec3(x + 16.0, 0.0, ROOF));
        x += 96.0 + gap;
    }
    for along in [98.0, 172.0, 236.0, 304.0, 372.0] {
        let mut b = g.b();
        for side in [-1.0, 1.0] {
            b.block(vec3(along, side * 19.4, 0.0), vec3(9.0, 17.6, 14.0), paint::WOOD);
            b.block(vec3(along + 11.0, side * 24.0, 0.0), vec3(8.0, 8.0, 7.0), paint::BAMBOO);
        }
    }
    g.leg(Go::Leap, vec3(x + 34.0, 0.0, 0.0));
    g.go(x + 44.0);
    g.bend(-90.0, 120.0, 0.0);

    // West: where the track fell in, twice.
    g.go(20.0);
    g.gap(34.0, 19.0, false);
    g.go(52.0);
    g.gap(38.0, 19.0, false);
    g.go(34.0);

    // A station with no way up. Its platforms are to both sides of the track, and there is a pit
    // in that with a pipe over it.
    g.size(STATION);
    g.station(172.0);
    g.leg(Go::Run, vec3(38.0, 0.0, 0.0));
    let from = 52.0;
    g.go(from);
    g.under(Under::Trench(19.0, false));
    g.bar(28.0, 23.0);
    g.go(56.0);
    g.under(Under::Floor);
    g.leg(Go::Swing, vec3(16.0, 0.0, 0.0));
    g.go(172.0 - from - 56.0);
    g.size(hall::SIZE);
    g.leg(Go::Run, vec3(0.0, 0.0, 0.0));
    g.go(6.0);
    g.bend(-90.0, 120.0, 0.0);

    // South and up, along a wall over the last hole and under what hangs over the way.
    g.go(40.0);
    g.panels(6.0, 62.0, -1.0);
    g.under(Under::Trench(19.0, false));
    g.go(66.0);
    g.under(Under::Floor);
    g.leg(Go::Along, vec3(18.0, 0.0, 0.0));
    g.go(56.0);
    g.slope(140.0, 46.0);
    g.leg(Go::Run, vec3(4.0, 0.0, 0.0));
    g.shutter(44.0);
    g.leg(Go::Under, vec3(76.0, 0.0, 0.0));
    g.low(112.0);
    g.leg(Go::Vault, vec3(132.0, 0.0, 0.0));
    g.go(148.0);
    g.bend(-90.0, 120.0, 0.0);

    // The west gate: up on its platform, from where stairs go up to the end of the street.
    g.size(STATION);
    g.leg(Go::Run, vec3(40.0, 0.0, 0.0));
    g.station(186.0);
    g.go(202.0);
    g.leg(Go::Run, vec3(-70.0, 0.0, 0.0));
    g.end();
    g.race("the gold line", Level::Easy);
    dig.done();
    GATE.build(works);
}
