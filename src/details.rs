//! The small things that are only seen, as shapes: grass and flowers, doors, awnings
//! and washing, clouds, gulls and boats. `cargo run -q --example shapes` writes them to
//! `assets/details.mesh`, and a test fails when the file is not what [`text`] gives.
//! [`crate::dress`] sets them out, and nothing here is ever run into or held.
//!
//! What is on a wall is made with x out of the wall, y along it and z up from its foot.
//! The rest stands on its foot. A flat thing is one side of a sheet, a hair over what
//! it lies on.

use engine::prelude::*;

use crate::geom::cross;
use crate::shapes::{GARAGE, Shape, Skin, written};

const TAU: f32 = std::f32::consts::TAU;

/// A shape as it is put together from closed pieces, each with no hollow in it.
struct Maker {
    name: &'static str,
    corners: Vec<Vec3>,
    faces: Vec<([usize; 3], Skin)>,
}

/// A face's color: a key of the palette and how much lighter.
const fn key(key: char, light: i32) -> Skin {
    (key, light)
}

fn way(angle: f32) -> Vec2 {
    Vec2::from_angle(angle)
}

impl Maker {
    fn new(name: &'static str) -> Maker {
        Maker { name, corners: Vec::new(), faces: Vec::new() }
    }

    /// A piece by its corners and faces, each turned to look away from its middle.
    fn piece(&mut self, corners: &[Vec3], faces: &[([usize; 3], Skin)]) {
        let first = self.corners.len();
        let sum = corners.iter().fold(Vec3::ZERO, |sum, at| sum + *at);
        let middle = sum * (1.0 / corners.len() as f32);
        for &([a, b, c], skin) in faces {
            let normal = cross(corners[b] - corners[a], corners[c] - corners[a]);
            let out = normal.dot(corners[a] - middle) >= 0.0;
            self.faces.push((if out { [first + a, first + b, first + c] } else { [first + a, first + c, first + b] }, skin));
        }
        self.corners.extend(corners.iter().map(|at| at.map_hundredths()));
    }

    /// Rings of as many corners each, one after another, closed at both ends.
    fn stack(&mut self, rings: &[Vec<Vec3>], skin: impl Fn(usize, usize) -> Skin) {
        let sides = rings[0].len();
        let corners: Vec<Vec3> = rings.iter().flatten().copied().collect();
        let mut faces = Vec::new();
        for ring in 1..rings.len() {
            for k in 0..sides {
                let (a, b) = ((ring - 1) * sides + k, (ring - 1) * sides + (k + 1) % sides);
                faces.push(([a, b, b + sides], skin(ring, k)));
                faces.push(([a, b + sides, a + sides], skin(ring, k)));
            }
        }
        let last = (rings.len() - 1) * sides;
        for k in 1..sides - 1 {
            faces.push(([0, k, k + 1], skin(0, k)));
            faces.push(([last, last + k, last + k + 1], skin(rings.len(), k)));
        }
        self.piece(&corners, &faces);
    }

    /// A box from corner to corner.
    fn cube(&mut self, low: Vec3, high: Vec3, skin: Skin) {
        let ring = |z: f32| vec![vec3(low.x, low.y, z), vec3(high.x, low.y, z), vec3(high.x, high.y, z), vec3(low.x, high.y, z)];
        self.stack(&[ring(low.z), ring(high.z)], |_, _| skin);
    }

    /// A box by the middle of its foot.
    fn block(&mut self, foot: Vec3, size: Vec3, skin: Skin) {
        let half = vec3(size.x / 2.0, size.y / 2.0, 0.0);
        self.cube(foot - half, foot + half + vec3(0.0, 0.0, size.z), skin);
    }

    /// A box on a wall: as deep, from y to y and from z to z.
    fn panel(&mut self, out: (f32, f32), y: (f32, f32), z: (f32, f32), skin: Skin) {
        self.cube(vec3(out.0, y.0, z.0), vec3(out.1, y.1, z.1), skin);
    }

    /// A rod of `sides` from `a` to `b`, thinner or wider at its end.
    fn rod(&mut self, a: Vec3, b: Vec3, radii: (f32, f32), sides: usize, skin: Skin) {
        let along = (b - a) * (1.0 / (b - a).length());
        let aside = if along.z.abs() > 0.8 { vec3(1.0, 0.0, 0.0) } else { vec3(0.0, 0.0, 1.0) };
        let u = cross(along, aside);
        let u = u * (1.0 / u.length());
        let v = cross(along, u);
        let ring = |at: Vec3, radius: f32| -> Vec<Vec3> {
            (0..sides).map(|k| {
                let round = way(TAU * (k as f32 + 0.5) / sides as f32) * radius;
                at + u * round.x + v * round.y
            }).collect()
        };
        self.stack(&[ring(a, radii.0), ring(b, radii.1)], |_, _| skin);
    }

    /// A blade of grass, a thorn, a stem: three sides that meet at its tip.
    fn blade(&mut self, foot: Vec3, tip: Vec3, wide: f32, skin: Skin) {
        let lean = (tip - foot).ground().angle();
        let at = |turn: f32| foot + (way(lean + turn) * (wide * 0.6)).at_height(0.0);
        let corners = [at(1.4), at(-1.4), at(3.1), tip];
        let light = |more| (skin.0, skin.1 + more);
        self.piece(&corners, &[([0, 1, 3], light(3)), ([1, 2, 3], light(-3)), ([2, 0, 3], light(0))]);
    }

    /// A round thing, as wide each way as `size` says from its middle.
    fn ball(&mut self, middle: Vec3, size: Vec3, sides: usize, off: f32, skin: Skin) {
        let ring = |wide: f32, z: f32| -> Vec<Vec3> {
            (0..sides).map(|k| {
                let round = way(TAU * k as f32 / sides as f32 + off) * wide;
                middle + vec3(round.x * size.x, round.y * size.y, z * size.z)
            }).collect()
        };
        self.stack(&[ring(0.5, -0.8), ring(1.0, -0.1), ring(0.62, 0.72)], |ring, k| (skin.0, skin.1 + ring as i32 * 2 - 3 + (k % 3) as i32));
    }

    /// A flower's head or a berry: a small round thing of eight sides.
    fn bead(&mut self, middle: Vec3, size: Vec3, skin: Skin) {
        let at = |x: f32, y: f32, z: f32| middle + vec3(x * size.x, y * size.y, z * size.z);
        let corners = [at(1.0, 0.0, 0.0), at(0.0, 1.0, 0.0), at(-1.0, 0.0, 0.0), at(0.0, -1.0, 0.0), at(0.0, 0.0, 1.0), at(0.0, 0.0, -1.0)];
        let faces: Vec<([usize; 3], Skin)> = (0..4).flat_map(|k| [([k, (k + 1) % 4, 4], (skin.0, skin.1 + k as i32)), ([k, (k + 1) % 4, 5], (skin.0, skin.1 - 5))]).collect();
        self.piece(&corners, &faces);
    }

    /// A sheet that faces up, from its middle to each of its corners.
    fn sheet(&mut self, middle: Vec3, round: &[Vec3], skin: impl Fn(usize) -> Skin) {
        let first = self.corners.len();
        self.corners.push(middle.map_hundredths());
        self.corners.extend(round.iter().map(|at| at.map_hundredths()));
        for k in 0..round.len() {
            let (a, b) = (first + 1 + k, first + 1 + (k + 1) % round.len());
            let normal = cross(self.corners[a] - self.corners[first], self.corners[b] - self.corners[first]);
            self.faces.push((if normal.z >= 0.0 { [first, a, b] } else { [first, b, a] }, skin(k)));
        }
    }

    /// A sheet on a wall, by its corners' places along and up it.
    fn paint(&mut self, corners: &[(f32, f32)], out: f32, skin: Skin) {
        let first = self.corners.len();
        self.corners.extend(corners.iter().map(|&(y, z)| vec3(out, y, z).map_hundredths()));
        for k in 1..corners.len() - 1 {
            let (a, b) = (self.corners[first + k] - self.corners[first], self.corners[first + k + 1] - self.corners[first]);
            self.faces.push((if cross(a, b).x >= 0.0 { [first, first + k, first + k + 1] } else { [first, first + k + 1, first + k] }, skin));
        }
    }

    fn square(&mut self, y: (f32, f32), z: (f32, f32), out: f32, skin: Skin) {
        self.paint(&[(y.0, z.0), (y.1, z.0), (y.1, z.1), (y.0, z.1)], out, skin);
    }

    /// A stroke of paint on a wall.
    fn stroke(&mut self, a: (f32, f32), b: (f32, f32), wide: f32, out: f32, skin: Skin) {
        let along = vec2(b.0 - a.0, b.1 - a.1).normalized() * (wide / 2.0);
        let side = along.perpendicular();
        let at = |p: (f32, f32), l: f32, s: f32| (p.0 + along.x * l + side.x * s, p.1 + along.y * l + side.y * s);
        self.paint(&[at(a, -1.0, -1.0), at(b, 1.0, -1.0), at(b, 1.0, 1.0), at(a, -1.0, 1.0)], out, skin);
    }

    /// Turned round, left for right.
    fn mirrored(mut self) -> Maker {
        for at in &mut self.corners {
            at.y = -at.y;
        }
        for (corners, _) in &mut self.faces {
            corners.swap(1, 2);
        }
        self
    }

