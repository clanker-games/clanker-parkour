//! The freight line: out of the end of the green one, round by a yard full of old trains and back
//! to where it began, for one go after another. A wild one that no one is stuck on: beside what is
//! quick there is always a way that is slower, so that friends who are not as good at it are
//! behind, and not out.

use super::*;

const LOOK: Look = Look {
    tiles: ('j', 0),
    stripe: ('c', 0),
    vault: ('g', 0),
    floor: ('K', -8),
    light: Color::hex(0xff_ec_d0),
    paint: paint::ROAD,
    rails: true,
};

/// Where wagons stand across the way, and the yard.
const WIDE: Size = Size { half: 46.0, wall: 32.0, high: 64.0 };
const YARD: Size = Size { half: 46.0, wall: 42.0, high: 78.0 };
const TALL: Size = Size { half: 24.0, wall: 48.0, high: 80.0 };
const DEEP: f32 = 19.0;
const LANE: f32 = 130.0;
const RISE: f32 = 22.0;
/// How far under the hall the yard is: it is lower than the stairs by the garage, which it goes
/// round behind.
const DOWN: f32 = 62.0;
/// Where it goes west, north and east again.
const OUT: f32 = -598.0;
const WEST: f32 = -700.0;
const BACK: f32 = -920.0;

/// Digs it from the wall `at` that is the end of the green line, seen by one who comes to that.
pub(super) fn build(works: &mut Works, (at, turn): (Vec3, f32)) {
    let from = at + (Vec2::from_angle(turn).perpendicular() * -green::ASIDE).at_height(0.0);
    let to = at + (Vec2::from_angle(turn).perpendicular() * green::ASIDE).at_height(0.0);
    let mut dig = Dig::new(works, LOOK, from, turn, hall::SIZE);
    let f = &mut dig;
    f.begins(vec3(36.0, 0.0, 0.0));
    let left = f.place(Vec3::ZERO).y - OUT - 100.0;
    f.go(left);
    f.leg(Go::Run, Vec3::ZERO);
    f.bend(-90.0, 100.0, -DOWN / 2.0);

    // West: under a wagon, and from post to post.
    f.size(WIDE);
    f.go(24.0);
    f.wagon(44.0);
    f.leg(Go::Under, vec3(78.0, 0.0, 0.0));
    f.go(100.0);
    f.posts(&[62.0, 144.0, 226.0], 314.0);
    f.go(30.0);
    f.size(hall::SIZE);
    let left = f.place(Vec3::ZERO).x - WEST - 110.0;
    f.go(left);
    f.bend(90.0, 110.0, -DOWN / 2.0);

    // North, head first.
    f.leg(Go::Run, vec3(8.0, 0.0, 0.0));
    f.hole(38.0, 10.0, 8.5);
    f.leg(Go::Dive, vec3(86.0, 0.0, 0.0));
    let left = f.place(Vec3::ZERO).y - BACK - 120.0;
    f.go(left);
    f.bend(90.0, 120.0, 0.0);

    // East, along the roofs of what stands in the yard.
    f.size(YARD);
    f.yard();
    f.go(520.0);
    f.size(hall::SIZE);
    let left = to.x - 110.0 - f.place(Vec3::ZERO).x;
    f.go(left);
    f.leg(Go::Run, Vec3::ZERO);
    f.bend(90.0, 110.0, 0.0);

    // South, under the stairs, and up between two walls to where it began.
    f.go(16.0);
    f.leg(Go::Run, vec3(-4.0, 0.0, 0.0));
    f.gap(69.0, DEEP, true);
    f.go(34.0);
    let left = -588.0 - f.place(Vec3::ZERO).y;
    f.slope(left, 32.0);
    f.size(TALL);
    f.go(16.0);
    f.leg(Go::Run, vec3(-6.0, 0.0, 0.0));
    f.lane(0.0, LANE, RISE);
    f.go(LANE);
    f.step(RISE);
    f.leg(Go::Between, vec3(12.0, 0.0, 0.0));
    f.go(28.0);
    f.size(hall::SIZE);
    let (left, up) = (to.y - f.place(Vec3::ZERO).y, to.z - f.place(Vec3::ZERO).z);
    f.slope(left, up);
    f.leg(Go::Run, vec3(-14.0, 0.0, 0.0));
    f.race("the freight line", Level::Wild);
    dig.done();
}

