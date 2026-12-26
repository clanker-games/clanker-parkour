//! The circle line, the long one: out under the harbor, round under the sea to the west and back
//! to a hole high in the hall's wall, almost a minute for who goes it well. A hard one, and the
//! one with a choice: where it is wide there is a quick way down the middle, over what is left of
//! the floor, and another beside it that no one falls from and that takes longer.

use super::*;

const LOOK: Look = Look {
    tiles: ('n', 0),
    stripe: ('r', 0),
    vault: ('q', -4),
    floor: ('n', -10),
    light: Color::hex(0xff_d0_b4),
    paint: paint::BRICK,
    rails: true,
};

/// Where there are two ways, and the depot.
const WIDE: Size = Size { half: 52.0, wall: 36.0, high: 74.0 };
const DEPOT: Size = Size { half: 66.0, wall: 42.0, high: 88.0 };
const TALL: Size = Size { half: 24.0, wall: 48.0, high: 80.0 };
const SMALL: Size = Size { half: 13.0, wall: 20.0, high: 27.0 };
/// How deep a trench is.
const DEEP: f32 = 19.0;
const LANE: f32 = 130.0;
const RISE: f32 = 22.0;
/// Where it goes south, west, north and east again.
const EAST: f32 = 930.0;
const SOUTH: f32 = 930.0;
const WEST: f32 = -660.0;
const BACK: f32 = 330.0;

pub(super) fn build(works: &mut Works) {
    let way = Vec2::from_angle(hall::CIRCLE);
    let at = HALL + (way * hall::OUT).at_height(0.0);
    let mut dig = Dig::new(works, LOOK, at, hall::CIRCLE, hall::SIZE);
    let c = &mut dig;
    c.begins(vec3(-46.0, 0.0, 0.0));
    c.leg(Go::Run, vec3(6.0, 0.0, 0.0));

    // Over, under and over.
    c.low(34.0);
    c.leg(Go::Vault, vec3(50.0, 0.0, 0.0));
    c.shutter(82.0);
    c.leg(Go::Under, vec3(114.0, 0.0, 0.0));
    c.go(118.0);
    c.bend(45.0, 120.0, 0.0);

    // East. From block to block, or along the side of it.
    c.size(WIDE);
    c.go(24.0);
    c.blocks(&[(62.0, 28.0), (153.0, 28.0)], 245.0, false);
    c.go(56.0);
    c.size(hall::SIZE);
    let left = EAST - 120.0 - c.place(Vec3::ZERO).x;
    c.slope(left, -30.0);
    c.bend(90.0, 120.0, 0.0);

    // South, with boards now on the one wall and now on the other.
    c.go(24.0);
    c.panels(2.0, 88.0, 1.0);
    c.under(Under::Trench(DEEP, true));
    c.go(98.0);
    c.under(Under::Floor);
    c.leg(Go::Along, vec3(18.0, 0.0, 0.0));
    c.go(54.0);
    c.panels(2.0, 88.0, -1.0);
    c.under(Under::Trench(DEEP, true));
    c.go(98.0);
    c.under(Under::Floor);
    c.leg(Go::Along, vec3(18.0, 0.0, 0.0));
    c.go(60.0);
    c.slope(120.0, -30.0);
    c.leg(Go::Run, vec3(4.0, 0.0, 0.0));
    c.shutter(40.0);
    c.leg(Go::Under, vec3(72.0, 0.0, 0.0));
    c.low(112.0);
    c.leg(Go::Vault, vec3(130.0, 0.0, 0.0));
    let left = SOUTH - 120.0 - c.place(Vec3::ZERO).y;
    c.go(left);
    c.bend(90.0, 120.0, 0.0);

    // West. The depot, with its trains under water.
    c.size(DEPOT);
    c.go(24.0);
    c.leg(Go::Run, vec3(-6.0, 0.0, 0.0));
    c.under(Under::Trench(DEEP, true));
    let roof = ROOF - DEEP;
    for (x, y, color) in [(56.0, -13.0, paint::BRICK), (205.0, 11.0, paint::WHITE), (354.0, -11.0, paint::TEAL)] {
        c.car(vec3(x + 48.0, y, -DEEP), 0.0, color);
        c.leg(Go::Leap, vec3(x + 14.0, y, roof));
    }
    for (x, y, color) in [(20.0, 48.0, paint::GOLD), (190.0, -50.0, paint::ORANGE), (330.0, 50.0, paint::BRICK)] {
        c.car(vec3(x + 48.0, y, -DEEP - 5.0), 0.0, color);
    }
    c.go(508.0);
    c.under(Under::Floor);
    c.leg(Go::Leap, vec3(16.0, 0.0, 0.0));
    c.go(40.0);
    c.size(hall::SIZE);
    c.go(40.0);
    c.leg(Go::Run, vec3(-10.0, 0.0, 0.0));
    c.hole(30.0, 7.0, 11.5);
    c.leg(Go::Dive, vec3(78.0, 0.0, 0.0));
    c.go(110.0);

    // By pipes, or along the side.
    c.size(WIDE);
    c.go(20.0);
    c.leg(Go::Run, vec3(-8.0, 0.0, 0.0));
    c.pipes(&[38.0, 72.0, 108.0], 126.0);
    c.go(60.0);
    c.size(hall::SIZE);
    c.leg(Go::Run, Vec3::ZERO);
    c.go(18.0);
    c.gap(63.0, DEEP, true);
    c.go(40.0);
    c.pipe(24.0, 7.0, 16.0);
    c.leg(Go::Bar, vec3(56.0, 0.0, 0.0));
    c.go(70.0);
    let left = c.place(Vec3::ZERO).x - WEST - 110.0;
    c.slope(left, 24.0);
    c.bend(90.0, 110.0, 0.0);

    // North, and up from wall to wall.
    c.size(TALL);
    c.go(16.0);
    c.leg(Go::Run, vec3(-6.0, 0.0, 0.0));
    c.lane(0.0, LANE, RISE);
    c.go(LANE);
    c.step(RISE);
    c.leg(Go::Between, vec3(12.0, 0.0, 0.0));
    c.go(36.0);
    c.size(hall::SIZE);
    c.leg(Go::Run, vec3(4.0, 0.0, 0.0));
    let left = c.place(Vec3::ZERO).y - BACK - 110.0;
    c.slope(left, 10.0);
    let up = HALL.z + hall::GALLERY - c.place(Vec3::ZERO).z;
    c.bend(90.0, 110.0, up / 2.0);

    // And east, back to the hall.
    c.go(24.0);
    c.gap(64.0, DEEP, false);
    c.go(54.0);
    c.gap(64.0, DEEP, false);
    c.go(50.0);
    c.low(20.0);
    c.leg(Go::Vault, vec3(38.0, 0.0, 0.0));
    c.go(56.0);
    c.panels(2.0, 88.0, -1.0);
    c.under(Under::Trench(DEEP, false));
    c.go(98.0);
    c.under(Under::Floor);
    c.leg(Go::Along, vec3(18.0, 0.0, 0.0));
    c.go(24.0);
    // The way in is at an angle: from where the two cross, back by what the bend takes.
    let out = Vec2::from_angle(hall::HOLE);
    let cross = HALL.x + out.x * (BACK - HALL.y) / out.y;
    let radius = 110.0;
    let turn = std::f32::consts::PI - hall::HOLE;
    let left = cross - c.place(Vec3::ZERO).x - radius * trig::tan(turn / 2.0);
    let up = HALL.z + hall::GALLERY - c.place(Vec3::ZERO).z;
    c.slope(left, up);
    c.bend(-turn.to_degrees(), radius, 0.0);
    c.size(SMALL);
    let left = (c.place(Vec3::ZERO) - HALL).ground().length() - hall::OUT + 8.0;
    c.go(left);
    c.leg(Go::Run, vec3(-8.0, 0.0, 0.0));
    c.leg(Go::Leap, vec3(76.0, 0.0, -hall::GALLERY));
    c.race("the circle line", Level::Hard);
    dig.done();
}

