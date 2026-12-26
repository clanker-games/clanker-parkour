//! What a line of the underground is dug with: a [`Dig`] goes along the middle of the track, a
//! straight, a bend or a slope at a time, and leaves a vaulted tunnel behind it. The tunnel's
//! walls, its floor and the beds of its trenches are meshes along that way, so a bend has no
//! seam and no corner, `assets/tunnels.mesh`, which the `shapes` example writes.
//!
//! What stands in the tunnel is set as in any area, by a `Build` whose zero is where the dig is
//! and whose x is the way ahead, and each place feet come to is a leg of the line's own race.

use super::super::*;
use super::Works;
use crate::shapes::{Shape, Skin};

/// How thick the masonry is, the floor, which is the sides of a trench too, and how far under the
/// floor the walls go, where nothing else is said.
const THICK: f32 = 6.0;
const FLOOR: f32 = 30.0;
const FOOT: f32 = 40.0;
/// How much further down the walls go than the floor does.
const MORE: f32 = FOOT - FLOOR;
/// Where the stripe in the line's color is on the walls.
const STRIPE: (f32, f32) = (13.0, 18.0);
/// The most degrees two pieces of a bend are apart.
const FACET: f32 = 9.0;
/// How many rings one mesh has: it may have 256 corners, and a ring has 26.
const RINGS: usize = 9;

/// How wide a tunnel is from its middle, how high its walls are to where the vault begins, and
/// how high that is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Size {
    pub half: f32,
    pub wall: f32,
    pub high: f32,
}

/// What a line looks like: its walls, its stripe, its vault and its floor, by the palette's keys.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub tiles: Skin,
    pub stripe: Skin,
    pub vault: Skin,
    pub floor: Skin,
    /// What its lamps give.
    pub light: Color,
    pub paint: Color,
    /// Whether a train ever went along it.
    pub rails: bool,
}

/// What is under the feet from a ring on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Under {
    Floor,
    /// A trench so deep, and whether there is water in it.
    Trench(f32, bool),
}

#[derive(Clone, Copy, Debug)]
struct Ring {
    at: Vec3,
    /// The way it is square to, and how much wider it is there where two pieces meet askew.
    way: Vec2,
    stretch: f32,
    size: Size,
    under: Under,
    foot: f32,
    parted: bool,
}

/// Something under way through the ground.
pub struct Dig<'a> {
    works: &'a mut Works,
    pub(super) look: Look,
    at: Vec3,
    turn: f32,
    pub(super) size: Size,
    under: Under,
    foot: f32,
    parted: bool,
    rings: Vec<Ring>,
    from: Vec3,
    pub(super) legs: Vec<(Go, Vec3)>,
    /// How far it is since the last lamp, and since something was pasted on a wall.
    dark: f32,
    bare: f32,
    pasted: usize,
}

impl<'a> Dig<'a> {
    pub fn new(works: &'a mut Works, look: Look, at: Vec3, turn: f32, size: Size) -> Dig<'a> {
        let mut dig = Dig { works, look, at, turn, size, under: Under::Floor, foot: FOOT, parted: false, rings: Vec::new(), from: at, legs: Vec::new(), dark: 40.0, bare: 60.0, pasted: 0 };
        dig.ring(1.0);
        dig
    }

    fn ring(&mut self, stretch: f32) {
        self.rings.push(Ring { at: self.at, way: Vec2::from_angle(self.turn), stretch, size: self.size, under: self.under, foot: self.foot, parted: self.parted });
    }

    /// Sets things from where it is.
    pub fn b(&mut self) -> Build<'_> {
        Build { parts: &mut self.works.parts, named: &mut self.works.named, area: Area::Underground, at: self.at, turn: self.turn }
    }

    /// A place from where it is: so far ahead, to the right and up.
    pub fn place(&self, at: Vec3) -> Vec3 {
        let ahead = Vec2::from_angle(self.turn);
        (self.at.ground() + ahead * at.x + ahead.perpendicular() * at.y).at_height(self.at.z + at.z)
    }

    /// Where it is and the way it goes.
    pub fn here(&self) -> (Vec3, f32) {
        (self.at, self.turn)
    }

    /// Sets what comes next from another place and another way. Nothing is dug from there.
    pub fn there(&mut self, (at, turn): (Vec3, f32)) {
        (self.at, self.turn) = (at, turn);
    }