impl Dig<'_> {
    /// A wagon across all of the way, up on its wheels, to slide under.
    fn wagon(&mut self, x: f32) {
        let long = self.size.half * 2.0;
        let mut b = self.b();
        b.block(vec3(x, 0.0, UNDER), vec3(20.0, long, 24.0), paint::RED_ROCK);
        b.block(vec3(x, 0.0, UNDER + 24.0), vec3(18.0, long, 1.4), paint::SLATE);
        for face in [-10.1, 10.1] {
            b.seen(vec3(x + face, 0.0, UNDER), vec3(0.5, long, 2.0), paint::WHITE);
            for k in 0..5 {
                let y = -long / 2.0 + long * (k as f32 + 0.5) / 5.0;
                b.seen(vec3(x + face, y, UNDER + 2.0), vec3(0.8, 2.0, 21.0), paint::ROAD);
            }
        }
        for side in [-1.0, 1.0] {
            b.block(vec3(x, side * (long / 2.0 - 5.0), 0.0), vec3(14.0, 6.0, UNDER), paint::ROAD);
        }
    }

    /// Posts in a trench so long, to go over by, each by where it begins.
    fn posts(&mut self, posts: &[f32], long: f32) {
        const TOP: f32 = 26.0;
        let half = self.size.half;
        let mut b = self.b();
        for x in posts {
            let middle = x + TOP / 2.0;
            b.block(vec3(middle, 0.0, -DEEP), vec3(TOP - 3.0, 19.0, DEEP - 3.0), paint::SLATE);
            b.block(vec3(middle, 0.0, -3.0), vec3(TOP, 22.0, 3.0), paint::CONCRETE);
        }
        // Beside them it is dry, and by crates.
        let y = half - 10.0;
        b.block(vec3(long / 2.0, y, -DEEP), vec3(long + 2.0, 20.0, DEEP), paint::PLASTER);
        for k in 0..4 {
            b.block(vec3(long * (k as f32 + 0.5) / 4.0, y, 0.0), vec3(12.0, 20.0, 15.0), paint::WOOD);
        }
        self.leg(Go::Run, vec3(-6.0, 0.0, 0.0));
        for x in posts {
            self.leg(Go::Leap, vec3(x + 12.0, 0.0, 0.0));
        }
        self.under(Under::Trench(DEEP, true));
        self.go(long);
        self.under(Under::Floor);
        self.leg(Go::Leap, vec3(16.0, 0.0, 0.0));
    }

    /// Three rows of cars, four next to each other, with a ramp up to the first. On the left the
    /// gaps are as wide as one leaps, and on the right they are not, but there is something on
    /// the roofs. Who falls between two rows is on the ground, and up again by the boxes.
    fn yard(&mut self) {
        const TRACK: f32 = 22.0;
        let colors = [paint::RED_ROCK, paint::TEAL, paint::WHITE, paint::GOLD, paint::BRICK, paint::ORANGE];
        self.leg(Go::Run, vec3(6.0, 0.0, 0.0));
        let mut color = colors.into_iter().cycle();
        let (left, right) = ([80.0, 242.0, 404.0], [80.0, 232.0, 384.0]);
        let left_most = left;
        for (row, (left, right)) in left.into_iter().zip(right).enumerate() {
            for (k, x) in [left, left, right, right].into_iter().enumerate() {
                let y = TRACK * (k as f32 - 1.5);
                self.car(vec3(x + CAR.0 / 2.0, y, 0.0), 0.0, color.next().expect("it goes round"));
                if k >= 2 && row > 0 {
                    let mut b = self.b();
                    b.block(vec3(x + 52.0, y, ROOF), vec3(4.0, TRACK, 7.0), paint::SLATE);
                }
                if row > 0 && k % 3 == 0 {
                    self.boxes(x - 14.0, y);
                }
            }
        }
        let mut b = self.b();
        b.plank(vec3(10.0, 0.0, 0.0), vec3(80.0, 0.0, ROOF), 40.0, 2.0, paint::WOOD);
        for y in [-19.0, 19.0] {
            b.plank(vec3(10.0, y, 0.2), vec3(80.0, y, ROOF + 0.2), 2.0, 2.2, paint::GOLD);
        }
        let y = -TRACK / 2.0;
        for x in left_most {
            self.leg(if x < 100.0 { Go::Run } else { Go::Leap }, vec3(x + 13.0, y, ROOF));
            self.leg(Go::Run, vec3(x + 88.0, y, ROOF));
        }
    }
}
