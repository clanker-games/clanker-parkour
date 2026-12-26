//! The twin line, for two and more side by side: a low wall goes along the middle of it, and on
//! each of its four straights one side is quick and hard and the other slow and sure. Where it
//! bends the wall ends, and one can go over to the other side.

use super::*;
use std::f32::consts::PI;

const LOOK: Look = Look {
    tiles: ('I', 0),
    stripe: ('S', 0),
    vault: ('n', -4),
    floor: ('i', -14),
    light: Color::hex(0xff_f4_d0),
    paint: paint::SAND,
    rails: false,
};

const WIDE: Size = Size { half: 33.0, wall: 30.0, high: 58.0 };
/// The way in from the hall and back to it, by doors in its wall.
const SMALL: Size = Size { half: 13.0, wall: 20.0, high: 27.0 };
/// How far off the middle the middle of a side is, and how wide that is.
const SIDE: f32 = 18.0;
const ROOM: f32 = 30.0;
const DEEP: f32 = 30.0;
/// How far round it goes from one straight to the next.
const ROUND: f32 = 40.9;
/// The first of the straights, how far east they go, and how far west the ones between do.
const FIRST: f32 = 347.5;
const EAST: f32 = 808.0;
const WEST: f32 = 532.0;
/// Where the last one ends.
const LAST: f32 = 496.0;

pub(super) fn build(works: &mut Works) {
    let way = Vec2::from_angle(hall::TWIN);
    let mut dig = Dig::new(works, LOOK, HALL + (way * (hall::OUT - 4.0)).at_height(0.0), hall::TWIN, SMALL);
    let t = &mut dig;
    t.begins(vec3(-44.0, 0.0, 0.0));
    t.leg(Go::Run, vec3(6.0, 0.0, 0.0));
    t.go(26.0);
    t.size(WIDE);
    t.deep(DEEP);
    let turn = hall::TWIN;
    let left = (FIRST - t.place(Vec3::ZERO).y - 100.0 * (1.0 - trig::cos(turn))) / trig::sin(turn);
    t.go(left);
    t.bend(-turn.to_degrees(), 100.0, 0.0);

    // East: a leap and at once a slide on the left, crates and low walls on the right.
    t.parted(true);
    t.leg(Go::Run, vec3(10.0, -SIDE, 0.0));
    t.go(36.0);
    t.pit(62.0, -SIDE);
    t.side_shutter(50.0, -SIDE);
    t.leg(Go::Under, vec3(80.0, -SIDE, 0.0));
    t.crate_across(46.0, SIDE);
    t.side_low(100.0, SIDE);
    t.go(128.0);
    t.leg(Go::Run, vec3(-8.0, -SIDE, 0.0));
    t.pit(62.0, -SIDE);
    t.on(EAST);
    t.round(-180.0);

    // West: boards along the wall on the right.
    t.go(40.0);
    t.parted(true);
    t.leg(Go::Run, vec3(-2.0, SIDE, 0.0));
    t.boards(2.0, 88.0, 1.0);
    t.strip(98.0, -1.0, 3);
    t.under(Under::Trench(DEEP, true));
    t.go(98.0);
    t.under(Under::Floor);
    t.leg(Go::Along, vec3(18.0, SIDE, 0.0));
    t.go(58.0);
    t.leg(Go::Run, vec3(-8.0, SIDE, 0.0));
    t.pit(62.0, SIDE);
    t.on(WEST);
    t.round(180.0);

    // East again: pipes on the left.
    t.go(40.0);
    t.parted(true);
    t.go(60.0);
    t.leg(Go::Run, vec3(-30.0, -SIDE, 0.0));
    t.leg(Go::Run, vec3(-8.0, -SIDE, 0.0));
    t.strip(126.0, 1.0, 3);
    for x in [38.0, 72.0, 108.0] {
        t.b().plank(vec3(x, -WIDE.half - 1.0, 22.0), vec3(x, -1.0, 22.0), 1.6, 1.6, paint::GOLD);
    }
    t.under(Under::Trench(DEEP, true));
    t.go(126.0);
    t.under(Under::Floor);
    t.leg(Go::Swing, vec3(16.0, -SIDE, 0.0));
    t.on(EAST);
    t.round(-180.0);

    // And west: head first on the left, and a leap.
    t.parted(true);
    t.leg(Go::Run, vec3(14.0, -SIDE, 0.0));
    t.side_hole(46.0, -SIDE);
    t.leg(Go::Dive, vec3(94.0, -SIDE, 0.0));
    t.crate_across(40.0, SIDE);
    t.side_low(110.0, SIDE);
    t.go(146.0);
    t.pit(62.0, -SIDE);
    t.on(LAST);
    t.parted(false);

    // Back into the hall, under the stairs from the plaza.
    t.size(SMALL);
    t.leg(Go::Run, vec3(6.0, 0.0, 0.0));
    t.go(10.0);
    t.bend(-60.0, 50.0, 0.0);
    let (_, on) = t.here();
    let (ahead, beside) = (Vec2::from_angle(on), Vec2::from_angle(on).perpendicular());
    let after = (ahead * std::f32::consts::FRAC_1_SQRT_2 + beside * (1.0 - std::f32::consts::FRAC_1_SQRT_2)) * 50.0;
    let door = Vec2::from_angle(hall::TWIN_IN);
    let off = |v: Vec2| v.x * door.y - v.y * door.x;
    let left = -off((t.place(Vec3::ZERO) - HALL).ground() + after) / off(ahead);
    t.go(left);
    t.bend(crate::runner::wrapped(hall::TWIN_IN + PI - on).to_degrees(), 50.0, 0.0);
    let left = (t.place(Vec3::ZERO) - HALL).ground().length() - hall::OUT + 4.0;
    t.go(left);
    // In front of the pillars that the stairs stand on.
    t.leg(Go::Run, vec3(17.0, 0.0, 0.0));
    t.race("the twin line", Level::Hard);
    dig.done();
}