    /// From here on a low wall with posts on it goes along the middle, or no more.
    pub fn parted(&mut self, parted: bool) {
        self.parted = parted;
        self.rings.last_mut().expect("it has begun").parted = parted;
    }

    /// Straight ahead, `rise` up over all of it.
    pub fn slope(&mut self, long: f32, rise: f32) {
        // A slope is kept in short pieces, so that its pattern and its light go with it.
        let count = (long / 90.0).ceil().max(1.0);
        for _ in 0..count as u32 {
            self.bare += long / count;
            if self.bare > 150.0 && long / count > 30.0 {
                self.paste(long / count / 2.0, rise / count / 2.0);
            }
            self.at = self.place(vec3(long / count, 0.0, rise / count));
            self.ring(1.0);
            self.dark += long / count;
            self.hangs();
        }
    }

    pub fn go(&mut self, long: f32) {
        self.slope(long, 0.0);
    }

    /// Round a bend of so many degrees, to the right or for less than none to the left, whose
    /// middle is `radius` off, and `rise` up over all of it.
    pub fn bend(&mut self, degrees: f32, radius: f32, rise: f32) {
        let count = (degrees.abs() / FACET).ceil().max(1.0);
        let each = degrees.to_radians() / count;
        let long = 2.0 * radius * trig::sin(each.abs() / 2.0);
        for k in 1..=count as u32 {
            self.turn += each / 2.0;
            self.at = self.place(vec3(long, 0.0, rise / count));
            self.turn += each / 2.0;
            self.ring(1.0 / trig::cos(each / 2.0));
            self.dark += long;
            // One who runs it goes from place to place in straight lines.
            if k % 3 == 0 || k == count as u32 {
                self.leg(Go::Run, Vec3::ZERO);
            }
            self.hangs();
        }
    }

    /// A poster on a wall, now on the one side and now on the other: what was on in the city when
    /// the last train went.
    fn paste(&mut self, x: f32, up: f32) {
        let side = if self.pasted.is_multiple_of(2) { 1.0 } else { -1.0 };
        let half = self.size.half;
        let y = move |over: f32| side * (half - 0.14 - over);
        let kind = self.pasted;
        (self.bare, self.pasted) = (0.0, self.pasted + 1);
        let put = |b: &mut Build, over: f32, aside: f32, low: f32, size: Vec2, paint: Color| {
            b.seen(vec3(x + aside, y(over), up + low), vec3(size.x, 0.4, size.y), paint);
        };
        let line = |b: &mut Build, over: f32, a: Vec2, c: Vec2, thick: f32, paint: Color| {
            let at = |v: Vec2| vec3(x + v.x, y(over), up + v.y);
            b.plank(at(a), at(c), 0.4, thick, paint).hard = false;
        };
        let mut b = self.b();
        let b = &mut b;
        put(b, 0.0, 0.0, 7.0, vec2(30.0, 21.0), paint::WHITE);
        match kind % 5 {
            // Hills with the sun over them.
            0 => {
                put(b, 0.2, 0.0, 8.2, vec2(27.6, 18.6), paint::TEAL);
                put(b, 0.4, 6.0, 17.0, vec2(6.0, 6.0), paint::GOLD);
                line(b, 0.5, vec2(-13.0, 9.0), vec2(-3.0, 18.0), 2.4, paint::WHITE);
                line(b, 0.5, vec2(-3.0, 18.0), vec2(11.0, 9.6), 2.4, paint::WHITE);
                put(b, 0.6, 0.0, 8.2, vec2(27.6, 3.0), paint::LEAF);
            }
            // Stripes.
            1 => {
                for (k, paint) in [paint::BRICK, paint::ORANGE, paint::GOLD, paint::TEAL, paint::BLUE].into_iter().enumerate() {
                    put(b, 0.2, -11.0 + 5.5 * k as f32, 8.4, vec2(5.5, 6.0 + 3.0 * k as f32), paint);
                }
            }
            // One who runs.
            2 => {
                put(b, 0.2, 0.0, 8.2, vec2(27.6, 18.6), paint::ORANGE);
                put(b, 0.4, 3.4, 21.6, vec2(3.4, 3.4), paint::WHITE);
                line(b, 0.4, vec2(2.4, 21.0), vec2(-1.4, 15.4), 3.0, paint::WHITE);
                line(b, 0.4, vec2(-1.4, 15.4), vec2(3.4, 13.0), 2.0, paint::WHITE);
                line(b, 0.4, vec2(3.4, 13.0), vec2(2.0, 9.4), 2.0, paint::WHITE);
                line(b, 0.4, vec2(-1.4, 15.0), vec2(-7.4, 11.6), 2.0, paint::WHITE);
                line(b, 0.4, vec2(1.8, 19.8), vec2(7.0, 17.4), 1.7, paint::WHITE);
                line(b, 0.4, vec2(1.6, 19.6), vec2(-4.0, 19.6), 1.7, paint::WHITE);
            }
            // Boats.
            3 => {
                put(b, 0.2, 0.0, 8.2, vec2(27.6, 18.6), paint::BLUE);
                put(b, 0.4, 0.0, 8.2, vec2(27.6, 5.0), paint::WATER);
                put(b, 0.6, 0.0, 12.0, vec2(12.0, 2.4), paint::BRICK);
                line(b, 0.5, vec2(-1.0, 25.0), vec2(6.6, 15.4), 2.2, paint::WHITE);
                line(b, 0.5, vec2(-1.0, 25.0), vec2(-1.0, 14.4), 1.2, paint::WHITE);
            }
            // The moon over a town.
            _ => {
                put(b, 0.2, 0.0, 8.2, vec2(27.6, 18.6), paint::SLATE);
                put(b, 0.4, -7.0, 19.0, vec2(4.6, 4.6), paint::GOLD);
                for (at, high) in [(-10.0, 6.0), (-4.6, 9.0), (1.4, 5.0), (6.0, 12.0), (11.0, 7.0)] {
                    put(b, 0.5, at, 8.2, vec2(5.0, high), paint::GLASS);
                }
            }
        }
    }

