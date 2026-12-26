//! The town's shapes that are no box, as code. `cargo run -q --example shapes`
//! writes them to `assets/town.mesh`, and a test fails when the file is not what
//! [`text`] gives. The town takes them from the assets, as it would any mesh.

use engine::prelude::*;

/// A round tower's sides, its radius and its height.
pub const TOWER: (usize, f32, f32) = (16, 24.0, 124.0);
/// The ring round a tower: its radius and how thick it is.
pub const RING: (f32, f32) = (25.6, 1.4);
/// A pitched roof, from its foot: length, width with the eaves, and rise.
pub const ROOF: (f32, f32, f32) = (76.0, 58.0, 18.0);
/// A water tank: its sides, radius and height, with a cone for a lid.
pub const TANK: (usize, f32, f32) = (12, 9.0, 16.0);

/// A boulder's shapes, each about 16 units from its middle to its side and as high
/// as said. The first three go in under their shoulder, so a runner hangs from
/// them, and the rest bulge out and are climbed over from below.
pub const BOULDERS: [(&str, f32); 7] = [
    ("boulder_a", 22.0), ("boulder_b", 18.0), ("boulder_c", 28.0), ("boulder_d", 20.0), ("boulder_e", 16.0),
    ("boulder_f", 25.0), ("boulder_g", 12.0),
];
/// Beds of rock to lay on one another, about 40 units from the middle to the side.
pub const BEDS: [&str; 4] = ["bed_a", "bed_b", "bed_c", "bed_d"];
/// The same beds of the pale rock by the sea.
pub const PALE: [&str; 4] = ["pale_a", "pale_b", "pale_c", "pale_d"];
pub const BED: f32 = 14.0;
/// A column of basalt: its radius and height, from its foot.
pub const COLUMN: (f32, f32) = (7.0, 60.0);
/// A log and a pipe lie along x on the ground, their length and radius.
pub const LOG: (f32, f32) = (90.0, 5.0);
pub const PIPE: (f32, f32) = (60.0, 6.0);
/// A limb goes out along x from its origin: its length, and its radius at either end.
pub const LIMB: (f32, f32, f32) = (44.0, 2.9, 1.9);
pub const TRUNK: (f32, f32) = (9.0, 74.0);
/// A dome: its radius and height.
pub const DOME: (f32, f32) = (18.0, 15.0);
/// Half a barrel: its length along x, its width and its rise.
pub const VAULT: (f32, f32, f32) = (44.0, 32.0, 9.0);
/// A heap of sand: its radius and height, a slope of 32 degrees.
pub const HEAP: (f32, f32) = (32.0, 20.0);
/// A boat's hull along x: its length, width and height.
pub const HULL: (f32, f32, f32) = (92.0, 28.0, 15.0);

/// The round garage, about the middle of its hole: the deck goes round and up from its first side
/// on, and everything else of it has the same corners.
pub struct Garage {
    /// How many sides a turn has.
    pub sides: usize,
    /// How many sides round from the way of x the deck begins.
    pub first: usize,
    /// How far it goes up a turn, how many turns there are and how thick it is.
    pub rise: f32,
    pub turns: usize,
    pub thick: f32,
    /// How far out the edge of the hole is, the face, and the wall across the lane from that.
    pub hole: f32,
    pub face: f32,
    pub wall: f32,
    /// How high the smooth face is, at the least. The wall across from it is two over that.
    pub high: f32,
    /// How high a low wall is over the deck.
    pub low: f32,
}

pub const GARAGE: Garage = Garage {
    sides: 48, first: 15, rise: 24.0, turns: 4, thick: 3.0, hole: 34.5, face: 100.0, wall: 112.0, high: 47.0, low: 7.5,
};

impl Garage {
    /// How high the deck of the first turn is at a side, or at a place between two.
    pub fn deck(&self, side: f32) -> f32 {
        side * self.rise / self.sides as f32
    }

