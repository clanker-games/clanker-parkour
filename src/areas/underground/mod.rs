//! The underground: a round old station under the street, far down, and lines that go out from
//! it through vaulted tunnels to stations that no train has come to for years. Up in the city
//! one looks for one's own way. Down here the way is laid, with a choice now and then, and what
//! counts is how well one takes it: each line is a course to race friends along, from the hall
//! where all of them begin to the station at its end, where stairs go up into the day.
//!
//! It is a part of the one island, under it, so it is walked down to from the plaza by the home.
//! All of it is lower than [`DEEP`], which nothing of the island is, and that alone says which of
//! the two an eye or a runner is in. The sun does not come here: lamps are what lights it.

use std::sync::OnceLock;

use super::*;
use crate::shapes::{Shape, rings};
use dig::{CAR, Dig, Look, ROOF, Size, Under};
pub use gate::Gate;

mod dig;
mod freight;
mod gate;
mod gold;
mod green;
mod hall;
mod night;
mod orange;
mod red;
mod station;
mod teal;
mod twin;

/// All that is lower than this is the underground, and nothing else is.
pub const DEEP: f32 = -25.0;
/// How far down one is lost, who fell out of it.
pub const BOTTOM: f32 = -420.0;
/// How high the floor of the hall is, and where its middle is.
pub const HALL: Vec3 = vec3(232.0, 209.0, -130.0);
/// How far over a pool's bed its water is.
pub const WADE: f32 = 7.0;

/// What gives light, and the thing it is in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lamp {
    pub at: Vec3,
    pub turn: f32,
    /// How far down from level the way of `turn` goes, for one in a roof that goes down.
    pub tilt: f32,
    pub reach: f32,
    pub light: Color,
}

/// Water in a trench: along its middle from one place to the other, how far it is to each side
/// and how high its bed is.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pool {
    from: Vec2,
    to: Vec2,
    half: f32,
    bed: f32,
}

/// A place along a tunnel, and how far the masonry goes from it to each side, down and up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cut {
    pub at: Vec3,
    /// The way it goes on, and up by how much for each unit of that, and how deep its trench is.
    way: Vec3,
    pub deep: f32,
    pub half: f32,
    pub low: f32,
    pub high: f32,
}

/// A way down from the island: what is open to the sky of it, and as far as one sees that from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mouth {
    pub open: Rect,
    pub sees: Rect,
    /// How high its landing is: who is lower is in a tunnel under it.
    pub foot: f32,
}

/// The ways down: by the home, at the west end of the street, on the quay of the harbor and by
/// the garage.
pub const GATES: [Gate; 4] = [hall::GATE, gold::GATE, teal::GATE, orange::GATE];

/// All that is made of the underground, before it is a part of the town.
#[derive(Default)]
pub struct Works {
    parts: Vec<Part>,
    named: Named,
    shapes: Vec<Shape>,
    lamps: Vec<Lamp>,
    pools: Vec<Pool>,
    cuts: Vec<Vec<Cut>>,
}

impl Works {
    /// A mesh of its own, made by `make` for the name it gets, in the island's own places.
    fn mesh(&mut self, kind: &str, make: impl FnOnce(&'static str) -> Shape) {
        // It is made once and there for good.
        let name: &'static str = Box::leak(format!("{kind}_{}", self.shapes.len()).into_boxed_str());
        self.shapes.push(make(name));
        let id = self.parts.len() as u32;
        self.parts.push(Part::new(Form::Solid { name }, Vec3::ZERO, 0.0, paint::STONE, (Area::Underground.tag(), id)));
    }

    fn lamp(&mut self, at: Vec3, turn: f32, reach: f32, light: Color) {
        self.lamps.push(Lamp { at, turn, tilt: 0.0, reach, light });
    }

    fn pool(&mut self, from: Vec3, to: Vec3, half: f32, deep: f32) {
        let bed = from.z - deep;
        self.pools.push(Pool { from: from.ground(), to: to.ground(), half, bed });
        let way = (to - from).ground();
        let size = vec3(way.length() + 2.0, half * 2.0 + 2.0, 1.0);
        let at = ((from + to) * 0.5).ground().at_height(bed + WADE - 0.5);
        let mut water = Part::new(Form::Block { size }, at, way.angle(), paint::WATER, ("water", self.parts.len() as u32));
        water.hard = false;
        self.parts.push(water);
    }

    /// Sets things about a place of the island.
    fn b(&mut self, at: Vec3, turn: f32) -> Build<'_> {
        Build { parts: &mut self.parts, named: &mut self.named, area: Area::Underground, at, turn }
    }
}