    fn done(self) -> Shape {
        assert!(self.corners.len() <= 256 && self.faces.len() <= 512, "`{}` is more than a mesh may be", self.name);
        Shape { name: self.name, corners: self.corners, faces: self.faces, paints: Vec::new() }
    }
}

trait Hundredths {
    fn map_hundredths(self) -> Self;
}

impl Hundredths for Vec3 {
    /// To a hundredth, as the file has it.
    fn map_hundredths(self) -> Vec3 {
        let tidy = |x: f32| (x * 100.0).round() / 100.0 + 0.0;
        vec3(tidy(self.x), tidy(self.y), tidy(self.z))
    }
}

/// A corner in a ring, somewhere near where it would be.
fn near(rng: &mut Rng, k: usize, sides: usize, far: f32, rough: f32) -> Vec2 {
    way(TAU * (k as f32 + rng.range_f32(-0.25, 0.25)) / sides as f32) * (far * rng.range_f32(1.0 - rough, 1.0 + rough))
}

// Plants.

/// A few tufts of grass near one another.
fn grass(seed: u64, name: &'static str, paint: Skin, high: f32) -> Shape {
    let (mut m, mut rng) = (Maker::new(name), Rng::new(seed));
    for _ in 0..3 {
        let at = way(rng.range_f32(0.0, TAU)) * rng.range_f32(1.0, 8.0);
        for k in 0..5 {
            let out = way(TAU * k as f32 / 5.0 + rng.range_f32(-0.4, 0.4));
            let tall = high * rng.range_f32(0.6, 1.1);
            m.blade((at + out * 0.4).at_height(-0.2), (at + out * rng.range_f32(0.8, 2.0)).at_height(tall), 0.8, (paint.0, paint.1 + rng.range_i32(-5, 6)));
        }
    }
    m.done()
}

fn flowers(seed: u64, name: &'static str, heads: [Skin; 2]) -> Shape {
    let (mut m, mut rng) = (Maker::new(name), Rng::new(seed));
    for k in 0..7 {
        let at = way(rng.range_f32(0.0, TAU)) * rng.range_f32(0.5, 6.5);
        let top = (at + way(rng.range_f32(0.0, TAU)) * 0.5).at_height(rng.range_f32(1.8, 3.4));
        m.blade(at.at_height(-0.2), top, 0.5, key('L', 2));
        m.bead(top, vec3(0.95, 0.95, 0.55), heads[k % 2]);
        m.blade(at.at_height(-0.2), (at + way(k as f32) * 1.2).at_height(1.6), 0.9, key('G', -4));
    }
    m.done()
}

/// Fronds that go up, over and down.
fn fern(name: &'static str, count: usize, far: f32, high: f32, wide: f32, paint: Skin) -> Shape {
    let (mut m, mut rng) = (Maker::new(name), Rng::new(9));
    for k in 0..count {
        let out = way(TAU * k as f32 / count as f32 + rng.range_f32(-0.2, 0.2));
        let (far, high) = (far * rng.range_f32(0.85, 1.1), high * rng.range_f32(0.85, 1.15));
        let side = out.perpendicular() * wide;
        let light = paint.1 + rng.range_i32(-3, 3);
        let (foot, bend, tip) = (Vec3::ZERO, (out * (far * 0.55)).at_height(high), (out * far).at_height(high * 0.45));
        let keel = bend - vec3(0.0, 0.0, wide * 0.5);
        let (a, b) = (bend + side.at_height(0.0), bend - side.at_height(0.0));
        m.piece(&[foot, a, b, keel], &[([0, 1, 2], (paint.0, light + 3)), ([0, 1, 3], (paint.0, light - 4)), ([0, 2, 3], (paint.0, light - 4)), ([1, 2, 3], (paint.0, light - 4))]);
        m.piece(&[tip, a, b, keel], &[([0, 1, 2], (paint.0, light + 6)), ([0, 1, 3], (paint.0, light - 3)), ([0, 2, 3], (paint.0, light - 3)), ([1, 2, 3], (paint.0, light - 3))]);
    }
    m.done()
}

fn bush(seed: u64, name: &'static str, paint: Skin, dots: Option<Skin>) -> Shape {
    let (mut m, mut rng) = (Maker::new(name), Rng::new(seed));
    for k in 0..4 {
        let at = if k == 0 { Vec2::ZERO } else { way(k as f32 * 2.1 + 0.3) * rng.range_f32(3.0, 4.6) };
        let wide = if k == 0 { 4.6 } else { rng.range_f32(2.8, 3.8) };
        let size = vec3(wide, wide, wide * 0.85);
        m.ball(at.at_height(size.z * 0.7), size, 6, k as f32, (paint.0, paint.1 + rng.range_i32(-3, 3)));
        for j in 0..if dots.is_some() { 4 } else { 0 } {
            let out = way(j as f32 * 1.7 + k as f32) * (wide * 0.72);
            m.bead((at + out).at_height(size.z * 1.12), vec3(0.8, 0.8, 0.7), dots.unwrap_or(paint));
        }
    }
    m.done()
}

fn reeds() -> Shape {
    let (mut m, mut rng) = (Maker::new("reeds"), Rng::new(5));
    for k in 0..12 {
        let at = way(rng.range_f32(0.0, TAU)) * rng.range_f32(0.5, 5.0);
        let tip = (at + way(rng.range_f32(0.0, TAU)) * 1.4).at_height(rng.range_f32(8.0, 14.0));
        m.blade(at.at_height(-0.5), tip, 0.9, key('L', rng.range_i32(-2, 12)));
        if k % 4 == 0 {
            m.rod(tip - vec3(0.0, 0.0, 3.4), tip, (0.55, 0.5), 5, key('W', -8));
        }
    }
    m.done()
}

fn pebbles(seed: u64, name: &'static str, paint: Skin) -> Shape {
    let (mut m, mut rng) = (Maker::new(name), Rng::new(seed));
    for k in 0..6 {
        let at = way(rng.range_f32(0.0, TAU)) * rng.range_f32(0.5, 7.0);
        let wide = rng.range_f32(0.5, 1.7);
        m.ball(at.at_height(wide * 0.25), vec3(wide, wide * 0.8, wide * 0.6), 5, k as f32, (paint.0, paint.1 + rng.range_i32(-6, 5)));
    }
    m.done()
}

/// Stones set on one another by someone who came this way.
fn cairn() -> Shape {
    let mut m = Maker::new("cairn");
    let mut z = 0.0;
    for (k, wide) in [2.6, 2.1, 1.7, 1.1, 0.7].into_iter().enumerate() {
        let size = vec3(wide, wide * 0.85, wide * 0.42);
        m.ball(vec3(0.2 * (k % 2) as f32, 0.0, z + size.z * 0.8), size, 6, k as f32, key('K', 2 * (k % 3) as i32));
        z += size.z * 1.5;
    }
    m.done()
}

fn cactus() -> Shape {
    let mut m = Maker::new("cactus");
    let green = key('L', -4);
    let round = |at: Vec2, z: f32, wide: f32| -> Vec<Vec3> { (0..6).map(|k| (at + way(TAU * k as f32 / 6.0) * wide).at_height(z)).collect() };
    m.stack(&[round(Vec2::ZERO, -0.5, 1.5), round(Vec2::ZERO, 10.0, 1.9), round(Vec2::ZERO, 18.0, 1.6), round(Vec2::ZERO, 19.4, 0.7)], |_, k| (green.0, green.1 + (k % 2) as i32 * 6));
    for (side, low, high) in [(1.0, 7.0, 14.5), (-1.0, 9.5, 15.5)] {
        let elbow = vec3(side * 4.4, 0.0, low + 1.0);
        m.rod(vec3(side * 1.0, 0.0, low), elbow, (1.0, 1.15), 6, green);
        m.rod(elbow - vec3(0.0, 0.0, 0.8), elbow.ground().at_height(high), (1.15, 0.95), 6, key('L', 0));
        m.ball(elbow.ground().at_height(high + 0.2), vec3(0.8, 0.8, 0.6), 5, 0.0, key('O', 6));
    }
    m.done()
}

/// Leaves as thick as swords, round a middle.
fn agave(m: &mut Maker, z: f32, far: f32, paint: Skin) {
    for k in 0..9 {
        let out = way(TAU * k as f32 / 9.0 + (k % 2) as f32 * 0.2);
        let up = if k % 2 == 0 { 0.6 } else { 1.05 };
        m.blade((out * 0.5).at_height(z), (out * (far * (1.2 - up * 0.45))).at_height(z + far * up), 1.8, (paint.0, paint.1 + (k % 3) * 3));
    }
}

fn pot(name: &'static str, clay: Skin, plant: usize) -> Shape {
    let mut m = Maker::new(name);
    let round = |z: f32, wide: f32| -> Vec<Vec3> { (0..8).map(|k| (way(TAU * k as f32 / 8.0) * wide).at_height(z)).collect() };
    m.stack(&[round(0.0, 1.5), round(3.8, 2.4)], |ring, _| if ring == 2 { key('W', -14) } else { clay });
    m.stack(&[round(3.4, 2.75), round(4.4, 2.75)], |ring, _| if ring == 2 { key('W', -14) } else { (clay.0, clay.1 + 4) });
    match plant {
        0 => agave(&mut m, 4.2, 4.6, key('L', 4)),
        1 => {
            for k in 0..4 {
                let at = way(k as f32 * 1.7) * 1.5;
                m.ball(at.at_height(6.0 + (k % 2) as f32), vec3(2.0, 2.0, 1.9), 6, k as f32, key('L', 0));
                m.bead((at * 1.7).at_height(7.4), vec3(0.8, 0.8, 0.7), if k % 2 == 0 { key('O', 4) } else { key('V', 0) });
            }
        }
        _ => {
            m.rod(vec3(0.0, 0.0, 4.0), vec3(0.0, 0.0, 9.0), (0.5, 0.4), 5, key('W', 0));
            m.ball(vec3(0.0, 0.0, 11.5), vec3(3.1, 3.1, 3.0), 8, 0.0, key('L', 2));
        }
    }
    m.done()
}

