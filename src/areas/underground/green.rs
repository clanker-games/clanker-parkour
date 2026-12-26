//! The green line, the short one: there and back in a quarter of a minute, for one go after
//! another. It goes out on the right of a low wall, round its end and back on the other side, so
//! that who is ahead meets who is behind. An easy one, at a run too.

use super::*;
use std::f32::consts::PI;

const LOOK: Look = Look {
    tiles: ('V', 0),
    stripe: ('L', 0),
    vault: ('h', 0),
    floor: ('i', -8),
    light: Color::hex(0xf0_ff_d8),
    paint: paint::LEAF,
    rails: false,
};

const WIDE: Size = Size { half: 50.0, wall: 32.0, high: 64.0 };
/// Where a lane is off the middle, and how wide it is.
const LANE: f32 = 26.5;
const ROOM: f32 = 48.0;
const DEEP: f32 = 19.0;
/// How far to the side of the arch's middle one goes out by it, and comes back.
const DOOR: f32 = 11.0;

pub(super) fn build(works: &mut Works) {
    let way = Vec2::from_angle(hall::GREEN);
    let at = HALL + (way * hall::OUT).at_height(0.0);
    let mut dig = Dig::new(works, LOOK, at, hall::GREEN, hall::SIZE);
    let g = &mut dig;
    g.begins(vec3(-74.0, DOOR, 0.0));
    let door = g.here();
    g.leg(Go::Run, vec3(-6.0, DOOR, 0.0));

    // Out: over, a bend, a hole, under, and a hole again.
    g.go(10.0);
    g.size(WIDE);
    g.go(24.0);
    g.parted(true);
    g.leg(Go::Run, vec3(6.0, LANE, 0.0));
    let first = g.here();
    g.lane_low(36.0);
    g.leg(Go::Vault, vec3(54.0, LANE, 0.0));
    g.go(66.0);
    // By a third of it at a time, since a lane is not in the middle of it.
    let mut round = vec![g.here()];
    for _ in 0..3 {
        g.bend(15.0, 130.0, 0.0);
        g.legs.pop();
        g.leg(Go::Run, vec3(0.0, LANE, 0.0));
        round.push(g.here());
    }
    g.go(30.0);
    let near = g.here();
    g.under(Under::Trench(DEEP, false));
    g.go(36.0);
    g.under(Under::Floor);
    g.leg(Go::Leap, vec3(16.0, LANE, 0.0));
    g.lane_shutter(60.0);
    g.leg(Go::Under, vec3(92.0, LANE, 0.0));
    g.go(130.0);
    let far = g.here();
    g.under(Under::Trench(DEEP, false));
    g.go(38.0);
    g.under(Under::Floor);
    g.leg(Go::Leap, vec3(16.0, LANE, 0.0));
    let beyond = g.here();
    g.go(44.0);
    g.parted(false);
    let end = g.here();
    g.go(52.0);
    g.b().block(vec3(3.0, 0.0, -4.0), vec3(6.0, WIDE.half * 2.0 + 4.0, WIDE.high + 8.0), paint::WHITE);

    // Round the end of the wall.
    g.there(end);
    g.leg(Go::Run, vec3(12.0, 22.0, 0.0));
    g.leg(Go::Run, vec3(24.0, 0.0, 0.0));
    g.leg(Go::Run, vec3(12.0, -22.0, 0.0));

    // And back, on the right of it as one looks now.
    g.back(beyond);
    g.leg(Go::Run, vec3(-20.0, LANE, 0.0));
    g.back(far);
    g.leg(Go::Leap, vec3(16.0, LANE, 0.0));
    g.lane_low(40.0);
    g.leg(Go::Vault, vec3(58.0, LANE, 0.0));
    g.lane_low(84.0);
    g.leg(Go::Vault, vec3(102.0, LANE, 0.0));
    g.back(near);
    g.leg(Go::Leap, vec3(16.0, LANE, 0.0));
    for at in round.into_iter().rev() {
        g.back(at);
        g.leg(Go::Run, vec3(0.0, LANE, 0.0));
    }
    g.lane_shutter(32.0);
    g.leg(Go::Under, vec3(62.0, LANE, 0.0));
    g.back(first);
    g.leg(Go::Run, vec3(24.0, DOOR + 5.0, 0.0));
    g.back(door);
    g.leg(Go::Run, vec3(6.0, DOOR, 0.0));
    g.leg(Go::Run, vec3(60.0, DOOR, 0.0));
    g.race("the green line", Level::Easy);
    dig.done();
}

impl Dig<'_> {
    /// Sets what comes next from a place it was at, as one sees it who comes back.
    fn back(&mut self, (at, turn): (Vec3, f32)) {
        self.there((at, turn + PI));
    }

    fn lane_low(&mut self, x: f32) {
        let color = self.look.paint;
        let mut b = self.b();
        b.block(vec3(x, LANE, 0.0), vec3(4.0, ROOM, 6.8), paint::WHITE);
        b.block(vec3(x, LANE, 6.8), vec3(4.6, ROOM, 1.2), color);
    }

    fn lane_shutter(&mut self, x: f32) {
        let color = self.look.paint;
        let mut b = self.b();
        b.block(vec3(x, LANE, UNDER), vec3(4.0, ROOM + 2.0, WIDE.high - UNDER), paint::SLATE);
        b.seen(vec3(x, LANE, UNDER), vec3(4.6, ROOM, 2.0), color);
        for k in 1..7 {
            b.seen(vec3(x, LANE, UNDER + 7.0 * k as f32), vec3(4.5, ROOM, 1.2), paint::STONE);
        }
    }
}