    /// The way out from the middle at a side of the deck.
    pub fn way(&self, side: f32) -> Vec2 {
        Vec2::from_angle(std::f32::consts::TAU * (side + self.first as f32) / self.sides as f32)
    }

    /// A place on the deck, or `up` over it: so many turns and sides up it and so far out.
    pub fn on(&self, turn: usize, side: f32, far: f32, up: f32) -> Vec3 {
        (self.way(side) * far).at_height(self.rise * turn as f32 + self.deck(side) + up)
    }
}

/// A face's key, and how much lighter than it, in points of a hundred.
pub(crate) type Skin = (char, i32);

/// A key of a shape's own, the palette's it stands for, the turn of its hue and how
/// much lighter it is.
pub(crate) type Paint = (char, char, i32, i32);

/// A solid of a mesh file.
#[derive(Clone)]
pub(crate) struct Shape {
    pub name: &'static str,
    pub corners: Vec<Vec3>,
    pub faces: Vec<([usize; 3], Skin)>,
    /// Keys of its own that stand for one of the palette's, its hue turned by so many
    /// degrees and so much lighter.
    pub paints: Vec<Paint>,
}

/// To a hundredth, as the file has it.
fn tidy(v: Vec3) -> Vec3 {
    let tidy = |x: f32| (x * 100.0).round() / 100.0 + 0.0;
    vec3(tidy(v.x), tidy(v.y), tidy(v.z))
}

/// A shape by rings of as many corners each, from the lowest up, closed by a corner
/// under the first and one over the last. `skin` gives a face's by the ring it goes
/// up from, 0 for the bottom, and its place round it.
pub(crate) fn rings(name: &'static str, foot: Vec3, rings: &[Vec<Vec3>], top: Vec3, mut skin: impl FnMut(usize, usize) -> Skin) -> Shape {
    let sides = rings[0].len();
    let mut corners = vec![tidy(foot), tidy(top)];
    for ring in rings {
        assert_eq!(ring.len(), sides);
        corners.extend(ring.iter().copied().map(tidy));
    }
    let at = |ring: usize, k: usize| 2 + ring * sides + k % sides;
    let mut faces = Vec::new();
    for k in 0..sides {
        faces.push(([0, at(0, k + 1), at(0, k)], skin(0, k)));
        for ring in 1..rings.len() {
            let (a, b, c, d) = (at(ring - 1, k), at(ring - 1, k + 1), at(ring, k), at(ring, k + 1));
            faces.push(([a, b, d], skin(ring, k)));
            faces.push(([a, d, c], skin(ring, k)));
        }
        faces.push(([1, at(rings.len() - 1, k), at(rings.len() - 1, k + 1)], skin(rings.len(), k)));
    }
    Shape { name, corners, faces, paints: Vec::new() }
}

/// The way of corner `k` of `sides` round a ring, moved on by `off` of a side.
fn spoke(k: usize, sides: usize, off: f32) -> Vec2 {
    Vec2::from_angle(std::f32::consts::TAU * (k as f32 + off) / sides as f32)
}

/// A boulder: rough, no two sides alike, with a round top no steeper than feet
/// stand on and a shoulder where it turns down. `belly` and `shoulder` are how wide
/// it is at its widest and at the shoulder.
fn boulder(seed: u64, name: &'static str, high: f32, belly: f32, shoulder: f32) -> Shape {
    const SIDES: usize = 9;
    let mut rng = Rng::new(seed);
    // One shape seen from above for every ring, so the sides are faces of a stone
    // and not a crumpled sheet.
    let round: Vec<Vec2> = (0..SIDES)
        .map(|k| {
            let off = rng.range_f32(-0.18, 0.18);
            let far = 16.0 * rng.range_f32(0.88, 1.12);
            let way = spoke(k, SIDES, off);
            vec2(way.x * far * 1.08, way.y * far * 0.92)
        })
        .collect();
    let mut ring = |wide: f32, z: f32, rough: f32| -> Vec<Vec3> {
        (round.iter())
            .map(|at| {
                let wide = wide * rng.range_f32(1.0 - rough, 1.0 + rough);
                (*at * wide).at_height(z + high * rng.range_f32(-rough, rough) * 0.5)
            })
            .collect()
    };
    let all = [
        ring(belly * 0.86, -3.0, 0.02),
        ring(belly, high * 0.34, 0.06),
        ring(shoulder, high * 0.8, 0.05),
        ring(shoulder * 0.52, high * 0.95, 0.03),
    ];
    let mut shade = Rng::new(seed + 100);
    rings(name, vec3(0.0, 0.0, -3.0), &all, vec3(0.6, -0.4, high), |_, _| ('K', shade.range_i32(-4, 4)))
}