    /// A lamp under the vault, where the last one is far enough back.
    fn hangs(&mut self) {
        if self.dark >= 84.0 {
            self.lamp(vec3(0.0, 0.0, self.size.high - 6.0), 120.0);
        }
    }

    /// From here on what is under the feet is another.
    pub fn under(&mut self, under: Under) {
        self.under = under;
        self.rings.last_mut().expect("it has begun").under = under;
    }

    /// From a step further on trenches may be so deep: the walls and the floor go down that far.
    pub fn deep(&mut self, deep: f32) {
        self.foot = deep + 5.0 + MORE;
        self.at = self.place(vec3(1.0, 0.0, 0.0));
        self.ring(1.0);
    }

    /// From a step further on the tunnel is as wide and as high as this.
    pub fn size(&mut self, size: Size) {
        self.size = size;
        self.at = self.place(vec3(4.0, 0.0, 0.0));
        self.ring(1.0);
    }

    /// Where the race begins.
    pub fn begins(&mut self, at: Vec3) {
        self.from = self.place(at);
    }

    /// The next place feet come to, from where it is, and what gets them there.
    pub fn leg(&mut self, by: Go, at: Vec3) {
        let at = self.place(at);
        self.legs.push((by, at));
    }

    /// The race so far is a line of the island's own.
    pub fn race(&mut self, name: &'static str, level: Level) {
        let legs = std::mem::take(&mut self.legs);
        self.works.named.flows.push(Flow { area: Area::Underground, name, level, from: self.from, legs });
    }

    /// A lamp at a place from where it is, that lights `reach` round it.
    pub fn lamp(&mut self, at: Vec3, reach: f32) {
        let (at, light) = (self.place(at), self.look.light);
        self.works.lamp(at, self.turn, reach, light);
        self.dark = 0.0;
    }

