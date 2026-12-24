//! Home: the loft at the east end of the street where everyone starts, one for the whole
//! crew. A big open door to the road, windows to go out by, a bed for each, somewhere to
//! sit, a mirror to change clothes at and a computer that goes to the training places. A
//! hatch over the beds is the way up to the roof.
//!
//! It is a part of the town like any house, [`build`] called by `src/town.rs`, so its
//! ledges are found and `tests/areas.rs` goes over it with the street. What is only seen
//! in it is [`dress`], and what lights up [`draw`]. `docs/home.md` has the rest.

use engine::prelude::*;

use crate::build::Maker;
use crate::town::{Part, paint};

/// The middle of its front wall, on the ground: x to the right of one who looks out of it,
/// which is the way the road goes, and y back into it.
const AT: Vec3 = vec3(306.0, -58.0, 0.0);
/// How far its walls go to each side and back, and how thick they are.
const WIDE: f32 = 52.0;
const DEEP: f32 = 68.0;
const THICK: f32 = 4.0;
/// Its ceiling and its roof.
const CEILING: f32 = 42.0;
pub const ROOF: f32 = 46.0;
/// The floor with the beds: from the west wall to here, from here back, and how high.
const LOFT: (f32, f32, f32) = (-16.0, 34.0, 22.0);
/// The hatch in the roof over it.
const HATCH: ((f32, f32), (f32, f32)) = ((-29.0, -17.0), (46.0, 62.0));
/// The door to the road.
const DOOR: ((f32, f32), f32) = ((-12.0, 20.0), 26.0);

/// How near one has to be to use something here.
const NEAR: f32 = 13.0;

/// What can be used here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Thing {
    Mirror,
    Computer,
}

impl Thing {
    pub const ALL: [Thing; 2] = [Thing::Mirror, Thing::Computer];

    /// Where one stands who uses it, and the way they look then.
    pub fn stand(self) -> (Vec3, f32) {
        use std::f32::consts::{FRAC_PI_2, PI};
        match self {
            Thing::Mirror => (place(vec3(29.0, 50.0, 0.0)), -FRAC_PI_2),
            Thing::Computer => (place(vec3(-31.0, 49.0, 0.0)), PI),
        }
    }

    /// Where it is itself, for a mark over it.
    pub fn middle(self) -> Vec3 {
        match self {
            Thing::Mirror => place(vec3(29.0, 63.0, 25.0)),
            Thing::Computer => place(vec3(-41.0, 49.0, 17.5)),
        }
    }

    /// What is in reach of one who stands at `at`.
    pub fn near(at: Vec3) -> Option<Thing> {
        Thing::ALL.into_iter().find(|thing| (thing.stand().0 - at).length() < NEAR)
    }
}

/// A place in the home as one in the town.
pub fn place(at: Vec3) -> Vec3 {
    AT + vec3(at.x, -at.y, at.z)
}

/// Whether `at` is inside it.
pub fn inside(at: Vec3) -> bool {
    let (x, y) = (at.x - AT.x, AT.y - at.y);
    x.abs() < WIDE && (0.0..DEEP).contains(&y) && (-1.0..ROOF).contains(&at.z)
}

/// Where a seat starts: side by side in the middle, looking out of the door.
pub fn slot(seat: usize) -> (Vec3, f32) {
    let x = 4.0 + (seat as f32 - 1.5) * 8.0;
    (place(vec3(x, 36.0, 0.0)), std::f32::consts::FRAC_PI_2)
}

fn maker(parts: &mut Vec<Part>) -> Maker<'_> {
    Maker { parts, at: AT, flip: -1.0, tag: "home" }
}