fn palm() -> Shape {
    let mut m = Maker::new("palm");
    let round = |x: f32, z: f32, wide: f32| -> Vec<Vec3> { (0..6).map(|k| (way(TAU * k as f32 / 6.0) * wide + vec2(x, 0.0)).at_height(z)).collect() };
    let line = [(0.0, -1.0, 1.9), (0.4, 9.0, 1.35), (1.4, 22.0, 1.15), (3.0, 36.0, 1.0), (5.2, 50.0, 0.9)];
    let rings: Vec<Vec<Vec3>> = line.iter().map(|&(x, z, wide)| round(x, z, wide)).collect();
    m.stack(&rings, |ring, k| key('W', (ring % 2) as i32 * 6 + (k % 2) as i32 * 3));
    let crown = vec3(5.2, 0.0, 50.0);
    for k in 0..9 {
        let out = way(TAU * k as f32 / 9.0 + (k % 2) as f32 * 0.15);
        let (far, up) = if k % 3 == 0 { (15.0, 8.0) } else { (18.0, 4.5) };
        let side = (out.perpendicular() * 2.4).at_height(0.0);
        let bend = crown + (out * (far * 0.5)).at_height(up);
        let tip = crown + (out * far).at_height(up - 11.0);
        let keel = bend + vec3(0.0, 0.0, 1.4);
        let light = 2 * (k % 3);
        for (end, more) in [(crown, 0), (tip, 6)] {
            let drop = vec3(0.0, 0.0, -1.2);
            m.piece(&[end, bend + side + drop, bend - side + drop, keel], &[
                ([0, 1, 3], key('L', light + more + 3)), ([0, 2, 3], key('L', light + more - 2)),
                ([0, 1, 2], key('L', light - 8)), ([1, 2, 3], key('L', light)),
            ]);
        }
    }
    for k in 0..3 {
        m.ball(crown + (way(k as f32 * 2.1) * 1.5).at_height(-0.8), vec3(1.0, 1.0, 1.1), 5, 0.0, key('W', -8));
    }
    m.done()
}

/// A tall dark tree like a flame.
fn cypress() -> Shape {
    let mut m = Maker::new("cypress");
    let mut rng = Rng::new(8);
    m.rod(vec3(0.0, 0.0, -1.0), vec3(0.0, 0.0, 4.0), (0.9, 0.9), 5, key('W', -6));
    let mut ring = |wide: f32, z: f32| -> Vec<Vec3> { (0..7).map(|k| near(&mut rng, k, 7, wide, 0.12).at_height(z)).collect() };
    let rings = [ring(1.6, 2.4), ring(4.4, 9.0), ring(4.8, 18.0), ring(3.4, 30.0), ring(0.5, 43.0)];
    m.stack(&rings, |ring, k| key('L', -12 + ring as i32 * 2 + (k % 3) as i32 * 3));
    m.done()
}

fn pine() -> Shape {
    let (mut m, mut rng) = (Maker::new("pine"), Rng::new(18));
    m.rod(vec3(0.0, 0.0, -1.0), vec3(0.0, 0.0, 26.0), (2.0, 1.2), 6, key('W', -5));
    for (k, (z, wide, high)) in [(4.0, 14.0, 20.0), (16.0, 11.5, 18.0), (28.0, 8.5, 18.0)].into_iter().enumerate() {
        let low: Vec<Vec3> = (0..8).map(|j| near(&mut rng, j, 8, wide, 0.12).at_height(z - (j % 2) as f32 * 2.0)).collect();
        let top: Vec<Vec3> = (0..8).map(|j| (way(TAU * j as f32 / 8.0) * 0.5).at_height(z + high)).collect();
        m.stack(&[low, top], |ring, j| key('L', if ring == 0 { -16 } else { -9 + k as i32 * 3 + (j % 3) as i32 * 3 }));
    }
    m.done()
}

fn mushrooms() -> Shape {
    let mut m = Maker::new("mushrooms");
    for (k, (x, y, high)) in [(0.0, 0.0, 2.6), (1.9, 0.9, 1.7), (-0.9, 1.9, 1.3), (1.0, -1.8, 1.1)].into_iter().enumerate() {
        m.rod(vec3(x, y, -0.2), vec3(x, y, high), (0.4, 0.3), 5, key('V', -4));
        let round = |z: f32, wide: f32| -> Vec<Vec3> { (0..7).map(|k| (vec2(x, y) + way(TAU * k as f32 / 7.0) * wide).at_height(z)).collect() };
        let wide = high * 0.55;
        m.stack(&[round(high - 0.2, wide), round(high + wide * 0.45, wide * 0.65), round(high + wide * 0.7, 0.15)], |ring, j| if ring == 0 { key('V', -8) } else { key('O', -8 + ((j + k) % 3) as i32 * 4) });
    }
    m.done()
}

/// Leaves and twigs on the ground.
fn litter(seed: u64, name: &'static str, keys: [Skin; 3]) -> Shape {
    let (mut m, mut rng) = (Maker::new(name), Rng::new(seed));
    for k in 0..22 {
        let at = way(rng.range_f32(0.0, TAU)) * (13.0 * rng.range_f32(0.05, 1.0));
        let turn = rng.range_f32(0.0, TAU);
        let long = rng.range_f32(0.6, 1.2);
        let round = [(0.0, 1.0), (1.7, 0.6), (std::f32::consts::PI, 1.0), (4.6, 0.6)].map(|(a, far)| (at + way(turn + a) * (long * far)).at_height(0.2 + 0.05 * (k % 3) as f32));
        m.sheet(at.at_height(0.4), &round, |_| keys[k % 3]);
    }
    m.done()
}

/// A patch of one ground laid on another, its edge no straight line.
fn patch(seed: u64, name: &'static str, paint: Skin, second: Skin) -> Shape {
    let (mut m, mut rng) = (Maker::new(name), Rng::new(seed));
    const SIDES: usize = 14;
    let round: Vec<Vec2> = (0..SIDES).map(|k| near(&mut rng, k, SIDES, 20.0, 0.24)).collect();
    m.sheet(Vec3::ZERO, &round.iter().map(|at| at.at_height(0.0)).collect::<Vec<_>>(), |_| paint);
    // Scraps of it round its edge.
    for k in 0..6 {
        let at = way(k as f32 * 1.05 + 0.4) * rng.range_f32(23.0, 28.0);
        let wide = rng.range_f32(1.2, 3.0);
        let scrap: Vec<Vec3> = (0..6).map(|j| (at + near(&mut rng, j, 6, wide, 0.3)).at_height(0.0)).collect();
        m.sheet(at.at_height(0.0), &scrap, |_| if k % 2 == 0 { paint } else { second });
    }
    m.done()
}

// The sea and the sky.

/// 60 units of a shore along x: shallow water off it to the front, and foam where it
/// meets the land.
fn shore(seed: u64, name: &'static str) -> Shape {
    let (mut m, mut rng) = (Maker::new(name), Rng::new(seed));
    const STEPS: usize = 10;
    let mut edge = |far: f32, rough: f32| -> Vec<f32> {
        let first = far * 1.02;
        (0..=STEPS).map(|k| if k % STEPS == 0 { first } else { far + rng.range_f32(-rough, rough) }).collect()
    };
    let (shallow, inner, outer) = (edge(25.0, 6.0), edge(1.6, 1.0), edge(4.6, 1.5));
    let (break_in, break_out) = (edge(12.0, 1.6), edge(13.4, 1.6));
    let x = |k: usize| -30.0 + 60.0 * k as f32 / STEPS as f32;
    let mut strip = |from: &dyn Fn(usize) -> f32, to: &dyn Fn(usize) -> f32, z: f32, skin: Skin, skip: usize| {
        for k in (0..STEPS).filter(|k| skip == 0 || k % skip != skip - 1) {
            let round = [vec3(x(k), from(k), z), vec3(x(k + 1), from(k + 1), z), vec3(x(k + 1), to(k + 1), z), vec3(x(k), to(k), z)];
            let middle = (round[0] + round[2]) * 0.5;
            m.sheet(middle, &round, |_| skin);
        }
    };
    strip(&|_| -1.0, &|k| shallow[k], 0.0, key('A', 7), 0);
    strip(&|_| -1.0, &|k| shallow[k] * 0.5, 0.08, key('A', 13), 0);
    strip(&|k| inner[k] - 2.4, &|k| outer[k], 0.16, key('V', 0), 0);
    strip(&|k| break_in[k], &|k| break_out[k].max(break_in[k] + 0.5), 0.16, key('V', -2), 4);
    m.done()
}