/// The underground, worked out once.
fn works() -> &'static Works {
    static WORKS: OnceLock<Works> = OnceLock::new();
    WORKS.get_or_init(|| {
        let mut works = Works::default();
        hall::build(&mut works);
        gold::build(&mut works);
        teal::build(&mut works);
        orange::build(&mut works);
        night::build(&mut works);
        red::build(&mut works);
        let end = green::build(&mut works);
        freight::build(&mut works, end);
        twin::build(&mut works);
        hall::map(&mut works);
        works
    })
}

/// Its parts, and what is named on it, as a part of the island.
pub(super) fn build(parts: &mut Vec<Part>, named: &mut Named) {
    let works = works();
    let first = parts.len() as u32;
    parts.extend(works.parts.iter().map(|part| Part { tag: (part.tag.0, part.tag.1 + first), ..*part }));
    named.marks.extend(works.named.marks.iter().copied());
    named.lines.extend(works.named.lines.iter().copied());
    named.tricks.extend(works.named.tricks.iter().copied());
    named.flows.extend(works.named.flows.iter().cloned());
}

/// Its meshes, as the text of `assets/tunnels.mesh`.
pub fn text() -> String {
    let head = "# The tunnels of the underground, each a solid of a scene. Written by\n\
                # `cargo run -q --example shapes` from src/areas/underground/: change that.\n";
    crate::shapes::written(head, works().shapes.clone())
}

/// What is dug out of the ground for the ways down.
pub fn mouths() -> [Mouth; 4] {
    GATES.map(|gate| gate.mouth())
}

/// How high the floor of the tunnel or the hall is that `at` is in, or the bed of its trench: the
/// lowest there is for feet there. None on the stairs, which are over any.
pub(super) fn floor(at: Vec3) -> Option<f32> {
    if (at - HALL).ground().length() < hall::OUT {
        return Some(HALL.z);
    }
    let mut near: Option<(f32, f32)> = None;
    for cut in works().cuts.iter().flatten() {
        let off = (at - cut.at).ground().length();
        let within = off < cut.half + 12.0 && at.z > cut.at.z - cut.deep - 12.0 && at.z < cut.at.z + cut.high;
        if within && near.is_none_or(|near| off < near.0) {
            // On a slope the floor is not as high there as at the cut.
            near = Some((off, cut.at.z - cut.deep + (at - cut.at).ground().dot(cut.way.ground()) * cut.way.z));
        }
    }
    near.map(|near| near.1)
}

/// Every tunnel, in short steps from the hall on.
pub fn cuts() -> &'static [Vec<Cut>] {
    &works().cuts
}

/// The lamps, all of them.
pub fn lamps() -> &'static [Lamp] {
    &works().lamps
}

/// Where water drips: along the pools, on the water, now by one wall and now by the other.
pub fn drips() -> &'static [Vec3] {
    static AT: OnceLock<Vec<Vec3>> = OnceLock::new();
    const EACH: f32 = 110.0;
    AT.get_or_init(|| {
        let along = |pool: &Pool| {
            let way = pool.to - pool.from;
            let (count, side) = ((way.length() / EACH).ceil().max(1.0) as usize, vec2(-way.y, way.x).normalized() * (pool.half * 0.6));
            let (from, high) = (pool.from, pool.bed + WADE);
            (0..count).map(move |n| (from + way * ((n as f32 + 0.5) / count as f32) + side * if n % 2 == 0 { 1.0 } else { -1.0 }).at_height(high))
        };
        // Pools of a bend are short and many: a place too near the last is none.
        let mut kept: Vec<Vec3> = Vec::new();
        for at in works().pools.iter().flat_map(along) {
            if kept.iter().all(|one| (*one - at).length() > EACH * 0.7) {
                kept.push(at);
            }
        }
        kept
    })
}

