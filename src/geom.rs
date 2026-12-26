//! What stands still in the world as triangles, and what is asked of it: what a
//! ray meets, whether a place is inside something, whether a runner's body fits
//! somewhere and what pushes it out. The ledges are found by these questions
//! alone, and the runner moves by them, so both agree on what is there.
//!
//! It is worked out once and is never in the game's state: a match copies and
//! steps again the runners, and not the city. Every answer is a function of the
//! triangles and the question, made of the operators and `sqrt`, which are the
//! same bits everywhere.

use engine::prelude::*;

/// How wide a cell of the grid is, in units.
const CELL: f32 = 16.0;
/// A thing of more triangles than this is asked by the cells of the grid, and not all of it.
const MANY: usize = 60;

/// How wide the strips are that a cell is cut in, across each way and up, and how many
/// make its width.
const STRIP: f32 = 4.0;
const STRIPS: i32 = 4;

/// The least share of a face's normal that points up for feet to stand on it:
/// the cosine of 45 degrees.
pub const WALKABLE: f32 = 0.7;

/// The body of a runner: an upright capsule that starts `lift` above the feet, so
/// a curb, a sill underfoot or a stair never catches it. What is lower than the
/// lift is stepped on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    pub radius: f32,
    pub height: f32,
    pub lift: f32,
}

/// One triangle, its corners in the world.
#[derive(Clone, Copy, Debug)]
pub struct Tri {
    pub at: [Vec3; 3],
    /// Of length 1 and out of its piece, where the piece is closed.
    pub normal: Vec3,
    /// The thing it belongs to, by its place in the order they were added.
    pub piece: u32,
    low: Vec3,
    high: Vec3,
}

/// Where a ray met a triangle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RayHit {
    /// How far along the ray, from 0 at its start to 1 at its end.
    pub share: f32,
    pub at: Vec3,
    /// The triangle's own normal, out of its piece.
    pub normal: Vec3,
    pub piece: u32,
}

/// Something a body overlaps: the way out of it, of length 1, and how far.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Push {
    pub way: Vec3,
    pub depth: f32,
}

/// The triangles of everything that stands still.
#[derive(Clone, Debug, Default)]
pub struct Solids {
    tris: Vec<Tri>,
    /// Of each piece, whether every edge is shared by two of its triangles.
    closed: Vec<bool>,
    /// The grid's first cell, its size, and each cell's triangles.
    origin: (i32, i32),
    size: (i32, i32),
    cells: Vec<Cell>,
    /// Of each piece the first of its triangles, and the box round it.
    pieces: Vec<Piece>,
    /// Each cell's closed pieces, by their boxes.
    rooms: Vec<Vec<u32>>,
    top: f32,
}

/// Where one thing is among the triangles, and in the world.
#[derive(Clone, Copy, Debug)]
struct Piece {
    first: usize,
    end: usize,
    low: Vec3,
    high: Vec3,
}

/// A cell of the grid. A question is a small box, and a cell may hold a building of
/// several floors, so which triangles are in each strip of it is worked out beforehand.
#[derive(Clone, Debug, Default)]
struct Cell {
    /// Its triangles, in the order they were added.
    boxes: Vec<Boxed>,
    /// For each strip one bit a triangle, set where its box is in the strip: the strips by
    /// x, those by y, and then those by height.
    strips: Vec<u64>,
    /// The number of the lowest strip by height, and how many there are.
    lowest: i32,
    tall: i32,
}

/// A triangle in a cell: its box, the first cell it is in, and its number.
#[derive(Clone, Copy, Debug)]
struct Boxed {
    low: Vec3,
    high: Vec3,
    first: (i32, i32),
    index: u32,
}

impl Cell {
    /// Works out the strips of the cell at `i`, `j` once its triangles are in.
    fn finish(&mut self, i: i32, j: i32) {
        self.lowest = self.boxes.iter().map(|own| strip(own.low.z)).min().unwrap_or(0);
        self.tall = self.boxes.iter().map(|own| strip(own.high.z)).max().unwrap_or(0) - self.lowest + 1;
        let words = self.boxes.len().div_ceil(64);
        self.strips = vec![0; words * (STRIPS * 2 + self.tall) as usize];
        for at in 0..self.boxes.len() {
            let Boxed { low, high, .. } = self.boxes[at];
            for strips in self.met(i, j, low, high) {
                for strip in strips {
                    self.strips[strip * words + at / 64] |= 1 << (at % 64);
                }
            }
        }
    }