    /// Ends the tunnel: what was dug is made into meshes.
    pub fn done(self) -> &'a mut Works {
        let Dig { works, look, rings, .. } = self;
        let mut cuts = Vec::new();
        for two in rings.windows(2) {
            let (a, b) = (&two[0], &two[1]);
            let count = ((b.at - a.at).length() / 16.0).ceil();
            let level = (b.at - a.at).ground();
            // Up a step it is as high as before it until it is over.
            let rise = if level.length() > 2.0 { (b.at.z - a.at.z) / level.length() } else { 0.0 };
            let deep = if let Under::Trench(deep, _) = a.under { deep } else { 0.0 };
            cuts.extend((0..count as u32).map(|k| super::Cut {
                at: a.at + (b.at - a.at) * (k as f32 / count),
                way: level.normalized().at_height(rise),
                deep,
                half: b.size.half + THICK,
                low: -b.foot,
                high: b.size.high + THICK,
            }));
        }
        works.cuts.push(cuts);
        for pieces in split(&rings, RINGS, |_, _| true) {
            works.mesh("tunnel", |name| tunnel(name, pieces, &look));
        }
        let floor = |ring: &Ring| ring.under;
        for two in rings.windows(2).filter(|two| two[0].parted) {
            let way = (two[1].at - two[0].at).ground();
            let mut b = works.b((two[0].at + two[1].at) * 0.5, way.angle());
            // Down into the trenches, and a little into the next.
            b.block(vec3(0.0, 0.0, -MORE * 2.0), vec3(way.length() + 0.5, 4.0, PARTS + MORE * 2.0 - 1.4), paint::WHITE);
            b.block(vec3(0.0, 0.0, PARTS - 1.4), vec3(way.length() + 0.7, 5.0, 1.4), look.paint);
            // Posts on it to the vault, or its top would be the quickest way of all.
            b.block(vec3(way.length() / 2.0 - 4.0, 0.0, PARTS), vec3(5.0, 6.6, two[1].size.high - PARTS), paint::WHITE);
        }
        if look.rails {
            for pieces in split(&rings, 5, |a, b| floor(a) == floor(b)) {
                if floor(&pieces[0]) == Under::Floor {
                    let shape = rails("", pieces);
                    if !shape.corners.is_empty() {
                        works.mesh("rail", |name| Shape { name, ..shape });
                        works.parts.last_mut().expect("the one just made").hard = false;
                    }
                }
            }
        }
        for pieces in split(&rings, 60, |a, b| floor(a) == floor(b)) {
            match floor(&pieces[0]) {
                Under::Floor => works.mesh("floor", |name| bed(name, pieces, 0.0, look.floor)),
                Under::Trench(deep, wet) => {
                    works.mesh("floor", |name| bed(name, pieces, -deep, (look.floor.0, look.floor.1 - 6)));
                    if wet {
                        for two in pieces.windows(2) {
                            works.pool(two[0].at, two[1].at, two[0].size.half, deep);
                        }
                    }
                }
            }
        }
        works
    }
}

/// `rings` in pieces of at most `most`, each beginning with the ring the last one ends with, and
/// no two spans in one that are not `alike`.
fn split(rings: &[Ring], most: usize, alike: impl Fn(&Ring, &Ring) -> bool) -> Vec<&[Ring]> {
    let mut pieces = Vec::new();
    let mut first = 0;
    for k in 1..rings.len() {
        let last = k + 1 == rings.len();
        if last || k - first + 1 >= most || !alike(&rings[first], &rings[k]) {
            pieces.push(&rings[first..=k]);
            first = k;
        }
    }
    pieces
}

/// A place of a ring's section: `out` to the right and `up`.
fn on(ring: &Ring, out: f32, up: f32) -> Vec3 {
    let at = ring.at + (ring.way.perpendicular() * (out * ring.stretch)).at_height(up);
    let tidy = |x: f32| (x * 100.0).round() / 100.0 + 0.0;
    vec3(tidy(at.x), tidy(at.y), tidy(at.z))
}

/// Half of a section from its foot to the top, as far `out` and `up` as its inside, or that much
/// further as its outside: 13 places in all, from the right foot over to the left.
fn section(size: Size, foot: f32, more: f32) -> Vec<(f32, f32)> {
    let Size { half, wall, high } = size;
    let half = half + more;
    let mut places = vec![(half, -foot), (half, STRIPE.0), (half, STRIPE.1), (half, wall)];
    for k in 1..6 {
        let (sin, cos) = trig::sin_cos(std::f32::consts::PI * k as f32 / 6.0);
        places.push((half * cos, wall + (high - wall + more) * sin));
    }
    places.extend([(-half, wall), (-half, STRIPE.1), (-half, STRIPE.0), (-half, -foot)]);
    places
}