/// A bed of rock: a flat top and sides that go in a little under it.
fn bed(seed: u64, name: &'static str, key: char) -> Shape {
    const SIDES: usize = 12;
    let mut rng = Rng::new(seed);
    let round: Vec<Vec2> = (0..SIDES)
        .map(|k| spoke(k, SIDES, rng.range_f32(-0.2, 0.2)) * (40.0 * rng.range_f32(0.86, 1.1)))
        .collect();
    let ring = |wide: f32, z: f32| -> Vec<Vec3> { round.iter().map(|at| (*at * wide).at_height(z)).collect() };
    let all = [ring(0.93, 0.0), ring(0.95, BED * 0.55), ring(1.0, BED)];
    let mut shade = Rng::new(seed + 100);
    rings(name, Vec3::ZERO, &all, vec3(0.0, 0.0, BED), |ring, _| {
        (key, if ring == 3 { 6 } else { shade.range_i32(-5, 2) - if ring == 1 { 4 } else { 0 } })
    })
}

/// A beam of six or eight sides along x with a flat top, its middle line `z` high.
fn beam(name: &'static str, sides: usize, from: (f32, f32), to: (f32, f32), z: f32, key: char, end: char) -> Shape {
    let ring = |(x, radius): (f32, f32)| -> Vec<Vec3> {
        (0..sides).map(|k| {
            let at = spoke(k, sides, 0.5) * radius;
            // A flat side is on top: half a side is a corner's turn from it.
            let at = if sides == 6 { vec2(at.y, at.x) } else { at };
            vec3(x, at.x, at.y + z)
        }).collect()
    };
    let last = 2;
    rings(name, vec3(from.0, 0.0, z), &[ring(from), ring(to)], vec3(to.0, 0.0, z), |part, k| {
        (if part == 0 || part == last { end } else { key }, (k as i32 % 3 - 1) * 2)
    })
}

fn trunk() -> Shape {
    let ring = |radius: f32, z: f32| -> Vec<Vec3> { (0..8).map(|k| (spoke(k, 8, 0.0) * radius).at_height(z)).collect() };
    let (radius, high) = TRUNK;
    let all = [ring(radius * 1.35, -2.0), ring(radius, 9.0), ring(radius * 0.85, high * 0.6), ring(radius * 0.6, high)];
    rings("trunk", vec3(0.0, 0.0, -2.0), &all, vec3(0.0, 0.0, high), |_, k| ('W', (k as i32 % 3 - 1) * 3))
}

/// A clump of leaves, 20 from its middle to its side. Nothing stands on it.
fn leaves(seed: u64, name: &'static str) -> Shape {
    let mut rng = Rng::new(seed);
    let mut ring = |radius: f32, z: f32| -> Vec<Vec3> {
        (0..7).map(|k| (spoke(k, 7, rng.range_f32(-0.2, 0.2)) * (radius * rng.range_f32(0.85, 1.15))).at_height(z + rng.range_f32(-1.5, 1.5))).collect()
    };
    let all = [ring(13.0, -7.0), ring(20.0, 0.0), ring(12.0, 8.0)];
    let mut shade = Rng::new(seed + 100);
    rings(name, vec3(0.0, 0.0, -10.0), &all, vec3(0.0, 0.0, 12.0), |ring, _| ('L', ring as i32 * 3 - 6 + shade.range_i32(-3, 3)))
}