/// Foam round something in the water, 10 from its middle.
fn foam() -> Shape {
    let (mut m, mut rng) = (Maker::new("foam"), Rng::new(31));
    const SIDES: usize = 14;
    let inner: Vec<Vec2> = (0..SIDES).map(|k| near(&mut rng, k, SIDES, 8.6, 0.05)).collect();
    let outer: Vec<Vec2> = (0..SIDES).map(|k| near(&mut rng, k, SIDES, 10.4, 0.1)).collect();
    let wide: Vec<Vec2> = (0..SIDES).map(|k| near(&mut rng, k, SIDES, 14.0, 0.14)).collect();
    for (from, to, z, skin) in [(&inner, &wide, 0.0, key('A', 9)), (&inner, &outer, 0.1, key('V', 0))] {
        for k in 0..SIDES {
            let j = (k + 1) % SIDES;
            let round = [from[k], from[j], to[j], to[k]].map(|at| at.at_height(z));
            m.sheet((round[0] + round[2]) * 0.5, &round, |_| skin);
        }
    }
    m.done()
}

fn cloud(seed: u64, name: &'static str) -> Shape {
    let (mut m, mut rng) = (Maker::new(name), Rng::new(seed));
    for k in 0..6 {
        let x = -62.0 + 25.0 * k as f32;
        let wide = [18.0, 28.0, 36.0, 32.0, 25.0, 16.0][k] * rng.range_f32(0.85, 1.15);
        let ring = |far: f32, z: f32| -> Vec<Vec3> {
            (0..9).map(|j| vec3(x, (k % 2) as f32 * 12.0 - 6.0, 0.0) + (way(TAU * j as f32 / 9.0 + k as f32) * far).at_height(z)).collect()
        };
        m.stack(&[ring(wide * 0.8, 0.0), ring(wide, wide * 0.22), ring(wide * 0.72, wide * 0.62), ring(wide * 0.25, wide * 0.82)], |ring, _| key('V', if ring == 0 { -6 } else { 4 }));
    }
    m.done()
}

/// A gull, its wings up or down.
fn gull(name: &'static str, up: f32) -> Shape {
    let mut m = Maker::new(name);
    m.rod(vec3(-2.0, 0.0, 0.0), vec3(1.7, 0.0, 0.1), (0.35, 0.65), 5, key('V', 4));
    m.blade(vec3(1.5, 0.0, 0.1), vec3(3.1, 0.0, 0.0), 0.7, key('3', 0));
    for side in [-1.0, 1.0] {
        let bend = vec3(0.5, side * 3.0, up);
        let tip = vec3(-1.2, side * 7.0, up * 0.5);
        m.piece(&[vec3(1.2, side * 0.3, 0.3), vec3(-0.9, side * 0.3, 0.3), bend, vec3(-1.1, side * 3.0, up)], &[
            ([0, 1, 2], key('V', 2)), ([1, 2, 3], key('V', 2)), ([0, 1, 3], key('V', -4)), ([0, 2, 3], key('V', -4)),
        ]);
        m.piece(&[bend, vec3(-1.1, side * 3.0, up), tip, vec3(-0.4, side * 3.4, up - 0.2)], &[
            ([0, 1, 2], key('V', 0)), ([0, 1, 3], key('I', 0)), ([1, 2, 3], key('I', 0)), ([0, 2, 3], key('c', 0)),
        ]);
    }
    m.done()
}

/// A dot of the way somewhere, `src/guide.rs`: a flat stud with a dark rim, so that it is told
/// from sand and from a road alike, a unit from its middle to its rim.
fn dot() -> Shape {
    let mut m = Maker::new("dot");
    let round = |z: f32, wide: f32| -> Vec<Vec3> { (0..12).map(|k| (way(TAU * k as f32 / 12.0) * wide).at_height(z)).collect() };
    m.stack(&[round(-0.3, 1.0), round(0.0, 1.0), round(0.08, 0.8)], |ring, _| key('3', if ring == 3 { 8 } else { -12 }));
    m.done()
}

fn balloon() -> Shape {
    let mut m = Maker::new("balloon");
    let round = |z: f32, wide: f32| -> Vec<Vec3> { (0..12).map(|k| (way(TAU * k as f32 / 12.0) * wide).at_height(z)).collect() };
    let rings = [round(14.0, 4.0), round(24.0, 12.5), round(38.0, 19.5), round(50.0, 20.0), round(61.0, 13.5), round(66.0, 4.0)];
    m.stack(&rings, |ring, k| match ring {
        3 if k % 2 == 0 => key('w', 0),
        0 | 6 => key('O', -6),
        _ => [key('O', 0), key('V', 0), key('3', 0)][k % 3],
    });
    m.block(Vec3::ZERO, vec3(5.0, 5.0, 4.4), key('Y', -6));
    for (x, y) in [(2.2, 2.2), (-2.2, 2.2), (2.2, -2.2), (-2.2, -2.2)] {
        m.rod(vec3(x, y, 4.0), vec3(x * 1.3, y * 1.3, 15.0), (0.18, 0.18), 3, key('W', -6));
    }
    m.done()
}

fn sailboat() -> Shape {
    let mut m = Maker::new("sailboat");
    let ring = |share: f32, z: f32| -> Vec<Vec3> { [(16.0, 0.0), (6.0, 4.6), (-12.0, 4.0), (-12.0, -4.0), (6.0, -4.6)].map(|(x, y)| vec3(x * share, y * share, z)).to_vec() };
    m.stack(&[ring(0.7, -2.0), ring(0.95, 2.4), ring(1.0, 4.0)], |ring, _| match ring {
        1 => key('V', 0),
        2 => key('B', 0),
        _ => key('W', 6),
    });
    m.rod(vec3(2.0, 0.0, 4.0), vec3(2.0, 0.0, 40.0), (0.5, 0.3), 5, key('W', 0));
    let sail = |m: &mut Maker, a: Vec3, b: Vec3, c: Vec3, skin: Skin| {
        let belly = (a + b + c) * (1.0 / 3.0) + vec3(0.0, 1.6, 0.0);
        m.piece(&[a, b, c, belly], &[([0, 1, 2], skin), ([0, 1, 3], skin), ([1, 2, 3], skin), ([0, 2, 3], skin)]);
    };
    sail(&mut m, vec3(1.2, 0.0, 7.0), vec3(-13.0, 1.0, 8.0), vec3(1.6, 0.0, 39.0), key('V', 0));
    sail(&mut m, vec3(15.0, 0.0, 5.0), vec3(3.4, 1.4, 7.0), vec3(2.6, 0.0, 33.0), key('O', 0));
    m.done()
}

/// Land across the water, never got to.
fn islet(seed: u64, name: &'static str, high: f32) -> Shape {
    let (mut m, mut rng) = (Maker::new(name), Rng::new(seed));
    const SIDES: usize = 11;
    let round: Vec<Vec2> = (0..SIDES).map(|k| near(&mut rng, k, SIDES, 100.0, 0.25)).collect();
    let mut ring = |share: f32, z: f32, rough: f32| -> Vec<Vec3> {
        round.iter().map(|at| (*at * (share * rng.range_f32(0.94, 1.06)) + vec2(12.0, 6.0) * (1.0 - share)).at_height(z + rng.range_f32(-rough, rough))).collect()
    };
    let rings = [ring(1.08, -14.0, 0.1), ring(1.0, 5.0, 2.0), ring(0.86, high * 0.36, 5.0), ring(0.52, high * 0.76, 7.0), ring(0.14, high, 3.0)];
    m.stack(&rings, |ring, k| match ring {
        0 | 1 => key('S', -4 + (k % 3) as i32 * 2),
        2 => key('K', -6 + (k % 4) as i32 * 3),
        3 => key('G', -8 + (k % 3) as i32 * 3),
        _ => key('L', -2 + (k % 3) as i32 * 3),
    });
    m.done()
}

// What is on walls.

/// The bars of a window 9 wide and 8 high, by its foot, and what is beside it. There
/// are some two hundred of them, so what can be is paint.
fn window(name: &'static str, shutters: Option<Skin>, flowers: bool, curtain: Option<Skin>) -> Shape {
    let mut m = Maker::new(name);
    let frame = key('V', -2);
    if let Some(skin) = curtain {
        for side in [-1.0, 1.0] {
            m.paint(&[(side * 4.0, 7.8), (side * 1.4, 7.8), (side * 2.9, 0.2), (side * 4.0, 0.2)], 0.42, skin);
        }
    }
    for y in [-4.3, 0.0, 4.3] {
        m.paint(&[(y - 0.4, 0.0), (y + 0.4, 0.0), (y + 0.4, 7.8), (y - 0.4, 7.8)], 0.55, frame);
    }
    m.paint(&[(-4.6, 4.6), (4.6, 4.6), (4.6, 5.3), (-4.6, 5.3)], 0.5, frame);
    if let Some(skin) = shutters {
        for side in [-1.0, 1.0] {
            let (a, b): (f32, f32) = (side * 4.9, side * 8.3);
            let (a, b) = (a.min(b), a.max(b));
            m.panel((0.0, 0.9), (a, b), (-0.3, 8.0), skin);
            for z in [0.8, 4.3] {
                m.paint(&[(a + 0.6, z), (b - 0.6, z), (b - 0.6, z + 2.8), (a + 0.6, z + 2.8)], 0.96, (skin.0, skin.1 - 9));
            }
        }
    }
    if flowers {
        m.panel((1.6, 3.4), (-4.4, 4.4), (-0.6, 1.0), key('W', -2));
        for k in 0..5 {
            let y = -3.5 + 1.75 * k as f32;
            m.bead(vec3(2.5, y, 1.5), vec3(1.2, 1.3, 1.4), key('L', 2));
            m.bead(vec3(3.0, y + 0.4, 2.6), vec3(0.6, 0.6, 0.6), [key('O', 4), key('V', 0), key('s', 10)][k % 3]);
        }
    }
    m.done()
}