/// The walls and the vault along some rings, closed: an inside, an outside and what joins them.
fn tunnel(name: &'static str, rings: &[Ring], look: &Look) -> Shape {
    let mut corners = Vec::new();
    for ring in rings {
        for more in [0.0, THICK] {
            corners.extend(section(ring.size, ring.foot, more).into_iter().map(|(out, up)| on(ring, out, up)));
        }
    }
    let many = section(rings[0].size, FOOT, 0.0).len();
    let at = |ring: usize, outer: bool, k: usize| ring * many * 2 + usize::from(outer) * many + k;
    let mut faces = Vec::new();
    let mut four = |a: usize, b: usize, c: usize, d: usize, skin: Skin| faces.extend([([a, b, c], skin), ([a, c, d], skin)]);
    let outside: Skin = ('f', 0);
    for ring in 1..rings.len() {
        for k in 1..many {
            let skin = match k {
                1 | 12 | 3 | 10 => look.tiles,
                2 | 11 => look.stripe,
                _ => (look.vault.0, look.vault.1 + [0, 2, 0, 0, 2, 0][k - 4]),
            };
            four(at(ring - 1, false, k - 1), at(ring - 1, false, k), at(ring, false, k), at(ring, false, k - 1), skin);
            four(at(ring - 1, true, k - 1), at(ring - 1, true, k), at(ring, true, k), at(ring, true, k - 1), outside);
        }
        for k in [0, many - 1] {
            four(at(ring - 1, false, k), at(ring - 1, true, k), at(ring, true, k), at(ring, false, k), outside);
        }
    }
    for ring in [0, rings.len() - 1] {
        for k in 1..many {
            four(at(ring, false, k - 1), at(ring, false, k), at(ring, true, k), at(ring, true, k - 1), look.vault);
        }
    }
    Shape { name, corners, faces, paints: Vec::new() }
}

/// A slab along some rings, its top `up` over their floor.
fn bed(name: &'static str, rings: &[Ring], up: f32, skin: Skin) -> Shape {
    let mut corners = Vec::new();
    for ring in rings {
        // A little into the walls.
        let (half, down) = (ring.size.half + 2.0, MORE - ring.foot);
        assert!(up > down + 2.0, "a trench is no deeper than its sides");
        corners.extend([(half, up), (-half, up), (-half, down), (half, down)].map(|(out, up)| on(ring, out, up)));
    }
    let mut faces = Vec::new();
    let under: Skin = (skin.0, skin.1 - 8);
    for ring in 1..rings.len() {
        for k in 0..4 {
            let (a, b) = ((ring - 1) * 4 + k, (ring - 1) * 4 + (k + 1) % 4);
            let skin = if k == 0 { skin } else { under };
            faces.extend([([a, b, b + 4], skin), ([a, b + 4, a + 4], skin)]);
        }
    }
    for ring in [0, rings.len() - 1] {
        let at = ring * 4;
        faces.extend([([at, at + 1, at + 2], under), ([at, at + 2, at + 3], under)]);
    }
    Shape { name, corners, faces, paints: Vec::new() }
}

/// How high the wall along the middle of a tunnel is, to look over at who comes the other way.
pub const PARTS: f32 = 14.0;

/// Rails and sleepers along some rings, only to look at, and none up or down a step.
fn rails(name: &'static str, rings: &[Ring]) -> Shape {
    const APART: f32 = 19.0;
    let (steel, wood): (Skin, Skin) = (('I', -6), ('W', -8));
    let (mut corners, mut faces) = (Vec::new(), Vec::new());
    // A box from one ring's section to another's, with nothing under it.
    let mut long = |a: &Ring, b: &Ring, (left, right): (f32, f32), (low, high): (f32, f32), skin: Skin| {
        let at = corners.len();
        for ring in [a, b] {
            corners.extend([(left, low), (left, high), (right, high), (right, low)].map(|(out, up)| on(ring, out, up)));
        }
        let mut four = |a: usize, b: usize, c: usize, d: usize| faces.extend([([at + a, at + b, at + c], skin), ([at + a, at + c, at + d], skin)]);
        for k in 0..3 {
            four(k, k + 1, k + 5, k + 4);
        }
        four(0, 1, 2, 3);
        four(4, 5, 6, 7);
    };
    for two in rings.windows(2) {
        let (a, b) = (&two[0], &two[1]);
        let way = b.at - a.at;
        if way.z.abs() > way.ground().length() {
            continue;
        }
        for side in [-6.0, 6.0] {
            long(a, b, (side - 0.5, side + 0.5), (-0.3, 0.8), steel);
        }
        let count = (way.length() / APART) as u32;
        for k in 0..count {
            let share = (k as f32 + 0.5) / count as f32;
            let half = 1.8 / way.length();
            let ring = |share: f32| Ring { at: a.at + way * share, way: way.ground().normalized(), stretch: 1.0, ..*a };
            long(&ring(share - half), &ring(share + half), (-9.5, 9.5), (-0.3, 0.35), wood);
        }
    }
    Shape { name, corners, faces, paints: Vec::new() }
}