/// Whether feet at `at` are in water down here.
pub(super) fn wet(at: Vec3) -> bool {
    at.z < DEEP && works().pools.iter().any(|pool| {
        let way = pool.to - pool.from;
        let off = at.ground() - pool.from;
        let along = off.dot(way) / way.dot(way);
        (at.z - pool.bed).abs() < WADE - 1.0 && (-0.01..1.01).contains(&along) && (off - way * along).length() < pool.half + 1.0
    })
}

/// How far down an eye is: 0 on the island, and 1 where no day comes.
pub fn depth(eye: Vec3) -> f32 {
    ((-22.0 - eye.z) / 40.0).clamp(0.0, 1.0)
}

/// Whether one who is at `at` has fallen out of it all: lower than `fallen` by the island, or
/// out of the underground.
pub fn is_lost(at: Vec3, fallen: f32) -> bool {
    at.z < BOTTOM || at.z < fallen && !under(at)
}

/// Whether there is anything of the underground anywhere under `at` or over it.
fn under(at: Vec3) -> bool {
    static REACH: OnceLock<Vec<Rect>> = OnceLock::new();
    let all = REACH.get_or_init(|| {
        let of = |shape: &Shape| {
            let (low, high) = shape.corners.iter().fold((shape.corners[0], shape.corners[0]), |(low, high), at| {
                (vec3(low.x.min(at.x), low.y.min(at.y), 0.0), vec3(high.x.max(at.x), high.y.max(at.y), 0.0))
            });
            Rect::new(low.x, low.y, high.x - low.x, high.y - low.y)
        };
        works().shapes.iter().map(of).chain(GATES.map(|gate| gate.reach())).collect()
    });
    all.iter().any(|rect| rect.contains(at.ground()))
}

/// The light over an eye `deep` down, from the sun on the island to none of it here, where there
/// is only as much as one needs to see where feet go, and the lamps do the rest. In the tag house
/// it is the light of a room with windows all round.
pub fn light(d: &mut DrawList, camera: &Camera3, horizon: Color, deep: f32, soft: &crate::LightTuning) {
    let mix = |a: Color, b: Color| {
        let one = |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * deep).round() as u8;
        Color::rgba(one(a.r, b.r), one(a.g, b.g), one(a.b, b.b), one(a.a, b.a))
    };
    let dark = Color::hex(0x1c_22_38);
    let far = mix(horizon, dark);
    let toward = crate::LIGHT + (vec3(0.25, 0.3, 1.1) - crate::LIGHT) * deep;
    let (lit, shade) = (mix(crate::TINT.0, Color::rgba(30, 34, 70, 150)), mix(crate::TINT.1, Color::rgba(30, 32, 70, 128)));
    let house = taghouse::within_it(camera.from);
    let toward = toward + (vec3(-0.35, 0.5, 1.15) - toward) * house;
    let shade = taghouse::shade(shade, house);
    let haze = (crate::HAZE.0 + (160.0 - crate::HAZE.0) * deep, crate::HAZE.1 + (820.0 - crate::HAZE.1) * deep);
    // What a corner sinks to goes dark with the light, or it would be the lighter place.
    let corner = mix(Color::rgb(46, 42, 76), Color::rgb(8, 10, 22));
    let most = f32::from(soft.corner) + (f32::from(soft.corner_within) - f32::from(soft.corner)) * house.max(deep);
    d.clear(far);
    let scene = d.scene(*camera)
        .light(toward)
        .soft()
        .tint(lit, shade)
        .haze(far, haze.0, haze.1)
        .sky(mix(Color::hex(0x6f_a8_dc), dark), far)
        .shadows(soft.shadow_reach)
        .shadow_steps(if house > 0.5 { 1 } else { 2 })
        .shadow_spread(soft.shadow_spread);
    if most > 0.0 || soft.bounce > 0.0 {
        scene.corners(corner.with_alpha(most.round() as u8), soft.corner_reach).bounce(soft.bounce);
    }
}

