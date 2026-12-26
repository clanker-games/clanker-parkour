//! The night line, once round and back into the hall: the deep one, that was never opened. Down a
//! shaft with a roll, over a black lake by what stands in it, and up again from wall to wall, floor
//! after floor, to a hole high in the hall's own wall. The wild one: nearly nothing on it waits
//! for a press that is late.

use super::*;

const LOOK: Look = Look {
    tiles: ('I', -10),
    stripe: ('B', 6),
    vault: ('c', 0),
    floor: ('I', -4),
    light: Color::hex(0x9c_c0_ff),
    paint: paint::BLUE,
    rails: false,
};

/// Where it falls away.
const SHAFT: Size = Size { half: 28.0, wall: 60.0, high: 104.0 };
/// The cave with the lake in it, and how far down that is.
const CAVE: Size = Size { half: 52.0, wall: 40.0, high: 88.0 };
const LAKE: f32 = 70.0;
/// Where it goes up between walls, and the last of it.
const TALL: Size = Size { half: 24.0, wall: 48.0, high: 80.0 };
const SMALL: Size = Size { half: 13.0, wall: 20.0, high: 27.0 };
const LANE: f32 = 130.0;
const RISE: f32 = 22.0;

pub(super) fn build(works: &mut Works) {
    let way = Vec2::from_angle(hall::NIGHT);
    let at = HALL + (way * hall::OUT).at_height(0.0);
    let mut dig = Dig::new(works, LOOK, at, hall::NIGHT, hall::SIZE);
    let n = &mut dig;
    n.begins(vec3(-76.0, 0.0, 0.0));
    n.leg(Go::Run, vec3(6.0, 0.0, 0.0));

    // Down the shaft.
    n.size(SHAFT);
    n.go(36.0);
    n.step(-70.0);
    n.leg(Go::Roll, vec3(66.0, 0.0, 0.0));
    n.go(74.0);
    n.size(hall::SIZE);
    n.bend(60.0, 92.0, 0.0);

    // Over the lake: two pillars, a beam, and what is left of the wall.
    n.size(CAVE);
    n.deep(LAKE);
    n.go(30.0);
    n.lake();
    n.go(384.0);
    n.under(Under::Floor);
    n.leg(Go::Along, vec3(18.0, 0.0, 0.0));
    n.go(40.0);
    n.size(hall::SIZE);
    n.leg(Go::Run, vec3(6.0, 0.0, 0.0));
    n.bend(-180.0, 55.0, 24.0);

    // Up from wall to wall, three floors.
    for k in 0..3 {
        if k == 0 {
            n.size(TALL);
            n.go(16.0);
        }
        n.lane(0.0, LANE, RISE);
        n.go(LANE);
        n.step(RISE);
        n.leg(Go::Between, vec3(12.0, 0.0, 0.0));
        n.go(40.0);
        n.leg(Go::Run, vec3(-6.0, 0.0, 0.0));
    }
    n.size(hall::SIZE);
    n.leg(Go::Run, vec3(4.0, 0.0, 0.0));
    let left = HALL.x - n.place(Vec3::ZERO).x - 90.0;
    n.go(left);
    let up = HALL.z + hall::GALLERY - n.place(Vec3::ZERO).z;
    n.bend(-90.0, 90.0, up);

    // Out of the wall, high over the hall, and down into the middle of it.
    n.size(SMALL);
    let left = n.place(Vec3::ZERO).y - HALL.y - hall::OUT + 8.0;
    n.go(left);
    n.leg(Go::Run, vec3(-8.0, 0.0, 0.0));
    n.leg(Go::Leap, vec3(76.0, 0.0, -hall::GALLERY));
    n.race("the night line", Level::Wild);
    dig.done();
}

impl Dig<'_> {
    /// The lake, from where the dig is on, and what stands in it to get over it by.
    fn lake(&mut self) {
        self.under(Under::Trench(LAKE, true));
        let half = self.size.half;
        let mut b = self.b();
        for (x, y, long) in [(83.0, 0.0, 26.0), (179.0, 6.0, 26.0)] {
            b.block(vec3(x, y, -LAKE), vec3(long, 20.0, LAKE - 3.0), paint::SLATE);
            b.block(vec3(x, y, -3.0), vec3(long + 2.0, 22.0, 3.0), paint::CONCRETE);
        }
        // A beam from the second one on, to a third.
        b.block(vec3(222.0, 6.0, -3.0), vec3(62.0, 5.0, 3.0), paint::ORANGE);
        b.block(vec3(262.0, 4.0, -LAKE), vec3(20.0, 22.0, LAKE - 3.0), paint::SLATE);
        b.block(vec3(262.0, 4.0, -3.0), vec3(22.0, 24.0, 3.0), paint::CONCRETE);
        // Boards on posts along the last of it.
        b.block(vec3(326.0, 14.0, -20.0), vec3(84.0, 4.0, 62.0), paint::WHITE);
        for x in [290.0, 326.0, 362.0] {
            b.block(vec3(x, 18.0, -LAKE), vec3(4.0, 4.0, LAKE + 40.0), paint::SLATE);
        }
        for k in 0..3 {
            b.seen(vec3(298.0 + 28.0 * k as f32, 11.9, 4.0), vec3(22.0, 0.4, 24.0), [paint::BLUE, paint::TEAL, paint::BLUE][k]);
        }
        // Who fell in climbs out at either end.
        let holds = |b: &mut Build, x: f32, out: f32| {
            for y in [-half + 16.0, half - 16.0] {
                b.rungs(vec3(x, y, -LAKE), out, 14.0, (0..5).map(|k| 21.0 + 10.0 * k as f32), paint::GOLD);
            }
        };
        holds(&mut b, 0.0, 0.0);
        holds(&mut b, 384.0, std::f32::consts::PI);
        self.leg(Go::Leap, vec3(83.0, 0.0, 0.0));
        self.leg(Go::Leap, vec3(179.0, 6.0, 0.0));
        self.leg(Go::Run, vec3(258.0, 6.0, 0.0));
    }
}