/// How high a car's roof is over the track.
pub const ROOF: f32 = 24.0;
/// How long and how wide a car is.
pub const CAR: (f32, f32) = (96.0, 21.0);

/// What stands in a line's way, each set from where the dig is.
impl Dig<'_> {
    /// Something low across all of it, for a vault with no press.
    pub fn low(&mut self, x: f32) {
        let (half, color) = (self.size.half, self.look.paint);
        let mut b = self.b();
        b.block(vec3(x, 0.0, 0.0), vec3(4.0, half * 2.0, 6.8), paint::WHITE);
        b.block(vec3(x, 0.0, 6.8), vec3(4.6, half * 2.0, 1.2), color);
    }

    /// Boxes to step up on, 12 high.
    pub fn boxes(&mut self, x: f32, y: f32) {
        let mut b = self.b();
        b.block(vec3(x, y, 0.0), vec3(26.0, 20.0, 12.0), paint::WOOD);
        b.block(vec3(x - 2.0, y + 15.0, 0.0), vec3(12.0, 9.0, 7.5), paint::BAMBOO);
    }

    /// A car of an old train by the middle of its foot.
    pub fn car(&mut self, at: Vec3, turn: f32, color: Color) {
        let mut b = self.b();
        let mut car = b.from(at, turn);
        let (long, wide) = CAR;
        car.block(vec3(0.0, 0.0, 3.0), vec3(long, wide, ROOF - 4.4), color);
        car.block(vec3(0.0, 0.0, ROOF - 1.4), vec3(long - 1.0, wide - 2.0, 1.4), paint::SLATE);
        car.block(vec3(0.0, 0.0, 0.4), vec3(long - 12.0, wide - 5.0, 2.6), paint::ROAD);
        for side in [-1.0, 1.0] {
            let y = side * (wide / 2.0 + 0.05);
            for k in 0..6 {
                let x = -long / 2.0 + 8.0 + 16.0 * k as f32;
                // A door after each two windows.
                if k % 3 == 1 {
                    car.seen(vec3(x, y, 3.6), vec3(9.0, 0.5, 16.0), paint::SLATE);
                    car.seen(vec3(x, y + side * 0.2, 12.0), vec3(6.4, 0.5, 6.0), paint::GLASS);
                } else {
                    car.seen(vec3(x, y, 11.0), vec3(12.0, 0.5, 7.4), paint::GLASS);
                }
            }
            car.seen(vec3(0.0, y, 7.6), vec3(long, 0.3, 1.4), paint::WHITE);
        }
        for end in [-1.0, 1.0] {
            let x = end * (long / 2.0 + 0.05);
            car.seen(vec3(x, 0.0, 11.0), vec3(0.4, 15.0, 7.4), paint::GLASS);
            for y in [-7.0, 7.0] {
                car.seen(vec3(x, y, 5.6), vec3(0.5, 2.8, 2.0), paint::WHITE);
            }
        }
    }

    /// Digs a trench so long and so deep with nothing over it, and a leap over that.
    pub fn gap(&mut self, long: f32, deep: f32, wet: bool) {
        self.under(Under::Trench(deep, wet));
        self.go(long);
        self.under(Under::Floor);
        self.leg(Go::Leap, vec3(16.0, 0.0, 0.0));
    }

    /// Something that hangs so low over the way that it is slid under.
    pub fn shutter(&mut self, x: f32) {
        let Size { half, high, .. } = self.size;
        let color = self.look.paint;
        let mut b = self.b();
        b.block(vec3(x, 0.0, UNDER), vec3(4.0, half * 2.0 + 2.0, high - UNDER + 2.0), paint::SLATE);
        b.seen(vec3(x, 0.0, UNDER), vec3(4.6, half * 2.0, 2.0), color);
        // It is of slats, as those are that come down over a shop at night.
        for k in 1..((high - UNDER) / 7.0) as usize {
            b.seen(vec3(x, 0.0, UNDER + 7.0 * k as f32), vec3(4.5, half * 2.0, 1.2), paint::STONE);
        }
    }
}