/// A door 9 wide and 16 high with a frame, a light over it and a step.
fn door(name: &'static str, leaf: Skin) -> Shape {
    let mut m = Maker::new(name);
    let frame = key('V', -6);
    m.panel((0.0, 0.9), (-4.4, 4.4), (0.4, 15.6), leaf);
    for (y0, y1) in [(-3.6, -0.4), (0.4, 3.6)] {
        for (z0, z1) in [(1.6, 6.4), (7.6, 11.6)] {
            m.square((y0, y1), (z0, z1), 0.96, (leaf.0, leaf.1 - 8));
        }
    }
    m.square((-3.6, 3.6), (12.8, 15.0), 0.96, key('b', 6));
    m.ball(vec3(1.5, 3.9, 7.0), vec3(0.4, 0.4, 0.4), 5, 0.0, key('3', 6));
    for side in [-1.0, 1.0] {
        m.panel((0.0, 1.4), (side * 5.0 - 0.6, side * 5.0 + 0.6), (0.0, 16.6), frame);
    }
    m.panel((0.0, 1.6), (-5.6, 5.6), (15.6, 16.8), frame);
    m.panel((0.0, 3.6), (-5.8, 5.8), (0.0, 0.7), key('i', 0));
    m.panel((1.4, 2.8), (6.6, 7.8), (11.0, 13.4), key('n', 8));
    m.panel((0.0, 3.2), (6.4, 8.0), (13.4, 14.0), key('c', 0));
    m.done()
}

/// A door of the old towns, arched, 8 wide and 14 high, with studs.
fn arch(name: &'static str, leaf: Skin, rim: Skin) -> Shape {
    let mut m = Maker::new(name);
    let curve = |wide: f32, foot: f32, more: f32| -> Vec<(f32, f32)> {
        let mut at = vec![(-wide, 0.0), (wide, 0.0)];
        at.extend((0..=6).map(|k| {
            let round = way(std::f32::consts::PI * k as f32 / 6.0);
            (round.x * wide, foot + round.y * more)
        }));
        at
    };
    let sheet = |at: &[(f32, f32)], out: f32| -> Vec<Vec3> { at.iter().map(|&(y, z)| vec3(out, y, z)).collect() };
    for (wide, foot, more, out, skin) in [(5.6, 10.0, 6.6, 0.9, rim), (4.2, 10.0, 4.8, 1.2, leaf)] {
        let at = curve(wide, foot, more);
        m.stack(&[sheet(&at, 0.0), sheet(&at, out)], |_, _| skin);
    }
    m.paint(&[(-0.2, 0.3), (0.2, 0.3), (0.2, 14.4), (-0.2, 14.4)], 1.26, (leaf.0, leaf.1 - 14));
    for k in 0..12 {
        let (y, z) = (-3.0 + 2.0 * (k % 4) as f32, 3.0 + 3.6 * (k / 4) as f32);
        m.square((y - 0.35, y + 0.35), (z - 0.35, z + 0.35), 1.27, key('3', 0));
    }
    m.done()
}

/// Cloth in two colors out over a door, 24 wide, by where it meets the wall.
fn awning(name: &'static str, a: Skin, b: Skin) -> Shape {
    let mut m = Maker::new(name);
    for k in 0..8 {
        let (y0, y1) = (-12.0 + 3.0 * k as f32, -9.0 + 3.0 * k as f32);
        let skin = if k % 2 == 0 { a } else { b };
        let side = |y: f32| vec![vec3(0.0, y, 0.0), vec3(0.0, y, -0.5), vec3(9.0, y, -4.6), vec3(9.0, y, -4.1)];
        m.stack(&[side(y0), side(y1)], |_, _| skin);
        m.cube(vec3(8.8, y0, -6.2), vec3(9.0, y1, -4.3), (skin.0, skin.1 - 5));
    }
    for y in [-11.6, 11.6] {
        m.rod(vec3(0.2, y, -7.0), vec3(8.8, y, -4.8), (0.2, 0.2), 4, key('c', 0));
    }
    m.done()
}

/// The front of a shop, 26 wide and 18 high: panes, a door and a board over them with
/// a picture of what it sells.
fn shop(name: &'static str, wood: Skin, sells: usize) -> Shape {
    let mut m = Maker::new(name);
    let dark = (wood.0, wood.1 - 10);
    m.panel((0.0, 0.7), (-13.0, 13.0), (0.0, 18.4), dark);
    m.panel((0.7, 1.5), (-13.0, 13.0), (0.0, 3.4), wood);
    m.panel((0.7, 1.7), (-13.6, 13.6), (13.4, 18.4), wood);
    for (y0, y1) in [(-12.0, -4.6), (4.6, 12.0)] {
        m.square((y0, y1), (3.4, 13.4), 0.78, key('b', 12));
        // What is in the window, and a gleam on it.
        for k in 0..3 {
            let y = y0 + 1.6 + 2.1 * k as f32;
            let skin = [key('O', 0), key('3', 0), key('V', 0), key('w', 10), key('s', 0)][(k + sells * 2) % 5];
            m.square((y - 0.8, y + 0.8), (3.4, 5.4 + (k % 2) as f32 * 1.4), 0.86, skin);
        }
        m.paint(&[(y0 + 3.4, 12.8), (y0 + 5.0, 12.8), (y0 + 2.6, 7.6), (y0 + 1.0, 7.6)], 0.94, key('b', 34));
    }
    m.square((-3.4, 3.4), (0.4, 12.6), 0.78, key('b', 6));
    for y in [-3.8, 3.8] {
        m.panel((0.7, 1.4), (y - 0.5, y + 0.5), (0.0, 13.4), wood);
    }
    m.square((-2.9, -2.3), (5.0, 8.0), 0.9, key('3', 6));
    let white = key('V', 2);
    match sells {
        // Bread, a cup, a shoe with wings.
        0 => {
            for k in 0..3 {
                let y = -4.0 + 4.0 * k as f32;
                m.paint(&[(y - 1.7, 14.8), (y + 1.7, 14.8), (y + 1.4, 16.4), (y, 17.2), (y - 1.4, 16.4)], 1.8, if k == 1 { key('3', 6) } else { white });
            }
        }
        1 => {
            m.paint(&[(-1.5, 14.4), (1.5, 14.4), (2.0, 17.2), (-2.0, 17.2)], 1.8, white);
            m.stroke((2.3, 16.6), (3.2, 15.6), 0.5, 1.8, white);
            for y in [-8.0, 8.0] {
                m.stroke((y - 2.6, 15.9), (y + 2.6, 15.9), 0.8, 1.8, white);
            }
        }
        _ => {
            m.paint(&[(-3.4, 14.4), (3.2, 14.4), (3.0, 15.6), (0.6, 16.0), (-0.6, 17.4), (-3.2, 17.4)], 1.8, white);
            for k in 0..3 {
                m.stroke((-4.2, 15.0 + 0.9 * k as f32), (-7.0 + 0.8 * k as f32, 15.4 + 0.9 * k as f32), 0.5, 1.8, white);
            }
        }
    }
    m.done()
}

/// Leaves that climb a wall, 18 wide and some 24 high.
fn climber(seed: u64, name: &'static str, paint: Skin, dots: Option<Skin>) -> Shape {
    let (mut m, mut rng) = (Maker::new(name), Rng::new(seed));
    for k in 0..8 {
        let up = k as f32 / 7.0;
        let y = rng.range_f32(-1.0, 1.0) * (4.0 + 5.0 * trig::sin(up * 3.0));
        let z = 2.0 + 22.0 * up;
        let wide = rng.range_f32(3.2, 5.0) * (1.15 - up * 0.45);
        m.ball(vec3(0.4, y, z), vec3(1.1, wide, wide * 0.9), 6, k as f32, (paint.0, paint.1 + rng.range_i32(-6, 6)));
        if let Some(dot) = dots {
            for j in 0..2 {
                let at = way(k as f32 * 2.4 + j as f32 * 2.7) * (wide * 0.5);
                m.bead(vec3(1.3, y + at.x, z + at.y), vec3(0.6, 1.1, 1.1), (dot.0, dot.1 + j * 7));
            }
        }
    }
    m.done()
}

/// Washing on a line, 24 long along x, by the middle of the line.
fn washing() -> Shape {
    let mut m = Maker::new("washing");
    let sag = |x: f32| -1.2 * (1.0 - (x / 12.0) * (x / 12.0));
    for k in 0..6 {
        let (a, b) = (-12.0 + 4.0 * k as f32, -8.0 + 4.0 * k as f32);
        m.rod(vec3(a, 0.0, sag(a)), vec3(b, 0.0, sag(b)), (0.12, 0.12), 3, key('V', -10));
    }
    for (x, skin) in [(-7.6, key('O', 4)), (8.4, key('B', 8))] {
        // A shirt by its shoulders, and its sleeves.
        let z = sag(x);
        m.cube(vec3(x - 1.5, -0.15, z - 4.6), vec3(x + 1.5, 0.15, z), skin);
        for side in [-1.0, 1.0] {
            let cuff = |out: f32, low: f32, high: f32| [(-0.15, high), (0.15, high), (0.15, low), (-0.15, low)].map(|(y, up)| vec3(x + side * out, y, z + up)).to_vec();
            m.stack(&[cuff(1.5, -1.5, 0.0), cuff(2.5, -2.5, -1.5)], |_, _| skin);
        }
    }
    for (x0, x1, long, skin) in [(-4.2, 0.6, 6.4, key('V', 0)), (1.6, 3.2, 3.2, key('3', 4)), (3.8, 5.4, 3.2, key('w', 6)), (-11.0, -10.2, 2.4, key('V', -4))] {
        let z = sag((x0 + x1) / 2.0);
        m.cube(vec3(x0, -0.12, z - long), vec3(x1, 0.12, z), skin);
    }
    m.done()
}