impl Dig<'_> {
    /// A trench so long with blocks in it, each by where it begins and how long it is, to leap
    /// over by, and the side of it that is left for who does not.
    fn blocks(&mut self, blocks: &[(f32, f32)], long: f32, wet: bool) {
        let mut b = self.b();
        for (x, wide) in blocks {
            let middle = x + wide / 2.0;
            b.block(vec3(middle, 0.0, -DEEP), vec3(wide - 2.0, 20.0, DEEP - 3.0), paint::SLATE);
            b.block(vec3(middle, 0.0, -3.0), vec3(*wide, 22.0, 3.0), paint::CONCRETE);
        }
        self.leg(Go::Run, vec3(-6.0, 0.0, 0.0));
        for (x, _) in blocks {
            self.leg(Go::Leap, vec3(x + 13.0, 0.0, 0.0));
        }
        self.aside(long);
        self.under(Under::Trench(DEEP, wet));
        self.go(long);
        self.under(Under::Floor);
        self.leg(Go::Leap, vec3(16.0, 0.0, 0.0));
    }

    /// The same with pipes over it to swing by.
    fn pipes(&mut self, pipes: &[f32], long: f32) {
        self.aside(long);
        self.under(Under::Trench(DEEP, false));
        for x in pipes {
            self.bar(*x, 22.0);
        }
        self.go(long);
        self.under(Under::Floor);
        self.leg(Go::Swing, vec3(16.0, 0.0, 0.0));
    }

    /// What is left of the floor along a wall, with crates on it that hands get one over.
    fn aside(&mut self, long: f32) {
        const STRIP: f32 = 20.0;
        let y = self.size.half - STRIP / 2.0;
        let mut b = self.b();
        b.block(vec3(long / 2.0, y, -DEEP), vec3(long + 2.0, STRIP, DEEP), paint::PLASTER);
        let count = (long / 60.0) as usize;
        for k in 0..count {
            let x = long * (k as f32 + 0.5) / count as f32;
            b.block(vec3(x, y, 0.0), vec3(12.0, STRIP, 15.0), paint::WOOD);
        }
    }
}