impl Dig<'_> {
    /// A bar across all of the way, its top `up` over it.
    pub fn bar(&mut self, x: f32, up: f32) {
        let half = self.size.half + 1.0;
        let mut b = self.b();
        b.plank(vec3(x, -half, up), vec3(x, half, up), 1.6, 1.6, paint::GOLD);
    }

    /// Boards along a wall that comes near the way, to the right of it for a `side` of 1, from
    /// `from` to `to` ahead: to run along where there is nothing underfoot.
    pub fn panels(&mut self, from: f32, to: f32, side: f32) {
        const OUT: f32 = 8.0;
        let Size { half, wall, .. } = self.size;
        let color = self.look.paint;
        let mut b = self.b();
        let (long, y) = (to - from, side * (OUT + (half - OUT) / 2.0));
        b.block(vec3((from + to) / 2.0, y, -24.0), vec3(long, half - OUT, 24.0 + wall + 8.0), paint::WHITE);
        // What was once pasted there.
        for (k, paint) in [color, paint::TEAL, paint::BRICK, paint::BLUE].into_iter().enumerate().take((long / 26.0) as usize) {
            b.seen(vec3(from + 13.0 + 26.0 * k as f32, side * (OUT - 0.1), 4.0), vec3(20.0, 0.4, 22.0), paint);
        }
    }

    /// The end of a station: a wall with a way through in the middle, as wide and high as a gate's.
    pub fn end(&mut self) {
        const DOOR: (f32, f32) = (13.0, 25.0);
        let Size { half, high, .. } = self.size;
        let color = self.look.paint;
        let mut b = self.b();
        for side in [-1.0, 1.0] {
            b.block(vec3(-2.0, side * (half + DOOR.0 + 0.2) / 2.0, -4.0), vec3(5.0, half - DOOR.0 - 0.2, high + 6.0), paint::WHITE);
            b.block(vec3(-5.0, side * (DOOR.0 + 1.5), 0.0), vec3(3.0, 3.0, DOOR.1), color);
        }
        b.block(vec3(-2.0, 0.0, DOOR.1), vec3(5.0, DOOR.0 * 2.0, high - DOOR.1 + 2.0), paint::WHITE);
        b.block(vec3(-5.0, 0.0, DOOR.1), vec3(3.0, DOOR.0 * 2.0 + 6.0, 3.0), color);
    }

    /// Platforms to both sides of the track for so far ahead, and what stands on them.
    pub fn station(&mut self, long: f32) {
        const TRACK: f32 = 17.0;
        // Its own boards are on the walls.
        self.bare = -long;
        let half = self.size.half;
        let color = self.look.paint;
        let mut b = self.b();
        for side in [-1.0, 1.0] {
            let wide = half - TRACK;
            let y = side * (TRACK + wide / 2.0);
            b.block(vec3(long / 2.0, y, 0.0), vec3(long, wide, 8.0), paint::PLASTER);
            b.seen(vec3(long / 2.0, side * (TRACK + 1.4), 8.0), vec3(long, 1.6, 0.25), color);
            for k in 0..(long / 58.0) as usize {
                let x = 29.0 + 58.0 * k as f32;
                b.block(vec3(x, side * (TRACK + 8.0), 8.0), vec3(4.0, 4.0, 46.0), color);
                b.block(vec3(x + 29.0, side * (half - 4.0), 8.0), vec3(18.0, 5.0, 5.8), paint::WOOD);
                b.seen(vec3(x + 29.0, side * (half - 0.2), 22.0), vec3(26.0, 0.6, 9.0), paint::WHITE);
                b.seen(vec3(x + 29.0, side * (half - 0.4), 25.0), vec3(26.0, 0.6, 3.0), color);
            }
        }
    }
}