/// Small flags on a line, 40 long along x, by where its ends are held.
fn bunting() -> Shape {
    let mut m = Maker::new("bunting");
    let sag = |x: f32| -3.0 * (1.0 - (x / 20.0) * (x / 20.0));
    for k in 0..10 {
        let (a, b) = (-20.0 + 4.0 * k as f32, -16.0 + 4.0 * k as f32);
        let (from, to) = (vec3(a, 0.0, sag(a)), vec3(b, 0.0, sag(b)));
        m.rod(from, to, (0.12, 0.12), 3, key('V', -8));
        let skin = [key('O', 2), key('V', 0), key('B', 8), key('3', 2), key('w', 6)][k % 5];
        let (a, b) = (from + (to - from) * 0.12, from + (to - from) * 0.88);
        let tip = (a + b) * 0.5 - vec3(0.0, 0.0, 3.4);
        let back = vec3(0.0, 0.16, 0.0);
        m.stack(&[vec![a - back, b - back, tip - back], vec![a + back, b + back, tip + back]], |_, _| skin);
    }
    m.done()
}

fn lamp() -> Shape {
    let mut m = Maker::new("lamp");
    m.rod(vec3(0.0, 0.0, 0.0), vec3(0.0, 0.0, 3.0), (1.1, 0.7), 6, key('c', -4));
    m.rod(vec3(0.0, 0.0, 3.0), vec3(0.0, 0.0, 40.0), (0.55, 0.4), 6, key('c', 0));
    m.rod(vec3(0.0, 0.0, 39.6), vec3(8.0, 0.0, 41.6), (0.4, 0.3), 5, key('c', 0));
    m.stack(&[
        vec![vec3(5.6, -1.1, 40.4), vec3(10.4, -1.1, 41.2), vec3(10.4, 1.1, 41.2), vec3(5.6, 1.1, 40.4)],
        vec![vec3(6.0, -0.7, 41.8), vec3(10.0, -0.7, 42.4), vec3(10.0, 0.7, 42.4), vec3(6.0, 0.7, 41.8)],
    ], |ring, _| if ring == 0 { key('n', 10) } else { key('c', 4) });
    m.done()
}

/// An old lantern on a bracket.
fn lantern() -> Shape {
    let mut m = Maker::new("lantern");
    m.panel((0.0, 0.4), (-0.6, 0.6), (-1.4, 1.4), key('c', -4));
    m.rod(vec3(0.0, 0.0, 0.8), vec3(3.4, 0.0, 1.4), (0.25, 0.2), 4, key('c', -4));
    let round = |z: f32, wide: f32| -> Vec<Vec3> { (0..6).map(|k| (way(TAU * k as f32 / 6.0) * wide + vec2(3.0, 0.0)).at_height(z)).collect() };
    m.stack(&[round(-3.0, 0.7), round(-0.6, 1.2)], |_, _| key('3', 14));
    m.stack(&[round(-0.6, 1.5), round(0.9, 0.2)], |_, _| key('c', -4));
    m.done()
}

/// A round sign that hangs out over the street.
fn sign(name: &'static str, face: Skin, mark: Skin) -> Shape {
    let mut m = Maker::new(name);
    m.rod(vec3(0.0, 0.0, 3.6), vec3(7.4, 0.0, 3.6), (0.25, 0.25), 4, key('c', 0));
    let ring = |y: f32, wide: f32| -> Vec<Vec3> {
        (0..10).map(|k| {
            let round = way(TAU * k as f32 / 10.0) * wide;
            vec3(4.4 + round.x, y, round.y)
        }).collect()
    };
    m.stack(&[ring(-0.5, 3.0), ring(0.5, 3.0)], |_, _| face);
    m.stack(&[ring(-0.7, 1.5), ring(0.7, 1.5)], |_, _| mark);
    m.done()
}

/// The front of a cooler, 9 wide and 5 high: a round grill with its fan.
fn fan() -> Shape {
    let mut m = Maker::new("fan");
    let ring = |wide: f32| -> Vec<(f32, f32)> { (0..10).map(|k| { let at = way(TAU * k as f32 / 10.0) * wide; (at.x - 1.4, 2.5 + at.y) }).collect() };
    m.paint(&ring(2.1), 0.1, key('c', -4));
    for k in 0..3 {
        let at = way(k as f32 * TAU / 3.0 + 0.5);
        m.stroke((-1.4, 2.5), (-1.4 + at.x * 1.5, 2.5 + at.y * 1.5), 0.8, 0.16, key('I', 6));
    }
    for z in [1.2, 2.2, 3.2] {
        m.stroke((2.0, z), (3.6, z), 0.4, 0.1, key('I', 0));
    }
    m.stroke((-3.8, -0.1), (-3.8, -4.5), 0.35, 0.1, key('I', 6));
    m.done()
}

/// The doors at the end of a harbor box, 20 wide and 20 high.
fn hatch() -> Shape {
    let mut m = Maker::new("hatch");
    let steel = key('I', 10);
    for (y, z) in [((-10.0, 10.0), (0.0, 1.0)), ((-10.0, 10.0), (19.0, 20.0)), ((-10.0, -9.0), (1.0, 19.0)), ((9.0, 10.0), (1.0, 19.0))] {
        m.panel((0.0, 0.5), y, z, key('I', -4));
    }
    m.square((-0.35, 0.35), (1.0, 19.0), 0.12, key('c', -4));
    for y in [-6.6, -2.8, 2.8, 6.6] {
        m.square((y - 0.35, y + 0.35), (1.0, 19.0), 0.4, steel);
        m.square((y - 0.3, y + 2.0), (7.4, 8.4), 0.46, (steel.0, steel.1 + 6));
    }
    m.square((1.2, 7.8), (12.6, 16.2), 0.5, key('V', 0));
    for z in [13.6, 15.0] {
        m.stroke((2.4, z), (6.8, z), 0.5, 0.56, key('c', 0));
    }
    m.done()
}

/// Paint on the long side of a harbor box: a name nobody reads.
fn cargo(name: &'static str, skin: Skin, kind: usize) -> Shape {
    let mut m = Maker::new(name);
    match kind {
        0 => {
            m.paint(&[(-14.0, 7.0), (-6.0, 7.0), (-10.0, 14.0)], 0.12, skin);
            for (k, wide) in [9.0, 13.0, 6.0].into_iter().enumerate() {
                m.stroke((-3.0, 13.0 - 2.6 * k as f32), (-3.0 + wide, 13.0 - 2.6 * k as f32), 1.4, 0.12, skin);
            }
        }
        _ => {
            for k in 0..5 {
                let y = -13.0 + 5.4 * k as f32;
                m.stroke((y, 7.4), (y + 3.0, 13.2), 1.6, 0.12, skin);
                if k % 2 == 0 {
                    m.stroke((y + 3.0, 13.2), (y + 4.6, 7.4), 1.6, 0.12, skin);
                }
            }
        }
    }
    m.mirrored().done()
}

/// A picture on a wall, 30 wide and 22 high: someone who leaps from roof to roof with
/// both arms out ahead, in front of a low sun.
fn mural() -> Shape {
    let mut m = Maker::new("mural");
    m.square((-15.0, 15.0), (0.0, 22.0), 0.1, key('w', 4));
    let sun: Vec<(f32, f32)> = (0..12).map(|k| { let at = way(TAU * k as f32 / 12.0) * 5.4; (-5.6 + at.x, 9.4 + at.y) }).collect();
    m.paint(&sun, 0.14, key('3', 4));
    // The two roofs, their windows lit.
    for (y, high, skin) in [((-15.0, -8.0), 8.6, key('b', 2)), ((6.4, 15.0), 6.4, key('b', 6)), ((-8.0, 6.4), 3.0, key('c', 4))] {
        m.square(y, (0.0, high), 0.18, skin);
    }
    for (y, z) in [(-13.4, 5.2), (-10.6, 5.2), (-13.4, 2.0), (-10.6, 2.0), (8.4, 3.2), (11.6, 3.2)] {
        m.square((y, y + 1.4), (z, z + 1.6), 0.22, key('3', 8));
    }
    let white = key('V', 4);
    let head: Vec<(f32, f32)> = (0..8).map(|k| { let at = way(TAU * k as f32 / 8.0) * 1.5; (3.6 + at.x, 17.4 + at.y) }).collect();
    m.paint(&head, 0.26, white);
    for (a, b, wide) in [
        ((2.4, 15.4), (-1.6, 12.8), 2.8), ((2.4, 15.6), (7.8, 16.2), 1.2), ((2.2, 14.6), (7.6, 14.4), 1.2),
        ((-1.8, 12.6), (-6.2, 13.0), 1.8), ((-6.2, 13.0), (-9.6, 11.8), 1.4), ((-1.6, 12.2), (-5.4, 10.4), 1.8), ((-5.4, 10.4), (-9.2, 9.4), 1.4),
    ] {
        m.stroke(a, b, wide, 0.26, white);
    }
    m.done()
}