fn dome() -> Shape {
    let (radius, high) = DOME;
    let ring = |share: f32| -> Vec<Vec3> {
        let (up, out) = trig::sin_cos(share * std::f32::consts::FRAC_PI_2);
        (0..12).map(|k| (spoke(k, 12, 0.5) * (radius * out)).at_height(high * up)).collect()
    };
    rings("dome", Vec3::ZERO, &[ring(0.0), ring(0.3), ring(0.58), ring(0.82)], vec3(0.0, 0.0, high), |_, _| ('B', 0))
}

fn vault() -> Shape {
    let (long, wide, rise) = VAULT;
    // Its section, from one side over the top to the other, and the foot.
    let section: Vec<Vec2> = (0..=6)
        .map(|k| {
            let (sin, cos) = trig::sin_cos(std::f32::consts::PI * k as f32 / 6.0);
            vec2(cos * wide / 2.0, sin * rise)
        })
        .collect();
    let ring = |x: f32| -> Vec<Vec3> { section.iter().map(|at| vec3(x, at.x, at.y)).collect() };
    rings("vault", vec3(-long / 2.0, 0.0, 2.0), &[ring(-long / 2.0), ring(long / 2.0)], vec3(long / 2.0, 0.0, 2.0), |_, _| ('n', 0))
}

fn hull() -> Shape {
    let (long, wide, high) = (HULL.0 / 2.0, HULL.1 / 2.0, HULL.2);
    let ring = |share: f32, z: f32| -> Vec<Vec3> {
        [(1.0, 0.0), (0.62, 0.8), (0.1, 1.0), (-0.8, 1.0), (-1.0, 0.7), (-1.0, -0.7), (-0.8, -1.0), (0.1, -1.0), (0.62, -0.8)]
            .map(|(x, y)| vec3(x * long * share, y * wide * share, z))
            .to_vec()
    };
    rings("hull", Vec3::ZERO, &[ring(0.72, 0.0), ring(0.95, high * 0.6), ring(1.0, high)], vec3(0.0, 0.0, high), |ring, _| match ring {
        3 => ('W', 6),
        2 => ('V', 0),
        _ => ('O', 0),
    })
}

/// An upright shape of `sides` sides, its top drawn up to a point `lid` over it.
fn round(name: &'static str, sides: usize, radius: f32, height: f32, lid: f32, keys: [char; 2]) -> Shape {
    let mut corners = vec![vec3(0.0, 0.0, 0.0), vec3(0.0, 0.0, height + lid)];
    for k in 0..sides {
        let at = Vec2::from_angle(std::f32::consts::TAU * (k as f32 + 0.5) / sides as f32) * radius;
        // To a hundredth, as the file has it.
        let at = vec2((at.x * 100.0).round() / 100.0, (at.y * 100.0).round() / 100.0);
        corners.extend([at.at_height(0.0), at.at_height(height)]);
    }
    let mut faces = Vec::new();
    for k in 0..sides {
        let (a, b) = (2 + 2 * k, 2 + 2 * ((k + 1) % sides));
        faces.extend([
            ([0, b, a], (keys[0], 0)),
            ([1, a + 1, b + 1], (keys[1], 0)),
            ([a, b, b + 1], (keys[0], 0)),
            ([a, b + 1, a + 1], (keys[0], 0)),
        ]);
    }
    Shape { name, corners, faces, paints: Vec::new() }
}

fn roof() -> Shape {
    let (x, y, z) = (ROOF.0 / 2.0, ROOF.1 / 2.0, ROOF.2);
    let corners = vec![
        vec3(-x, -y, 0.0), vec3(x, -y, 0.0), vec3(x, y, 0.0), vec3(-x, y, 0.0),
        vec3(-x, 0.0, z), vec3(x, 0.0, z),
    ];
    let faces = vec![
        ([0, 1, 2], ('r', 0)), ([0, 2, 3], ('r', 0)),
        ([0, 1, 5], ('r', 0)), ([0, 5, 4], ('r', 0)),
        ([3, 2, 5], ('r', 0)), ([3, 5, 4], ('r', 0)),
        ([0, 3, 4], ('m', 0)), ([1, 2, 5], ('m', 0)),
    ];
    Shape { name: "roof", corners, faces, paints: Vec::new() }
}