/// What stands: walls, floors, and all in it that feet and hands meet.
pub fn build(parts: &mut Vec<Part>) {
    let mut m = maker(parts);
    let (inner, back) = (WIDE - THICK, DEEP - THICK);
    let walls = (0.0, ROOF);
    let door = (DOOR.0, (0.0, DOOR.1));
    m.wall((-WIDE, WIDE), (0.0, THICK), walls, &[((-46.0, -26.0), (9.0, 26.0)), door, ((29.0, 46.0), (9.0, 26.0))], paint::WHITE);
    m.wall((-WIDE, WIDE), (back, DEEP), walls, &[], paint::WHITE);
    m.wall((-WIDE, -inner), (THICK, back), walls, &[((14.0, 28.0), (9.0, 26.0))], paint::WHITE);
    m.wall((inner, WIDE), (THICK, back), walls, &[((44.0, 58.0), (24.0, 40.0))], paint::WHITE);
    // The ceiling, round the hatch.
    let (x, y) = HATCH;
    let over = (CEILING, ROOF);
    m.block((-inner, inner), (THICK, y.0), over, paint::CONCRETE);
    m.block((-inner, x.0), (y.0, back), over, paint::CONCRETE);
    m.block((x.1, inner), (y.0, back), over, paint::CONCRETE);
    m.block(x, (y.1, back), over, paint::CONCRETE);
    // A low wall round the roof, with a gap over the door to run off by.
    let low = (ROOF, ROOF + 5.0);
    m.wall((-WIDE, WIDE), (0.0, 1.6), low, &[((-14.0, 22.0), (ROOF, ROOF + 5.0))], paint::WHITE);
    m.block((-WIDE, WIDE), (DEEP - 1.6, DEEP), low, paint::WHITE);
    for x in [-WIDE, WIDE - 1.6] {
        m.block((x, x + 1.6), (1.6, DEEP - 1.6), low, paint::WHITE);
    }

    // Bands up the front, no more than a hop apart, and a box to step up from.
    m.block((-22.0, 26.0), (-6.0, 0.0), (26.0, 27.6), paint::GOLD);
    m.block((-WIDE - 1.6, WIDE + 1.6), (-1.6, 0.0), (35.4, 37.0), paint::TEAL);
    for (x0, x1) in [(-48.0, -24.0), (27.0, 48.0)] {
        m.block((x0, x1), (-1.8, 0.0), (7.6, 9.0), paint::TEAL);
        m.block((x0, x1), (-1.4, 0.0), (26.0, 27.6), paint::TEAL);
    }
    m.block((30.0, 42.0), (-16.0, -6.0), (0.0, 12.0), paint::WOOD);

    // The floor with the beds, on a post, and boxes up to it.
    let (edge, from, high) = LOFT;
    m.block((-inner, edge), (from, back), (high - 2.0, high), paint::WOOD);
    m.block((edge - 2.4, edge), (from, from + 2.4), (0.0, high - 2.0), paint::WOOD);
    m.block((-15.4, -4.0), (53.0, 63.6), (0.0, 12.0), paint::BAMBOO);
    // A bed for each, low enough to step on, and a box under the hatch.
    for (k, color) in [paint::ORANGE, paint::BLUE, paint::LEAF, paint::TEAL].into_iter().enumerate() {
        let y = 35.4 + 7.2 * k as f32;
        m.block((-47.6, -31.0), (y, y + 6.0), (high, high + 1.4), paint::WOOD);
        m.block((-42.0, -31.4), (y + 0.3, y + 5.7), (high + 1.4, high + 3.0), color);
        m.block((-47.4, -42.0), (y + 0.3, y + 5.7), (high + 1.4, high + 3.0), paint::WHITE);
    }
    m.block((-27.6, -18.6), (52.0, 61.0), (high, high + 9.0), paint::BAMBOO);

    // Under it, the desk with the computer.
    m.block((-47.6, -38.6), (38.0, 60.0), (6.0, 7.4), paint::WOOD);
    for y in [38.6, 58.0] {
        m.block((-47.0, -39.4), (y, y + 1.4), (0.0, 6.0), paint::WOOD);
    }
    m.block((-46.6, -45.0), (41.0, 57.0), (8.6, 17.2), paint::ROAD);

    // To sit: a long sofa by the wall and a short one across from the road, for four and more.
    m.block((36.6, 47.6), (10.0, 40.0), (0.0, 6.6), paint::TEAL);
    m.block((44.6, 47.8), (10.0, 40.0), (6.6, 13.0), paint::TEAL);
    for y in [7.6, 40.0] {
        m.block((36.6, 47.8), (y, y + 2.4), (0.0, 9.4), paint::TEAL);
    }
    m.block((23.0, 34.0), (5.0, 13.0), (0.0, 6.6), paint::GOLD);
    m.block((23.0, 34.0), (4.2, 6.6), (6.6, 13.0), paint::GOLD);
    m.block((25.0, 32.0), (20.0, 32.0), (0.0, 3.0), paint::WOOD);

    // A kitchen along the road's side.
    m.block((-47.6, -24.0), (4.2, 11.0), (0.0, 7.6), paint::SLATE);
    m.block((-47.8, -23.4), (4.0, 11.4), (7.6, 8.6), paint::BAMBOO);
    m.block((-47.8, -40.0), (29.0, 33.6), (0.0, 17.0), paint::ORANGE);

    // The mirror by the back wall, and a rail with what there is to wear.
    m.block((23.0, 35.0), (62.6, 64.0), (0.0, 21.0), paint::GOLD);
    m.block((5.0, 19.0), (57.0, 63.6), (0.0, 1.6), paint::WOOD);
    for x in [5.0, 18.0] {
        m.block((x, x + 1.0), (59.6, 60.6), (1.6, 15.6), paint::ROAD);
    }
    m.block((5.0, 19.0), (59.7, 60.5), (15.6, 16.6), paint::ROAD);
    m.block((38.0, 47.6), (57.0, 63.6), (0.0, 13.0), paint::WOOD);

    // On the roof, somewhere to sit and look down the street, and a house that is a sign.
    m.block((-44.0, -26.0), (8.0, 14.6), (ROOF, ROOF + 6.6), paint::ORANGE);
    m.block((-44.0, -26.0), (14.6, 17.4), (ROOF, ROOF + 12.0), paint::ORANGE);
}