impl Dig<'_> {
    /// Straight on to where a bend to the next straight begins, or the end of this one.
    fn on(&mut self, to: f32) {
        let left = (to - self.place(Vec3::ZERO).x).abs();
        self.go(left);
    }

    /// Round to the next straight, with no wall in the middle.
    fn round(&mut self, degrees: f32) {
        self.parted(false);
        self.leg(Go::Run, vec3(0.0, SIDE * degrees.signum(), 0.0));
        // By a third of it at a time on the inside.
        for _ in 0..4 {
            let legs = self.legs.len();
            self.bend(degrees / 4.0, ROUND, 0.0);
            self.legs.truncate(legs);
            self.leg(Go::Run, vec3(0.0, SIDE * degrees.signum(), 0.0));
        }
    }

    /// Water to leap over on the side that `y` is on, and crates to climb over on the other.
    fn pit(&mut self, long: f32, y: f32) {
        self.strip(long, -y.signum(), 2);
        self.under(Under::Trench(DEEP, true));
        self.go(long);
        self.under(Under::Floor);
        self.leg(Go::Leap, vec3(14.0, y, 0.0));
    }

    /// What is left of the floor beside a trench so long, with crates on it to climb over.
    fn strip(&mut self, long: f32, side: f32, crates: usize) {
        let y = side * (WIDE.half + 2.0) / 2.0;
        let wide = WIDE.half - 2.0;
        let mut b = self.b();
        b.block(vec3(long / 2.0, y, -DEEP), vec3(long + 2.4, wide, DEEP), paint::PLASTER);
        for k in 0..crates {
            b.block(vec3(long * (k as f32 + 0.5) / crates as f32, y, 0.0), vec3(14.0, wide, 15.0), paint::WOOD);
        }
    }

    fn crate_across(&mut self, x: f32, y: f32) {
        self.b().block(vec3(x, y, 0.0), vec3(14.0, ROOM, 15.0), paint::WOOD);
    }

    fn side_low(&mut self, x: f32, y: f32) {
        let color = self.look.paint;
        let mut b = self.b();
        b.block(vec3(x, y, 0.0), vec3(4.0, ROOM, 6.8), paint::WHITE);
        b.block(vec3(x, y, 6.8), vec3(4.6, ROOM, 1.2), color);
    }

    fn side_shutter(&mut self, x: f32, y: f32) {
        let color = self.look.paint;
        let mut b = self.b();
        b.block(vec3(x, y, UNDER), vec3(4.0, ROOM + 1.0, WIDE.high - UNDER), paint::SLATE);
        b.seen(vec3(x, y, UNDER), vec3(4.6, ROOM, 2.0), color);
        for k in 1..7 {
            b.seen(vec3(x, y, UNDER + 7.0 * k as f32), vec3(4.5, ROOM, 1.2), paint::STONE);
        }
    }

    /// Boards on the wall of a side, a little out from it.
    fn boards(&mut self, from: f32, to: f32, side: f32) {
        const OUT: f32 = 26.0;
        let color = self.look.paint;
        let mut b = self.b();
        let y = side * (OUT + WIDE.half) / 2.0;
        b.block(vec3((from + to) / 2.0, y, -DEEP - 4.0), vec3(to - from, WIDE.half - OUT, DEEP + 40.0), paint::WHITE);
        for (k, paint) in [color, paint::TEAL, paint::BRICK].into_iter().enumerate() {
            b.seen(vec3(from + 15.0 + 28.0 * k as f32, side * (OUT - 0.1), 4.0), vec3(22.0, 0.4, 22.0), paint);
        }
    }

    /// Boards across a side with a hole in them to dive through.
    fn side_hole(&mut self, x: f32, y: f32) {
        const HALF: f32 = 11.0;
        const FOOT: f32 = 7.0;
        const HIGH: f32 = 11.5;
        let color = self.look.paint;
        let mut b = self.b();
        let beside = (ROOM + 1.0) / 2.0 - HALF;
        for side in [-1.0, 1.0] {
            b.block(vec3(x, y + side * (HALF + beside / 2.0), 0.0), vec3(3.0, beside, WIDE.high), paint::WOOD);
        }
        b.block(vec3(x, y, 0.0), vec3(3.0, HALF * 2.0, FOOT), color);
        b.block(vec3(x, y, FOOT + HIGH), vec3(3.0, HALF * 2.0, WIDE.high - FOOT - HIGH), paint::WOOD);
        b.seen(vec3(x, y, FOOT + HIGH), vec3(3.6, HALF * 2.0, 2.2), color);
    }
}