/// What goes round the garage from side `from` of its deck to side `to`: `section` is its corners
/// at a side, each how far out and how high, from the inner of the top over the outer and the
/// foot, and `skin` the color of what goes from a corner to the next.
fn coil(name: &'static str, from: usize, to: usize, section: impl Fn(f32) -> Vec<Vec2>, skin: impl Fn(usize) -> Skin) -> Shape {
    let ring = |side: usize| -> Vec<Vec3> {
        let way = GARAGE.way(side as f32);
        section(side as f32).into_iter().map(|at| (way * at.x).at_height(at.y)).collect()
    };
    let middle = |ring: &[Vec3]| ring.iter().fold(Vec3::ZERO, |sum, at| sum + *at) * (1.0 / ring.len() as f32);
    let all: Vec<Vec<Vec3>> = (from..=to).map(ring).collect();
    let (foot, top) = (middle(&all[0]), middle(&all[all.len() - 1]));
    let caps = [0, all.len()];
    rings(name, foot, &all, top, |ring, k| if caps.contains(&ring) { skin(1) } else { skin(k) })
}

/// A wall round the garage with a band of a color along its top, `inner` and `outer` out.
fn banded(name: &'static str, (from, to): (usize, usize), (inner, outer): (f32, f32), color: char, high: impl Fn(f32) -> (f32, f32)) -> Shape {
    const BAND: f32 = 5.0;
    coil(name, from, to, |side| {
        let (foot, top) = high(side);
        [(inner, top), (outer, top), (outer, top - BAND), (outer, foot), (inner, foot), (inner, top - BAND)].map(|(far, z)| vec2(far, z)).to_vec()
    }, |k| match k {
        0 => (color, 6),
        1 | 5 => (color, 0),
        _ => ('i', 0),
    })
}