/// What is only seen: rugs, pictures, plants, cups.
pub fn dress(parts: &mut Vec<Part>) {
    let mut m = maker(parts);
    let back = DEEP - THICK;
    m.seen((-48.0, 48.0), (THICK - 4.0, back), (-0.2, 0.3), paint::WOOD);
    m.seen((20.0, 46.0), (14.0, 40.0), (0.2, 0.55), paint::ORANGE);
    m.seen((22.0, 44.0), (16.0, 38.0), (0.2, 0.62), paint::WHITE);
    m.seen((-4.0, 12.0), (8.0, 28.0), (0.2, 0.5), paint::TEAL);
}

/// What gives light and moves, at a step of the game, for an eye at `eye`.
pub fn draw(d: &mut DrawList, eye: Vec3, tick: u32) {
    if (eye - AT).length() > 420.0 {
        return;
    }
    // The screen, and lines on it that come and go.
    let at = |x: f32, y: f32, z: f32| place(vec3(x, y, z));
    d.block(at(-44.9, 49.0, 12.9), vec3(0.3, 14.8, 7.4), Color::hex(0x1c_3c_48)).no_shadow().shine(1.0).tag("home", 1);
    for k in 0..5 {
        let long = 3.0 + ((k * 7 + tick / 45) % 5) as f32 * 1.7;
        let color = if k == tick / 60 % 5 { paint::GOLD } else { Color::hex(0x7f_d6_d0) };
        d.block(at(-44.7, 55.4 - long / 2.0, 15.4 - 1.25 * k as f32), vec3(0.2, long, 0.6), color).no_shadow().shine(1.0).tag("home", 2);
    }
}