/// What is seen from an eye: whether of the island, and whether of what is under it.
pub fn seen_from(eye: Vec3) -> (bool, impl Fn(Vec3, f32) -> bool) {
    let within = |rect: Rect, by: f32| Rect::new(rect.x - by, rect.y - by, rect.w + by * 2.0, rect.h + by * 2.0).contains(eye.ground());
    let below = eye.z < -4.0;
    let island = !below || mouths().iter().any(|mouth| eye.z > mouth.foot && within(mouth.sees, 0.0));
    (island, move |at: Vec3, round: f32| {
        below || mouths().iter().any(|mouth| {
            // From the island one sees down a mouth, and no further than the landing at the foot of its stairs.
            let rect = mouth.sees;
            let near = |rect: Rect, by: f32, at: Vec2| Rect::new(rect.x - by, rect.y - by, rect.w + by * 2.0, rect.h + by * 2.0).contains(at);
            near(mouth.open, 260.0, eye.ground()) && round < 150.0 && near(rect, 40.0, at.ground())
        })
    })
}

/// How far from an eye a lamp is lit, and what it hangs in is drawn. The engine has 32 to a scene.
const LIT: f32 = 460.0;
const LIGHTS: usize = 26;

/// Between which heights the light of the lamps comes up for an eye that goes down: from none of it
/// in the street, where the day outshines it, to all of it about half way down the stairs.
const COMES_UP: (f32, f32) = (6.0, -54.0);

/// How much of the lamps' light an eye at `eye` sees, from 0 to 1. What shines in them is seen
/// from anywhere.
pub fn lamplight(eye: Vec3) -> f32 {
    crate::pose::ease(COMES_UP.0, COMES_UP.1, eye.z)
}

/// Draws the lamps near `eye` that can be seen from there.
pub fn draw(d: &mut DrawList, eye: Vec3, ahead: Vec2) {
    let (_, sees) = seen_from(eye);
    let light = lamplight(eye);
    // Those behind light nothing that is seen but what they are next to.
    let far = |lamp: &Lamp| {
        let off = lamp.at - eye;
        let back = (-off.ground().dot(ahead) - 60.0).max(0.0);
        off.length() + back * 4.0 - lamp.reach * 0.5
    };
    let mut near: Vec<(f32, usize, &Lamp)> = (works().lamps.iter().enumerate())
        .map(|(k, lamp)| (far(lamp), k, lamp))
        .filter(|(far, _, lamp)| *far < LIT && sees(lamp.at, 10.0))
        .collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    // The first of those that there is no light left for: one is dark by the time it takes a place there.
    let next = near.get(LIGHTS).map_or(f32::INFINITY, |(far, ..)| *far);
    for (rank, &(far, k, lamp)) in near.iter().enumerate() {
        let id = k as u32;
        let (sin, cos) = trig::sin_cos(lamp.tilt);
        let up = (Vec2::from_angle(lamp.turn) * sin).at_height(cos);
        let lies = Turn3::about_z(lamp.turn) * Turn3::about(vec3(0.0, 1.0, 0.0), lamp.tilt);
        for (size, over, light, shine) in [(vec3(12.0, 3.0, 1.4), 0.7, lamp.light, 1.0), (vec3(13.0, 4.0, 1.2), 1.9, paint::SLATE, 0.0)] {
            let foot = lamp.at + up * over - vec3(0.0, 0.0, size.z / 2.0);
            d.block(foot, size, light).orient(lies).no_shadow().shine(shine).tag("lamp", id);
        }
        if rank < LIGHTS && light > 0.0 {
            // The last of them come up as one gets near, so that none is there at once.
            let strength = 1.15 * light * ((LIT - far) / 120.0).min((next - far) / 120.0).clamp(0.0, 1.0);
            d.lamp(lamp.at - vec3(0.0, 0.0, 6.0), lamp.reach, lamp.light).strength(strength).tag("light", id);
        }
    }
}