impl Dig<'_> {
    /// Boards across all of the way with a hole in them to dive through, `foot` over the floor
    /// and so high.
    pub fn hole(&mut self, x: f32, foot: f32, high: f32) {
        const WIDE: f32 = 15.0;
        let Size { half, high: top, .. } = self.size;
        let color = self.look.paint;
        let mut b = self.b();
        for side in [-1.0, 1.0] {
            b.block(vec3(x, side * (WIDE + half + 1.0) / 2.0, -1.0), vec3(3.0, half + 1.0 - WIDE, top + 2.0), paint::WOOD);
        }
        b.block(vec3(x, 0.0, -1.0), vec3(3.0, WIDE * 2.0, foot + 1.0), color);
        b.block(vec3(x, 0.0, foot + high), vec3(3.0, WIDE * 2.0, top - foot - high + 1.0), paint::WOOD);
        b.seen(vec3(x, 0.0, foot + high), vec3(3.6, WIDE * 2.0, 2.2), color);
        for side in [-1.0, 1.0] {
            b.seen(vec3(x, side * WIDE, 0.0), vec3(4.4, 2.0, top - 4.0), paint::BAMBOO);
        }
    }

    /// A low wall across all of the way and a pipe over it, to go under feet first: `sill` is how
    /// high the one is and `top` the top of the other.
    pub fn pipe(&mut self, x: f32, sill: f32, top: f32) {
        let Size { half, high, .. } = self.size;
        let (half, color) = (half + 1.0, self.look.paint);
        let mut b = self.b();
        b.block(vec3(x, 0.0, -1.0), vec3(2.4, half * 2.0, sill + 1.0), paint::CONCRETE);
        b.plank(vec3(x, -half, top), vec3(x, half, top), 1.4, 1.4, color);
        // What is on it leaves no way over, and hands their room.
        b.block(vec3(x, 0.0, top + 4.2), vec3(2.0, half * 2.0, high - top - 2.0), paint::WOOD);
        b.seen(vec3(x, 0.0, top + 4.2), vec3(2.6, half * 2.0, 2.0), color);
    }
}

impl Dig<'_> {
    /// Straight up or down: a wall across the way, which goes on over it or under it.
    pub fn step(&mut self, rise: f32) {
        self.at = self.place(vec3(1.0, 0.0, rise));
        self.ring(1.0);
    }

    /// A scaffold with boards that go up it, from `from` on and `long`, to a floor of them `up`
    /// over the way. It stands `deep` under that.
    pub fn scaffold(&mut self, from: f32, long: f32, up: f32, deep: f32) {
        const WIDE: f32 = 22.0;
        let color = self.look.paint;
        let mut b = self.b();
        b.plank(vec3(from, 0.0, 0.0), vec3(from + long, 0.0, up), WIDE, 2.0, paint::WOOD);
        b.block(vec3(from + long + 18.0, 0.0, up - 2.0), vec3(38.0, WIDE + 10.0, 2.0), paint::WOOD);
        for x in [from + long * 0.5, from + long, from + long + 34.0] {
            let high = up * ((x - from) / long).min(1.0) - 2.6;
            for side in [-1.0, 1.0] {
                b.block(vec3(x, side * (WIDE / 2.0 - 1.0), -deep), vec3(1.6, 1.6, high + deep), paint::BAMBOO);
            }
            b.block(vec3(x, 0.0, (high - deep) * 0.5), vec3(1.4, WIDE - 2.0, 1.4), color);
        }
    }

    /// Two smooth walls as far apart as one kicks from one to the other, so `long` from `from` on,
    /// for a way `rise` up at their end. Beside them it is by boxes, and slower.
    pub fn lane(&mut self, from: f32, long: f32, rise: f32) {
        const WIDE: f32 = 13.0;
        const HIGH: f32 = 47.0;
        const THICK: f32 = 4.0;
        let (half, color) = (self.size.half, self.look.paint);
        let mut b = self.b();
        let x = from + long / 2.0;
        for side in [-1.0, 1.0] {
            let y = side * (WIDE + THICK) / 2.0;
            b.block(vec3(x, y, 0.0), vec3(long, THICK, rise + HIGH - 4.0), paint::CONCRETE);
            b.block(vec3(x, y, rise + HIGH - 4.0), vec3(long, THICK, 4.0), color);
            // The way up it goes, on each.
            let face = side * (WIDE / 2.0 - 0.1);
            let part = b.plank(vec3(from + 6.0, face, 15.0), vec3(from + long, face, 15.0 + rise), 0.3, 3.0, color);
            part.hard = false;
            let beside = side * (WIDE / 2.0 + THICK + (half - WIDE / 2.0 - THICK) / 2.0);
            b.block(vec3(from + long - 8.0, beside, 0.0), vec3(14.0, half - WIDE / 2.0 - THICK, 11.0), paint::WOOD);
        }
    }
}