    /// The strips the box `low` to `high` meets, by x, by y and by height. What is out of
    /// the cell counts to the strip at its edge, so two boxes that meet share a strip each
    /// way. A side that is no number leaves nothing out, as it is neither over nor under.
    fn met(&self, i: i32, j: i32, low: Vec3, high: Vec3) -> [std::ops::RangeInclusive<usize>; 3] {
        let of = |low: f32, high: f32, first: i32, count: i32, before: i32| {
            let place = |v: f32| (strip(v).saturating_sub(first).clamp(0, count - 1) + before) as usize;
            let from = if low.is_nan() { before as usize } else { place(low) };
            let to = if high.is_nan() { (before + count - 1) as usize } else { place(high) };
            from..=to
        };
        [
            of(low.x, high.x, i * STRIPS, STRIPS, 0),
            of(low.y, high.y, j * STRIPS, STRIPS, STRIPS),
            of(low.z, high.z, self.lowest, self.tall, STRIPS * 2),
        ]
    }
}

pub fn cross(a: Vec3, b: Vec3) -> Vec3 {
    vec3(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
}

pub fn unit(v: Vec3) -> Vec3 {
    let length = v.length();
    if length > 0.0 {
        v * (1.0 / length)
    } else {
        Vec3::ZERO
    }
}

pub fn lerp(a: Vec3, b: Vec3, share: f32) -> Vec3 {
    a + (b - a) * share
}

fn least(a: Vec3, b: Vec3) -> Vec3 {
    vec3(a.x.min(b.x), a.y.min(b.y), a.z.min(b.z))
}

fn most(a: Vec3, b: Vec3) -> Vec3 {
    vec3(a.x.max(b.x), a.y.max(b.y), a.z.max(b.z))
}

/// A corner as whole numbers, so two corners written the same way in two
/// triangles are one: a 64th of a unit.
pub fn corner_key(v: Vec3) -> (i32, i32, i32) {
    let whole = |x: f32| (x * 64.0).round() as i32;
    (whole(v.x), whole(v.y), whole(v.z))
}

/// The cell of the grid a place is in, along one side.
fn cell(v: f32) -> i32 {
    whole(v / CELL)
}

/// The strip it is in, along one side or up.
fn strip(v: f32) -> i32 {
    whole(v / STRIP)
}

/// The whole number under `of`. It is `floor`, which is a call on a computer that has no
/// instruction for it, and this is asked more than anything else here.
fn whole(of: f32) -> i32 {
    let whole = of as i32;
    whole.saturating_sub(i32::from(of < whole as f32))
}

/// How far along `from` to `to` the triangle is met, on either side of it.
fn meets(at: &[Vec3; 3], from: Vec3, way: Vec3) -> Option<f32> {
    let (e1, e2) = (at[1] - at[0], at[2] - at[0]);
    let p = cross(way, e2);
    let det = e1.dot(p);
    if det.abs() < 1e-9 {
        return None;
    }
    let inverse = 1.0 / det;
    let s = from - at[0];
    let u = s.dot(p) * inverse;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = cross(s, e1);
    let v = way.dot(q) * inverse;
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let share = e2.dot(q) * inverse;
    (0.0..=1.0).contains(&share).then_some(share)
}

/// The place of the triangle nearest to `p`.
fn nearest_on(at: &[Vec3; 3], p: Vec3) -> Vec3 {
    let [a, b, c] = *at;
    let (ab, ac, ap) = (b - a, c - a, p - a);
    let (d1, d2) = (ab.dot(ap), ac.dot(ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return a;
    }
    let bp = p - b;
    let (d3, d4) = (ab.dot(bp), ac.dot(bp));
    if d3 >= 0.0 && d4 <= d3 {
        return b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return a + ab * (d1 / (d1 - d3));
    }
    let cp = p - c;
    let (d5, d6) = (ab.dot(cp), ac.dot(cp));
    if d6 >= 0.0 && d5 <= d6 {
        return c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return a + ac * (d2 / (d2 - d6));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0 {
        return b + (c - b) * ((d4 - d3) / ((d4 - d3) + (d5 - d6)));
    }
    let sum = 1.0 / (va + vb + vc);
    a + ab * (vb * sum) + ac * (vc * sum)
}

/// The nearest places of two lines, `a` to `b` and `c` to `d`.
fn nearest_lines(a: Vec3, b: Vec3, c: Vec3, d: Vec3) -> (Vec3, Vec3) {
    let (d1, d2, r) = (b - a, d - c, a - c);
    let (aa, ee, f) = (d1.dot(d1), d2.dot(d2), d2.dot(r));
    if aa <= 1e-9 && ee <= 1e-9 {
        return (a, c);
    }
    let (s, t);
    if aa <= 1e-9 {
        s = 0.0;
        t = (f / ee).clamp(0.0, 1.0);
    } else {
        let cc = d1.dot(r);
        if ee <= 1e-9 {
            t = 0.0;
            s = (-cc / aa).clamp(0.0, 1.0);
        } else {
            let bb = d1.dot(d2);
            let denominator = aa * ee - bb * bb;
            let mut along = if denominator > 1e-9 {
                ((bb * f - cc * ee) / denominator).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let mut other = (bb * along + f) / ee;
            if other < 0.0 {
                other = 0.0;
                along = (-cc / aa).clamp(0.0, 1.0);
            } else if other > 1.0 {
                other = 1.0;
                along = ((bb - cc) / aa).clamp(0.0, 1.0);
            }
            s = along;
            t = other;
        }
    }
    (a + d1 * s, c + d2 * t)
}

/// The nearest places of the line `a` to `b` and a triangle.
fn nearest_line_on(at: &[Vec3; 3], a: Vec3, b: Vec3) -> (Vec3, Vec3) {
    if let Some(share) = meets(at, a, b - a) {
        let p = lerp(a, b, share);
        return (p, p);
    }
    let mut best = (a, nearest_on(at, a));
    let mut least = (best.0 - best.1).dot(best.0 - best.1);
    let mut consider = |pair: (Vec3, Vec3)| {
        let gap = pair.0 - pair.1;
        let squared = gap.dot(gap);
        if squared < least {
            least = squared;
            best = pair;
        }
    };
    consider((b, nearest_on(at, b)));
    for side in 0..3 {
        consider(nearest_lines(a, b, at[side], at[(side + 1) % 3]));
    }
    best
}

impl Body {
    /// The middle line of the capsule with the feet at `feet`.
    fn line(&self, feet: Vec3) -> (Vec3, Vec3) {
        (
            feet + vec3(0.0, 0.0, self.lift + self.radius),
            feet + vec3(0.0, 0.0, self.height - self.radius),
        )
    }
}

impl Solids {
    pub fn new() -> Solids {
        Solids::default()
    }

    /// Adds a thing by its corners and its triangles, wound either way: which side
    /// of a face is out is worked out from the shape. A thing with an open edge,
    /// a flag say, can be stood on and run into and has no inside. Its number is
    /// given back. Call [`Solids::finish`] once all are in.
    pub fn add(&mut self, corners: &[Vec3], triangles: &[[usize; 3]]) -> u32 {
        let piece = self.closed.len() as u32;
        let first = self.tris.len();
        let mut edges: Vec<[(i32, i32, i32); 2]> = Vec::new();
        for triangle in triangles {
            let at = triangle.map(|corner| corners[corner]);
            let normal = unit(cross(at[1] - at[0], at[2] - at[0]));
            if normal == Vec3::ZERO {
                continue;
            }
            for side in 0..3 {
                let mut edge = [corner_key(at[side]), corner_key(at[(side + 1) % 3])];
                edge.sort_unstable();
                edges.push(edge);
            }
            self.tris.push(Tri {
                at,
                normal,
                piece,
                low: least(least(at[0], at[1]), at[2]),
                high: most(most(at[0], at[1]), at[2]),
            });
        }
        edges.sort_unstable();
        let closed = !edges.is_empty() && edges.chunk_by(|a, b| a == b).all(|same| same.len() % 2 == 0);
        self.closed.push(closed);
        let own = &self.tris[first..];
        let mut flips = Vec::new();
        for (index, tri) in own.iter().enumerate() {
            let middle = (tri.at[0] + tri.at[1] + tri.at[2]) * (1.0 / 3.0);
            let flip = if closed {
                // A little out along the normal should be outside.
                let from = middle + tri.normal * 0.01;
                inside_of(own, from)
            } else {
                // With no inside, up is out, so that it can be stood on.
                tri.normal.z < 0.0
            };
            if flip {
                flips.push(first + index);
            }
        }
        for index in flips {
            let tri = &mut self.tris[index];
            tri.normal = tri.normal * -1.0;
        }
        let nowhere = vec3(f32::INFINITY, f32::INFINITY, f32::INFINITY);
        let (low, high) = (self.tris[first..].iter())
            .fold((nowhere, nowhere * -1.0), |(low, high), tri| (least(low, tri.low), most(high, tri.high)));
        self.pieces.push(Piece { first, end: self.tris.len(), low, high });
        piece
    }

    /// Adds a box as `d.block(center, size, color).turn(turn)` draws it.
    pub fn add_block(&mut self, center: Vec3, size: Vec3, turn: f32) -> u32 {
        let ahead = Vec2::from_angle(turn);
        let aside = ahead.perpendicular();
        self.add_box(|sign| center + (ahead * (size.x * sign.x) + aside * (size.y * sign.y)).at_height(size.z * sign.z))
    }

    /// Adds a box as `d.block(center, size, color).orient(turn)` draws it.
    pub fn add_turned_block(&mut self, center: Vec3, size: Vec3, turn: Turn3) -> u32 {
        self.add_box(|sign| center + turn.apply(vec3(size.x * sign.x, size.y * sign.y, size.z * sign.z)))
    }

    /// A box whose corners `place` gives, asked with a half either way of each side.
    fn add_box(&mut self, place: impl Fn(Vec3) -> Vec3) -> u32 {
        let sign = |index: usize, bit: usize| if index >> bit & 1 == 1 { 0.5 } else { -0.5 };
        let corners: [Vec3; 8] = std::array::from_fn(|index| place(vec3(sign(index, 0), sign(index, 1), sign(index, 2))));
        const FACES: [[usize; 3]; 12] = [
            [0, 1, 3], [0, 3, 2], [4, 7, 5], [4, 6, 7],
            [0, 5, 1], [0, 4, 5], [2, 3, 7], [2, 7, 6],
            [0, 2, 6], [0, 6, 4], [1, 5, 7], [1, 7, 3],
        ];
        self.add(&corners, &FACES)
    }

    /// Sorts the triangles into the grid. Nothing is met before this.
    pub fn finish(&mut self) {
        let Some(first) = self.tris.first() else {
            return;
        };
        let (mut low, mut high) = (first.low, first.high);
        for tri in &self.tris {
            low = least(low, tri.low);
            high = most(high, tri.high);
        }
        self.top = high.z + 1.0;
        self.origin = (cell(low.x), cell(low.y));
        self.size = (cell(high.x) - self.origin.0 + 1, cell(high.y) - self.origin.1 + 1);
        self.cells = vec![Cell::default(); (self.size.0 * self.size.1) as usize];
        for (index, tri) in self.tris.iter().enumerate() {
            let first = (cell(tri.low.x), cell(tri.low.y));
            let own = Boxed { low: tri.low, high: tri.high, first, index: index as u32 };
            for j in first.1..=cell(tri.high.y) {
                for i in first.0..=cell(tri.high.x) {
                    let place = (j - self.origin.1) * self.size.0 + i - self.origin.0;
                    self.cells[place as usize].boxes.push(own);
                }
            }
        }
        for (place, own) in self.cells.iter_mut().enumerate() {
            let place = place as i32;
            own.finish(self.origin.0 + place % self.size.0, self.origin.1 + place / self.size.0);
        }
        self.rooms = vec![Vec::new(); self.cells.len()];
        for (index, piece) in self.pieces.iter().enumerate().filter(|&(index, _)| self.closed[index]) {
            for j in cell(piece.low.y)..=cell(piece.high.y) {
                for i in cell(piece.low.x)..=cell(piece.high.x) {
                    let place = (j - self.origin.1) * self.size.0 + i - self.origin.0;
                    self.rooms[place as usize].push(index as u32);
                }
            }
        }
    }

    pub fn tris(&self) -> &[Tri] {
        &self.tris
    }

    pub fn is_closed(&self, piece: u32) -> bool {
        self.closed[piece as usize]
    }

    /// Calls `each` with the corners of every triangle whose box, seen from above, meets the
    /// box `low` to `high`, each once.
    pub fn over(&self, low: Vec2, high: Vec2, mut each: impl FnMut([Vec3; 3])) {
        self.near(low.at_height(f32::NEG_INFINITY), high.at_height(f32::INFINITY), |tri| each(tri.at));
    }

    /// Calls `each` with every triangle whose box meets the box `low` to `high`,
    /// each once, in the order of the cells.
    fn near(&self, low: Vec3, high: Vec3, mut each: impl FnMut(&Tri)) {
        self.near_while(low, high, |tri| {
            each(tri);
            true
        });
    }

    /// The same for as long as `each` gives true.
    fn near_while(&self, low: Vec3, high: Vec3, mut each: impl FnMut(&Tri) -> bool) {
        let (i0, i1) = (cell(low.x).max(self.origin.0), cell(high.x).min(self.origin.0 + self.size.0 - 1));
        let (j0, j1) = (cell(low.y).max(self.origin.1), cell(high.y).min(self.origin.1 + self.size.1 - 1));
        for j in j0..=j1 {
            for i in i0..=i1 {
                let place = (j - self.origin.1) * self.size.0 + i - self.origin.0;
                let own = &self.cells[place as usize];
                if own.boxes.is_empty() {
                    continue;
                }
                let words = own.boxes.len().div_ceil(64);
                let [across, along, up] = own.met(i, j, low, high);
                for word in 0..words {
                    let any = |strips: &std::ops::RangeInclusive<usize>| {
                        strips.clone().fold(0, |bits, strip| bits | own.strips[strip * words + word])
                    };
                    let mut left = any(&up) & any(&across) & any(&along);
                    while left != 0 {
                        let tri = &own.boxes[word * 64 + left.trailing_zeros() as usize];
                        left &= left - 1;
                        if tri.high.x < low.x || tri.low.x > high.x || tri.high.y < low.y
                            || tri.low.y > high.y || tri.high.z < low.z || tri.low.z > high.z
                        {
                            continue;
                        }
                        // A triangle in several of these cells is met in the first.
                        if tri.first.0.max(i0) == i && tri.first.1.max(j0) == j && !each(&self.tris[tri.index as usize]) {
                            return;
                        }
                    }
                }
            }
        }
    }

    /// The first thing the line from `from` to `to` meets, from either side.
    pub fn ray(&self, from: Vec3, to: Vec3) -> Option<RayHit> {
        self.ray_where(from, to, |_| true)
    }

    fn ray_where(&self, from: Vec3, to: Vec3, takes: impl Fn(&Tri) -> bool) -> Option<RayHit> {
        let way = to - from;
        let mut best: Option<RayHit> = None;
        self.near(least(from, to), most(from, to), |tri| {
            if !takes(tri) {
                return;
            }
            if let Some(share) = meets(&tri.at, from, way)
                && best.is_none_or(|hit| share < hit.share)
            {
                best = Some(RayHit { share, at: from + way * share, normal: tri.normal, piece: tri.piece });
            }
        });
        best
    }

    /// The height of the highest place feet can stand on under `at`, from its own
    /// height down to `down` below.
    pub fn floor(&self, at: Vec3, down: f32) -> Option<RayHit> {
        self.ray_where(at, at - vec3(0.0, 0.0, down), |tri| tri.normal.z >= WALKABLE)
    }

    /// Whether `at` is inside a closed thing. Each thing is asked apart, so two
    /// that overlap do not cancel out.
    pub fn inside(&self, at: Vec3) -> bool {
        // Two rays up, a little askew so that neither runs along a wall or
        // through a corner, and a third where they disagree.
        const WAYS: [(f32, f32); 3] = [(0.013_7, 0.017_3), (-0.019_1, 0.011_9), (0.007_7, -0.021_1)];
        let first = self.odd(at, WAYS[0]);
        let second = self.odd(at, WAYS[1]);
        if first == second {
            return first;
        }
        self.odd(at, WAYS[2])
    }

    /// Whether a ray up from `at` goes out of a closed thing. Only one whose box is round
    /// `at` can be.
    fn odd(&self, at: Vec3, lean: (f32, f32)) -> bool {
        let up = self.top - at.z;
        let (i, j) = (cell(at.x) - self.origin.0, cell(at.y) - self.origin.1);
        if up <= 0.0 || !(0..self.size.0).contains(&i) || !(0..self.size.1).contains(&j) {
            return false;
        }
        let way = vec3(lean.0 * up, lean.1 * up, up);
        let (low, high) = (least(at, at + way), most(at, at + way));
        let past = |tri: &Tri| {
            tri.high.z < at.z || tri.high.x < low.x || tri.low.x > high.x || tri.high.y < low.y || tri.low.y > high.y
        };
        // Of a thing of many faces, a tunnel say, only those over the ray's own cells are asked,
        // and of all such things at once.
        let mut many = [0; 32];
        let (mut count, mut highest) = (0, at.z);
        for &index in &self.rooms[(j * self.size.0 + i) as usize] {
            let piece = &self.pieces[index as usize];
            if at.x < piece.low.x || at.x > piece.high.x || at.y < piece.low.y || at.y > piece.high.y
                || at.z < piece.low.z || at.z > piece.high.z
            {
                continue;
            }
            if piece.end - piece.first > MANY && count < many.len() {
                many[count] = index;
                count += 1;
                highest = highest.max(piece.high.z);
                continue;
            }
            let own = &self.tris[piece.first..piece.end];
            if own.iter().filter(|tri| !past(tri) && meets(&tri.at, at, way).is_some()).count() % 2 == 1 {
                return true;
            }
        }
        if count == 0 {
            return false;
        }
        // No higher than the highest of them, and so not as far aside.
        let share = ((highest - at.z) / up).min(1.0);
        let round = vec3(0.1, 0.1, 0.1);
        let mut odd = 0_u32;
        self.near(least(at, at + way * share) - round, most(at, at + way * share) + round, |tri| {
            if let Some(place) = many[..count].iter().position(|&one| one == tri.piece)
                && !past(tri) && meets(&tri.at, at, way).is_some()
            {
                odd ^= 1 << place;
            }
        });
        odd != 0
    }

    /// Whether the body stands or hangs with its feet at `feet` and touches
    /// nothing.
    pub fn fits(&self, body: &Body, feet: Vec3) -> bool {
        let reach = body.radius - 0.02;
        let (a, b) = body.line(feet);
        let round = vec3(reach, reach, reach);
        let mut free = true;
        self.near_while(a - round, b + round, |tri| {
            let (p, q) = nearest_line_on(&tri.at, a, b);
            let gap = p - q;
            free = gap.dot(gap) >= reach * reach;
            free
        });
        free && !self.inside(lerp(a, b, 0.5))
    }

    /// The deepest thing the body is in, and the way out of it.
    pub fn push(&self, body: &Body, feet: Vec3) -> Option<Push> {
        let (a, b) = body.line(feet);
        let round = vec3(body.radius, body.radius, body.radius);
        let mut deepest: Option<Push> = None;
        self.near(a - round, b + round, |tri| {
            let (p, q) = nearest_line_on(&tri.at, a, b);
            let gap = p - q;
            let length = gap.length();
            let depth = body.radius - length;
            if depth > 0.0 && deepest.is_none_or(|push| depth > push.depth) {
                let way = if length > 1e-4 { gap * (1.0 / length) } else { tri.normal };
                deepest = Some(Push { way, depth });
            }
        });
        deepest
    }
}

/// Whether `at` is inside the one closed thing these triangles are.
fn inside_of(tris: &[Tri], at: Vec3) -> bool {
    let odd = |lean: (f32, f32)| {
        let way = vec3(lean.0, lean.1, 1.0) * 100_000.0;
        // What is under it, or further to a side than it leans by there, is not met.
        let past = |tri: &Tri| {
            let up = tri.high.z - at.z;
            let by = up * 0.03 + 0.01;
            up < 0.0 || tri.high.x < at.x - by || tri.low.x > at.x + by || tri.high.y < at.y - by || tri.low.y > at.y + by
        };
        tris.iter().filter(|tri| !past(tri) && meets(&tri.at, at, way).is_some()).count() % 2 == 1
    };
    let (first, second) = (odd((0.013_7, 0.017_3)), odd((-0.019_1, 0.011_9)));
    if first == second { first } else { odd((0.007_7, -0.021_1)) }
}