/// The parts of the round garage. A turn of the deck is one shape, and stands on the one below.
fn garage() -> Vec<Shape> {
    let g = GARAGE;
    let all = g.sides;
    // The deck goes a little into the wall that stands on its outer edge.
    let slab = |side: f32| {
        let (top, outer) = (g.deck(side), g.face - 1.0);
        vec![vec2(g.hole, top), vec2(outer, top), vec2(outer, top - g.thick), vec2(g.hole, top - g.thick)]
    };
    let deck = |k: usize| if k == 0 { ('h', 0) } else { ('g', 4) };
    // It is solid down to the ground until there is room to walk under it.
    let ramp = |side: f32| {
        let (top, inner) = (g.deck(side), g.hole + 1.0);
        vec![vec2(inner, top), vec2(g.face - 1.0, top), vec2(g.face - 1.0, -1.0), vec2(inner, -1.0)]
    };
    // The low walls by the hole, a hand's width back from its edge, by the turn they are on: its
    // number, its color and between which sides they stand.
    let mut shapes = vec![
        coil("garage_ramp", 0, HALL, ramp, deck),
        coil("garage_hall", HALL, all, slab, deck),
        coil("garage_deck", 0, all, slab, deck),
        banded("garage_low", (4, HALL), (g.hole, g.hole + 4.0), LEVELS[0], |side| (-1.0, g.deck(side) + g.low)),
    ];
    for &(name, turn, from, to) in &INNER {
        shapes.push(banded(name, (from, to), (g.hole + 2.0, g.hole + 4.0), LEVELS[turn], |side| (g.deck(side) - 0.5, g.deck(side) + g.low)));
    }
    for &(name, turn, from, to) in &OUTER {
        let foot = |side: f32| (g.deck(side) - g.thick - 0.6).max(g.high - g.rise * turn as f32);
        shapes.push(banded(name, (from, to), (g.face - 2.5, g.face), LEVELS[turn], |side| (foot(side), g.deck(side) + g.low)));
    }
    // The smooth face, up to where the second turn's low wall ends, and the wall across from it, each
    // with a stripe that goes all the way round over the ways in.
    let face = |side: f32| g.high.max(g.rise + g.deck(side) + g.low);
    for &(name, from, to, foot) in &FACE {
        shapes.push(banded(name, (from, to), (g.face - 2.5, g.face), LEVELS[1], |side| (foot, face(side))));
    }
    for &(name, from, to, foot) in &WALL {
        shapes.push(banded(name, (from, to), (g.wall, g.wall + 3.5), 'r', |_| (foot, g.high + 2.0)));
    }
    for (name, far) in [("paint_face", g.face), ("paint_wall", g.wall)] {
        shapes.push(coil(name, 0, all, |_| [(-0.2, 23.0), (0.2, 23.0), (0.2, 17.0), (-0.2, 17.0)].map(|(off, z)| vec2(far + off, z)).to_vec(), |_| ('V', 0)));
    }
    for &(name, from, to) in &PIPES {
        let pipe = |side: f32| [(0.0, 6.0), (1.4, 6.0), (1.4, 7.4), (0.0, 7.4)].map(|(off, down)| vec2(g.hole + off, g.deck(side) - down)).to_vec();
        shapes.push(coil(name, from, to, pipe, |_| ('I', 0)));
    }
    // What grows at the bottom of the hole.
    let round = |far: f32, z: f32| -> Vec<Vec3> { (0..24).map(|k| (spoke(k, 24, 0.5) * far).at_height(z)).collect() };
    shapes.push(rings("garage_garden", vec3(0.0, 0.0, -1.0), &[round(25.0, -1.0), round(25.0, 1.2)], vec3(0.0, 0.0, 1.4), |ring, k| {
        if ring == 2 { ('G', (k as i32 % 3 - 1) * 2) } else { ('g', 0) }
    }));
    shapes
}

/// Where the deck has room under it: from here on the first turn is a roof over the hall.
pub const HALL: usize = 36;
/// The color of each turn.
pub const LEVELS: [char; 4] = ['B', 'L', '3', 'O'];
/// The low walls by the hole and at the outer edge, each with the turn it is on and the sides it
/// goes from and to. Between them are the places to leap from.
pub const INNER: [(&str, usize, usize, usize); 12] = [
    ("garage_in_1", 0, 36, 48),
    ("garage_in_2a", 1, 0, 11), ("garage_in_2b", 1, 13, 35), ("garage_in_2c", 1, 37, 48),
    ("garage_in_3a", 2, 0, 5), ("garage_in_3b", 2, 7, 29), ("garage_in_3c", 2, 31, 48),
    ("garage_in_4a", 3, 0, 5), ("garage_in_4b", 3, 7, 29), ("garage_in_4c", 3, 31, 33), ("garage_in_4d", 3, 38, 41),
    ("garage_in_4e", 3, 47, 48),
];
pub const OUTER: [(&str, usize, usize, usize); 4] = [
    ("garage_out_3a", 2, 0, 33), ("garage_out_3b", 2, 34, 48), ("garage_out_4a", 3, 0, 33), ("garage_out_4b", 3, 34, 48),
];
/// Pipes along the edge of the hole under a deck, in reach from the low wall below, and the sides
/// they go from and to: with them hands get from deck to deck.
pub const PIPES: [(&str, usize, usize); 2] = [("garage_pipe_a", 14, 17), ("garage_pipe_b", 44, 47)];
/// The smooth face and the wall across from it, each piece with the sides it goes from and to and
/// how high its foot is. A shape has room for no more than half of it.
pub const FACE: [(&str, usize, usize, f32); 4] = [
    ("garage_face_a", 0, 22, -1.0), ("garage_face_b", 22, 44, -1.0), ("garage_face_c", 44, 46, 16.0), ("garage_face_d", 46, 48, -1.0),
];
pub const WALL: [(&str, usize, usize, f32); 6] = [
    ("garage_wall_a", 46, 64, -1.0), ("garage_wall_b", 16, 17, 16.0), ("garage_wall_c", 17, 31, -1.0),
    ("garage_wall_d", 31, 32, 16.0), ("garage_wall_e", 32, 44, -1.0), ("garage_wall_f", 44, 46, 16.0),
];