/// The garage's ramp as it goes round and up, each turn in its color, with a car on its way out.
fn mural_coil() -> Shape {
    let mut m = Maker::new("mural_coil");
    m.square((-15.0, 15.0), (0.0, 22.0), 0.1, key('b', 4));
    let at = |k: usize, off: f32| {
        let at = way(TAU * k as f32 / 10.0) * (1.6 + 0.16 * k as f32 + off);
        (at.x * 1.2, 11.0 + at.y)
    };
    for k in 0..40 {
        m.paint(&[at(k, -0.6), at(k, 0.6), at(k + 1, 0.6), at(k + 1, -0.6)], 0.16, key(['B', 'L', '3', 'O'][k / 10], 4));
    }
    let (white, dark) = (key('V', 4), key('b', -12));
    m.square((9.6, 14.2), (11.2, 13.2), 0.26, white);
    m.square((10.8, 13.2), (13.2, 14.5), 0.26, white);
    for y in [10.0, 12.6] {
        m.square((y, y + 1.2), (10.6, 11.6), 0.3, dark);
    }
    m.done()
}

/// Two walls, and the way up between them from one to the other.
fn mural_walls() -> Shape {
    let mut m = Maker::new("mural_walls");
    m.square((-15.0, 15.0), (0.0, 22.0), 0.1, key('3', 4));
    for (y, high) in [((-15.0, -8.0), 20.0), ((8.0, 15.0), 17.0)] {
        m.square(y, (0.0, high), 0.14, key('b', 2));
    }
    let white = key('V', 4);
    let kicks = [(-2.0, 0.6), (7.0, 4.4), (-7.0, 8.2), (7.0, 12.0), (-3.4, 14.9)];
    for (k, pair) in kicks.windows(2).enumerate() {
        m.stroke(pair[0], pair[1], 1.5, 0.18 + 0.01 * k as f32, white);
    }
    // The tip of an arrow, on its way over the wall.
    m.paint(&[(-7.6, 16.6), (-4.4, 12.4), (-1.8, 17.2)], 0.24, white);
    m.done()
}

/// Letters nobody can read, 26 wide and 9 high.
fn tagged(name: &'static str, fill: Skin, rim: Skin) -> Shape {
    let mut m = Maker::new(name);
    let lines: [&[(f32, f32)]; 5] = [
        &[(-11.0, 1.6), (-11.0, 7.4), (-7.6, 7.0), (-10.0, 4.4), (-7.0, 1.8)],
        &[(-5.0, 7.6), (-3.8, 1.6), (-1.8, 6.0), (0.2, 1.6), (1.4, 7.6)],
        &[(6.0, 7.2), (3.2, 5.6), (6.0, 3.6), (3.0, 1.4)],
        &[(8.0, 1.4), (8.4, 7.8)],
        &[(8.4, 4.8), (12.0, 7.4), (9.6, 4.6), (12.2, 1.2)],
    ];
    for (wide, out, skin) in [(2.7, 0.1, rim), (1.5, 0.16, fill)] {
        for line in lines {
            for pair in line.windows(2) {
                m.stroke(pair[0], pair[1], wide, out, skin);
            }
        }
    }
    m.mirrored().done()
}

/// Marks someone made on a rock a very long time ago: runners, a sun, a goat.
fn rock_art() -> Shape {
    let mut m = Maker::new("rock_art");
    let ink = key('V', -6);
    for (k, y) in [-8.0, -2.5, 3.0].into_iter().enumerate() {
        let lean = 0.6 + 0.2 * k as f32;
        m.stroke((y, 3.4), (y + lean, 6.0), 0.8, 0.12, ink);
        m.stroke((y + lean, 7.4), (y + lean + 0.2, 7.5), 1.1, 0.12, ink);
        for (a, b) in [((y, 3.4), (y + 1.6, 1.2)), ((y, 3.4), (y - 1.9, 1.8)), ((y + lean, 5.6), (y + 2.6, 6.6)), ((y + lean, 5.6), (y - 1.2, 4.6))] {
            m.stroke(a, b, 0.6, 0.12, ink);
        }
    }
    for k in 0..8 {
        let at = way(TAU * k as f32 / 8.0);
        m.stroke((9.0 + at.x * 1.6, 9.0 + at.y * 1.6), (9.0 + at.x * 2.8, 9.0 + at.y * 2.8), 0.5, 0.12, ink);
    }
    m.stroke((8.0, 3.6), (11.0, 3.6), 1.1, 0.12, ink);
    for y in [7.8, 8.8, 10.4, 11.4] {
        m.stroke((y, 3.4), (y, 1.4), 0.4, 0.12, ink);
    }
    m.stroke((11.2, 4.0), (12.0, 5.6), 0.7, 0.12, ink);
    m.stroke((12.0, 5.8), (10.8, 7.0), 0.35, 0.12, ink);
    m.done()
}

// What stands on roofs and lies about.

fn aerial() -> Shape {
    let mut m = Maker::new("aerial");
    m.rod(Vec3::ZERO, vec3(0.0, 0.0, 15.0), (0.25, 0.2), 4, key('I', 4));
    m.rod(vec3(-4.0, 0.0, 13.4), vec3(4.0, 0.0, 13.4), (0.18, 0.18), 3, key('I', 8));
    for k in 0..5 {
        let (x, wide) = (-3.6 + 1.8 * k as f32, 3.0 - 0.4 * k as f32);
        m.rod(vec3(x, -wide, 13.6), vec3(x, wide, 13.6), (0.14, 0.14), 3, key('I', 8));
    }
    m.done()
}

fn dish() -> Shape {
    let mut m = Maker::new("dish");
    m.rod(Vec3::ZERO, vec3(0.0, 0.0, 4.0), (0.4, 0.4), 5, key('I', 0));
    let toward = vec3(0.8, 0.0, 0.6);
    m.rod(vec3(0.0, 0.0, 4.6), vec3(0.0, 0.0, 4.6) + toward * 1.2, (0.8, 3.4), 9, key('V', 0));
    m.rod(vec3(0.0, 0.0, 4.6) + toward * 1.2, vec3(0.0, 0.0, 4.6) + toward * 4.4, (0.15, 0.4), 3, key('I', 0));
    m.done()
}

fn cone() -> Shape {
    let mut m = Maker::new("traffic_cone");
    m.block(Vec3::ZERO, vec3(3.4, 3.4, 0.4), key('O', -8));
    let round = |z: f32, wide: f32| -> Vec<Vec3> { (0..7).map(|k| (way(TAU * k as f32 / 7.0) * wide).at_height(z)).collect() };
    m.stack(&[round(0.4, 1.2), round(2.0, 0.9), round(3.4, 0.62), round(5.0, 0.3)], |ring, _| if ring == 2 { key('V', 0) } else { key('O', 0) });
    m.done()
}

fn sacks() -> Shape {
    let mut m = Maker::new("sacks");
    for (k, (x, y, z)) in [(0.0, -2.2, 0.0), (0.0, 2.2, 0.0), (0.3, 0.0, 1.5)].into_iter().enumerate() {
        let ring = |z: f32, share: f32| -> Vec<Vec3> {
            [(2.8, 1.5), (2.2, 2.0), (-2.2, 2.0), (-2.8, 1.5), (-2.8, -1.5), (-2.2, -2.0), (2.2, -2.0), (2.8, -1.5)].map(|(a, b)| vec3(x + a * share, y + b * share, z)).to_vec()
        };
        m.stack(&[ring(z, 0.86), ring(z + 0.8, 1.0), ring(z + 1.6, 0.82)], |_, _| key('V', -10 + 4 * k as i32));
    }
    m.done()
}

/// Rods of steel for the next floor, 30 long along x.
fn rods() -> Shape {
    let mut m = Maker::new("rods");
    for k in 0..6 {
        let y = -2.6 + 1.05 * k as f32;
        m.rod(vec3(-15.0 + (k % 3) as f32, y, 0.5), vec3(14.0 + (k % 2) as f32, y + 0.4, 0.5), (0.35, 0.35), 4, key('R', -14 + (k % 2) * 5));
    }
    for x in [-8.0, 8.0] {
        m.block(vec3(x, 0.0, 0.0), vec3(1.0, 7.0, 0.3), key('W', 0));
    }
    m.done()
}

/// Boards left on the ground.
fn planks() -> Shape {
    let mut m = Maker::new("planks");
    for (k, (x, y, turn)) in [(0.0, 0.0, 0.06), (1.0, 2.2, -0.05), (-1.6, 4.2, 0.1), (0.4, 1.4, 0.3)].into_iter().enumerate() {
        let (along, side) = (way(turn) * 11.0, way(turn).perpendicular() * 0.9);
        let z = if k == 3 { 0.6 } else { 0.0 };
        let ring = |z: f32| vec![along + side, along - side, along * -1.0 - side, along * -1.0 + side].into_iter().map(|at| (at + vec2(x, y)).at_height(z)).collect::<Vec<_>>();
        m.stack(&[ring(z), ring(z + 0.6)], |_, _| key(if k % 2 == 0 { 'W' } else { 'Y' }, k as i32 * 3 - 4));
    }
    m.done()
}

fn rope() -> Shape {
    let mut m = Maker::new("rope");
    for k in 0..3 {
        let wide = 2.6 - 0.35 * k as f32;
        let round = |z: f32, wide: f32| -> Vec<Vec3> { (0..9).map(|j| (way(TAU * j as f32 / 9.0) * wide).at_height(z)).collect() };
        let z = 0.75 * k as f32;
        m.stack(&[round(z, wide - 0.3), round(z + 0.4, wide), round(z + 0.75, wide - 0.35)], |ring, j| key(if ring == 3 { 'W' } else { 'Y' }, ((j + k) % 2) as i32 * 6 - 3));
    }
    m.done()
}

fn buoy() -> Shape {
    let mut m = Maker::new("buoy");
    m.ball(vec3(0.0, 0.0, 0.4), vec3(3.0, 3.0, 2.4), 8, 0.0, key('O', 0));
    m.rod(vec3(0.0, 0.0, 1.8), vec3(0.0, 0.0, 9.0), (1.4, 0.4), 6, key('V', 0));
    m.ball(vec3(0.0, 0.0, 9.6), vec3(0.8, 0.8, 0.8), 6, 0.0, key('3', 6));
    m.done()
}

fn parasol(name: &'static str, a: Skin, b: Skin) -> Shape {
    let mut m = Maker::new(name);
    m.rod(Vec3::ZERO, vec3(0.0, 0.0, 17.0), (0.35, 0.35), 5, key('V', -6));
    let round = |z: f32, wide: f32| -> Vec<Vec3> { (0..8).map(|k| (way(TAU * k as f32 / 8.0) * wide).at_height(z)).collect() };
    m.stack(&[round(12.4, 9.0), round(13.2, 9.0), round(17.0, 0.5)], |_, k| if k % 2 == 0 { a } else { b });
    m.done()
}

fn football() -> Shape {
    let mut m = Maker::new("football");
    m.ball(vec3(0.0, 0.0, 1.1), vec3(1.3, 1.3, 1.3), 8, 0.0, key('V', 0));
    m.ball(vec3(0.0, 0.0, 1.1), vec3(1.36, 0.7, 0.7), 5, 0.0, key('c', 0));
    m.done()
}

/// Squares to hop along, 12 wide and 40 long along x.
fn hopscotch() -> Shape {
    let mut m = Maker::new("hopscotch");
    let line = |m: &mut Maker, a: Vec2, b: Vec2| {
        let side = (b - a).normalized().perpendicular() * 0.35;
        let round = [a + side, b + side, b - side, a - side].map(|at| at.at_height(0.0));
        m.sheet(((a + b) * 0.5).at_height(0.0), &round, |_| key('V', 0));
    };
    let mut x = 0.0;
    for k in 0..7 {
        let halves = if k % 3 == 2 { vec![(-5.6, 0.0), (0.0, 5.6)] } else { vec![(-2.8, 2.8)] };
        for (y0, y1) in halves {
            for (a, b) in [((x, y0), (x + 5.6, y0)), ((x + 5.6, y0), (x + 5.6, y1)), ((x + 5.6, y1), (x, y1)), ((x, y1), (x, y0))] {
                line(&mut m, vec2(a.0, a.1), vec2(b.0, b.1));
            }
        }
        x += 5.6;
    }
    m.done()
}

/// A lid in the road, and a grate.
fn manhole() -> Shape {
    let mut m = Maker::new("manhole");
    let round = |wide: f32, z: f32| -> Vec<Vec3> { (0..12).map(|k| (way(TAU * k as f32 / 12.0) * wide).at_height(z)).collect() };
    m.sheet(Vec3::ZERO, &round(3.0, 0.0), |_| key('c', -10));
    m.sheet(vec3(0.0, 0.0, 0.05), &round(2.5, 0.05), |k| key('I', -8 + (k % 2) as i32 * 5));
    m.done()
}

/// An arrow painted on a road, along x, or on what is pale.
fn arrow(name: &'static str, color: char) -> Shape {
    let mut m = Maker::new(name);
    m.sheet(vec3(-2.0, 0.0, 0.0), &[vec3(-9.0, -0.8, 0.0), vec3(4.0, -0.8, 0.0), vec3(4.0, 0.8, 0.0), vec3(-9.0, 0.8, 0.0)], |_| key(color, -6));
    m.sheet(vec3(5.0, 0.0, 0.0), &[vec3(4.0, -2.8, 0.0), vec3(10.0, 0.0, 0.0), vec3(4.0, 2.8, 0.0)], |_| key(color, -6));
    m.done()
}

/// The lines between the bays of a turn of the garage's deck, and the arrows along its lane.
fn bays() -> Shape {
    let mut m = Maker::new("paint_bays");
    // A long thin sheet each, between two places on the deck.
    let mut line = |a: (f32, f32), b: (f32, f32), wide: f32, color: Skin| {
        let at = |(side, far): (f32, f32)| GARAGE.on(0, side, far, 0.35);
        let (a, b) = (at(a), at(b));
        let off = ((b - a).ground().normalized().perpendicular() * (wide / 2.0)).at_height(0.0);
        m.sheet((a + b) * 0.5, &[a + off, b + off, b - off, a - off], |_| color);
    };
    for k in 0..GARAGE.sides / 2 {
        let side = 2.0 * k as f32;
        line((side, 67.0), (side, 97.0), 0.9, key('V', 0));
    }
    m.done()
}

fn all() -> Vec<Shape> {
    let white = key('V', 0);
    vec![
        bays(),
        grass(1, "grass_a", key('G', -4), 4.0),
        grass(2, "grass_b", key('L', 6), 4.6),
        grass(3, "dry_grass", key('Y', 4), 3.8),
        flowers(4, "flowers_a", [key('V', 4), key('3', 4)]),
        flowers(5, "flowers_b", [key('O', 4), key('B', 14)]),
        fern("fern", 7, 6.6, 4.2, 0.9, key('L', 2)),
        bush(6, "bush_a", key('L', 2), None),
        bush(7, "bush_b", key('L', -4), Some(key('V', 2))),
        bush(8, "scrub", key('G', -9), None),
        reeds(),
        pebbles(9, "pebbles_a", key('K', 0)),
        pebbles(10, "pebbles_b", key('R', 2)),
        pebbles(11, "pebbles_c", key('S', -4)),
        cairn(),
        cactus(),
        pot("pot_a", key('R', -4), 0),
        pot("pot_b", key('B', 0), 1),
        pot("pot_c", key('V', -4), 2),
        palm(),
        cypress(),
        pine(),
        mushrooms(),
        litter(12, "litter", [key('W', 6), key('Y', 4), key('O', -6)]),
        litter(13, "petals", [key('V', 4), key('s', 12), key('V', 0)]),
        patch(14, "patch_grass", key('G', 0), key('G', -3)),
        patch(15, "patch_deep", key('G', -5), key('L', 4)),
        patch(16, "patch_sand", key('S', 0), key('S', -4)),
        patch(17, "patch_earth", key('m', 0), key('m', -4)),
        patch(18, "patch_moss", key('L', 2), key('L', -4)),
        patch(19, "puddle", key('A', 0), key('A', 8)),
        shore(20, "shore_a"),
        shore(21, "shore_b"),
        foam(),
        cloud(22, "cloud_a"),
        cloud(23, "cloud_b"),
        gull("gull_up", 1.8),
        gull("gull_down", -0.6),
        balloon(),
        sailboat(),
        islet(24, "islet_a", 74.0),
        islet(25, "islet_b", 44.0),
        window("window_a", None, false, None),
        window("window_b", Some(key('w', 0)), false, None),
        window("window_c", None, true, None),
        window("window_d", None, false, Some(key('n', 0))),
        window("window_e", Some(key('L', -8)), true, None),
        window("window_f", Some(key('B', 0)), false, None),
        window("window_g", Some(key('W', 0)), false, Some(key('O', 0))),
        door("door_a", key('w', -4)),
        door("door_b", key('q', 0)),
        door("door_c", key('3', -4)),
        arch("arch_a", key('w', 0), key('n', 0)),
        arch("arch_b", key('W', 0), key('l', 0)),
        arch("arch_c", key('B', 0), key('V', -4)),
        awning("awning_a", key('O', 2), white),
        awning("awning_b", key('B', 6), white),
        awning("awning_c", key('3', 0), key('w', 0)),
        shop("shop_a", key('w', -6), 0),
        shop("shop_b", key('q', 0), 1),
        shop("shop_c", key('L', -14), 2),
        climber(26, "ivy", key('L', -2), None),
        climber(27, "climber", key('L', 0), Some(key('s', 6))),
        washing(),
        bunting(),
        lamp(),
        lantern(),
        sign("sign_a", key('O', 0), white),
        sign("sign_b", key('w', 0), key('3', 0)),
        fan(),
        hatch(),
        cargo("cargo_a", white, 0),
        cargo("cargo_b", white, 1),
        mural(),
        mural_coil(),
        mural_walls(),
        tagged("tagged_a", key('w', 12), key('b', 0)),
        tagged("tagged_b", key('O', 6), white),
        rock_art(),
        aerial(),
        dish(),
        cone(),
        sacks(),
        rods(),
        planks(),
        rope(),
        buoy(),
        parasol("parasol_a", key('O', 2), white),
        parasol("parasol_b", key('B', 6), white),
        football(),
        hopscotch(),
        manhole(),
        arrow("arrow", 'V'),
        arrow("arrow_pale", 'O'),
        dot(),
    ]
}

/// The mesh file.
pub fn text() -> String {
    let head = "# What is only seen: plants, doors, washing, clouds. Written by\n\
                # `cargo run -q --example shapes` from src/details.rs: change that.\n";
    written(head, all())
}