fn all() -> Vec<Shape> {
    let mut all = vec![
        round("tower", TOWER.0, TOWER.1, TOWER.2, 0.0, ['m', 'h']),
        round("ring", TOWER.0, RING.0, RING.1, 0.0, ['h', 'h']),
        roof(),
        round("tank", TANK.0, TANK.1, TANK.2, 5.0, ['w', 'w']),
        round("column", 6, COLUMN.0, COLUMN.1, 0.0, ['I', 'I']),
        round("heap", 12, HEAP.0, 0.4, HEAP.1 - 0.4, ['S', 'S']),
        round("cone", 12, 21.0, 0.4, 16.0, ['W', 'W']),
        boulder(1, BOULDERS[0].0, BOULDERS[0].1, 0.84, 1.0),
        boulder(2, BOULDERS[1].0, BOULDERS[1].1, 0.86, 1.02),
        boulder(3, BOULDERS[2].0, BOULDERS[2].1, 0.85, 0.98),
        boulder(4, BOULDERS[3].0, BOULDERS[3].1, 1.06, 0.88),
        boulder(5, BOULDERS[4].0, BOULDERS[4].1, 1.1, 0.95),
        boulder(6, BOULDERS[5].0, BOULDERS[5].1, 1.02, 0.9),
        boulder(7, BOULDERS[6].0, BOULDERS[6].1, 1.08, 1.0),
        bed(11, BEDS[0], 'R'),
        bed(15, PALE[0], 'S'),
        bed(12, BEDS[1], 'R'),
        bed(16, PALE[1], 'S'),
        bed(13, BEDS[2], 'R'),
        bed(17, PALE[2], 'S'),
        bed(14, BEDS[3], 'R'),
        bed(18, PALE[3], 'S'),
        beam("log", 8, (-LOG.0 / 2.0, LOG.1), (LOG.0 / 2.0, LOG.1 * 0.8), LOG.1 * 0.92, 'W', 'Y'),
        beam("pipe", 8, (-PIPE.0 / 2.0, PIPE.1), (PIPE.0 / 2.0, PIPE.1), PIPE.1 * 0.92, 'I', 'b'),
        beam("limb", 6, (0.0, LIMB.1), (LIMB.0, LIMB.2), 0.0, 'W', 'Y'),
        trunk(),
        leaves(21, "leaves_a"),
        leaves(22, "leaves_b"),
        dome(),
        vault(),
        hull(),
    ];
    all.extend(garage());
    all
}

/// The mesh file.
pub fn text() -> String {
    let head = "# The town's shapes that are no box, each a solid of a scene. Written by\n\
                # `cargo run -q --example shapes` from src/shapes.rs: change that.\n";
    written(head, all())
}

/// Shapes as the text of a mesh file, under `head`.
pub(crate) fn written(head: &str, shapes: Vec<Shape>) -> String {
    let mut out = String::from(head);
    for shape in shapes {
        out += &format!("\nsolid {}\n", shape.name);
        for (index, at) in shape.corners.iter().enumerate() {
            out += &format!("corner c{index} {} {} {}\n", at.x, at.y, at.z);
        }
        for ([a, b, c], (key, light)) in shape.faces {
            let (key, hue, light) = (shape.paints.iter().find(|paint| paint.0 == key))
                .map_or((key, 0, light), |&(_, of, hue, more)| (of, hue, light + more));
            let nudge = if light == 0 && hue == 0 { String::new() } else { format!(" nudge {hue} {light}") };
            out += &format!("triangle c{a} c{b} c{c} {key}{nudge}\n");
        }
    }
    out
}
