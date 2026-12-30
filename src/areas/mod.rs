//! The areas round the street: places people go to for parkour, city and wild,
//! each built from what makes its real ones good. `docs/places.md` says which
//! places those are, what was taken from each and where it was read.
//!
//! An area is a function that sets its parts through a [`Build`], in units of its
//! own frame, and names its [`Mark`]s: tops worth getting to, by how hard they are.
//! No ledge is marked, as everywhere: a test sends runners over all of it by presses
//! alone and holds each mark to being reached, and every place reached to having a
//! way back down.
//!
//! What a runner does, which the sizes here go by: a jump from standing lands on 13
//! and holds an edge at 24, and a hop from a ledge finds one up to 12 over it. How wide a
//! gap may be, from edge to edge, the last with the press on the last step there is:
//!
//! | The far edge | at a run | at a sprint | hard here | wild here |
//! |---|---|---|---|---|
//! | on the level | 57 | 77 | 62 to 66 | 70 to 74 |
//! | 14 higher | 49 | 64 | 52 to 56 | 58 to 62 |
//! | 20 higher | 43 | 56 | 46 to 50 | 52 to 54 |
//! | 24 lower | 69 | 91 | 74 to 82 | 86 to 88 |
//! | 56 lower, with a roll | 79 | 105 | 84 to 96 | 100 to 104 |
//!
//! A sprint takes 24 to get to, so off a top 12 long it is 63 on the level. Along a wall a
//! run gets over 100 and a sprint over 126, by one bar 72 and 94, by two 110 and 122. With
//! jump held at a wall hands get to 35. `examples/lines.rs` measures it.
//! A slide goes under what has 8.4 or more under it, 9.6 here, and 43 far on the level; a run
//! wants 14.4. A dive goes through a slot 5 high or more, 7 for one that is easy, with its
//! foot 6 to 14 up, and the way under a bar wants 5 between the bar and what is below it,
//! with the top of the bar 14 to 22 over the ground one jumps from: `docs/moves.md` has it
//! all. Off anything over 56 a landing wants a roll, and over 112 nothing helps.
//! Nothing stands 3.2 to 6 high where feet go, since that is what trips a run:
//! lower is stepped on, and higher is seen and jumped.

use engine::prelude::*;

use crate::geom::Solids;

use crate::shapes::{LIMB, TRUNK};
use crate::town::{Form, Part, paint};

mod canyon;
mod cliffs;
mod concrete;
pub mod garage;
mod harbor;
mod hill;
mod medina;
pub mod narrows;
mod park;
mod roofs;
mod site;
mod street;
pub mod taghouse;
pub mod underground;
mod wood;

/// Where the land ends, and the sea begins: the island, the garage's land on its north side, and
/// the tag house's beside that, which join with no water between.
pub const LANDS: [Rect; 3] = [Rect::new(-820.0, -580.0, 1640.0, 1160.0), Rect::new(0.0, -960.0, 400.0, 380.0), Rect::new(-400.0, -960.0, 400.0, 380.0)];
/// The bed of the sea and the river, as deep as one wades, and their surface.
pub const BED: f32 = -16.0;
pub const WATER: f32 = -9.0;

/// What is dug out of the land for the sea and the river to fill. The pool of the tag house is
/// neither.
pub fn dug() -> impl Iterator<Item = Rect> {
    canyon::RIVER.into_iter().chain(cliffs::COAST).chain(harbor::BASIN).chain([narrows::CANAL])
}

/// Whether there is water at `at`, seen from above.
pub fn wet(at: Vec2) -> bool {
    !LANDS.iter().any(|land| land.contains(at)) || dug().any(|rect| rect.contains(at)) || taghouse::POOL.contains(at)
}

/// How far over the land what one steps on without a jump is the ground still: a road, a kerb.
const KERB: f32 = 3.0;

/// Whether feet at `at` are on the ground, where a race may forbid them: the land itself with
/// its roads and kerbs, and the bed of any water, however deep it is dug. Whatever stands on
/// them is not, a low wall or a raft either.
///
/// In the underground it is the floors of its tunnels, their trenches and the hall.
pub fn is_ground(at: Vec3) -> bool {
    level_of(at).is_some_and(|level| at.z < level + KERB)
}

/// How high the ground under or over `at` lies, none in the rock between two tunnels.
fn level_of(at: Vec3) -> Option<f32> {
    if at.z < underground::DEEP {
        underground::floor(at)
    } else if site::PIT.contains(at.ground()) {
        Some(site::DEEP)
    } else if wet(at.ground()) {
        Some(BED)
    } else {
        Some(0.0)
    }
}

/// Where the ground is to be seen under or over `at`, as [`is_ground`] has it: on a kerb or a road
/// where there is one, on the water where that is over it, and none where something stands on it.
pub fn ground_seen(at: Vec3, solids: &Solids) -> Option<Vec3> {
    let level = level_of(at)?;
    if at.z >= underground::DEEP && level == BED {
        return Some(at.ground().at_height(WATER));
    }
    // What stands there is over that, and a ray from in it finds nothing on its way down. The stairs
    // to the underground go down from it, and are the ground as far as the island's is.
    let deep = if at.z < underground::DEEP { 2.0 } else { level - underground::DEEP };
    let on = solids.floor(at.ground().at_height(level + KERB - 0.05), KERB + deep)?.at;
    let pool = if on.z < underground::DEEP && underground::wet(on) { underground::WADE } else { 0.0 };
    is_ground(on).then(|| on + vec3(0.0, 0.0, pool))
}

/// Whether feet at `at` are in water, or would be on its bed there.
pub fn in_water(at: Vec3) -> bool {
    if at.z < underground::DEEP { underground::wet(at) } else { at.z < WATER - 2.0 && wet(at.ground()) }
}

/// How high a gap to slide through is.
const UNDER: f32 = 9.6;

/// The part of a full run that is enough for everything easy.
pub const EASY: f32 = 0.75;

/// And nearly all of one, or of a sprint: what is wild wants all of it.
pub const HARD: f32 = 0.92;

/// How hard a place is to get to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// For one who runs, and no fast run either.
    Easy,
    /// For one who sprints well.
    Hard,
    /// Nearly not: a sprint and a press that are nearly perfect.
    Wild,
}

/// A place worth getting to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark {
    pub area: Area,
    pub name: &'static str,
    pub level: Level,
    /// Where feet are on it.
    pub at: Vec3,
}

/// One leap, from a top to a top with nothing touched between: what friends set each
/// other at a spot. How hard it is is what a test finds it to be.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line {
    pub area: Area,
    pub name: &'static str,
    pub level: Level,
    pub from: Vec3,
    pub to: Vec3,
}

/// The move a trick is done by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum By {
    /// Over low things in one run, with no speed lost.
    Vault,
    /// A jump off the top of a vault.
    Off,
    /// Along a wall, where a jump alone falls short.
    Along,
    /// From a wall to the one across from it and back, two or more in a row with no foot on
    /// the ground, for further or higher than one wall gets anyone.
    Between,
    /// Up a wall that a jump alone does not get hands on the top of.
    Up,
    /// By a bar, or more than one.
    Swing,
    /// Under what a run does not fit under, with no speed lost to speak of.
    Under,
    /// Head first through a gap that a jump does not fit through, and a roll.
    Dive,
    /// Feet first under a bar, over what is below it.
    Bar,
}

/// A place that wants a vault, a wall run or a swing: what friends set each other once
/// they have those. A test does each, and holds it to being no jump.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Trick {
    pub area: Area,
    pub name: &'static str,
    pub by: By,
    pub level: Level,
    pub from: Vec3,
    pub to: Vec3,
}

/// What gets one over a leg of a [`Flow`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Go {
    /// Feet alone, down a step or over something low too.
    Run,
    Leap,
    /// Over something that wants a press.
    Vault,
    /// A jump off the top of a vault.
    Off,
    /// Along a wall, and off it with a kick or without.
    Along,
    /// From wall to wall, by as many kicks as it takes.
    Between,
    /// Up a wall to its edge.
    Up,
    /// By as many bars as there are.
    Swing,
    /// Under something at a slide.
    Under,
    /// A leap or a run off an edge so far down that it wants a roll.
    Roll,
    /// Head first through a gap, and a roll.
    Dive,
    /// Feet first under a bar.
    Bar,
}

/// A long line: move after move at a sprint and no stop between them, through a place or
/// from one to the next. Each leg ends on its feet at a place.
#[derive(Clone, Debug, PartialEq)]
pub struct Flow {
    pub area: Area,
    pub name: &'static str,
    pub level: Level,
    pub from: Vec3,
    pub legs: Vec<(Go, Vec3)>,
}

/// What an area names on it.
#[derive(Clone, Debug, Default)]
pub struct Named {
    pub marks: Vec<Mark>,
    pub lines: Vec<Line>,
    pub tricks: Vec<Trick>,
    pub flows: Vec<Flow>,
}

/// A way over from one area to the next that never touches the ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Way {
    pub name: &'static str,
    /// By the names of the marks at its ends.
    pub from: &'static str,
    pub to: &'static str,
}

/// The ways over between areas, each gone by a test. The broken bridge between the
/// hill and the old town is one more, and a wild line.
pub const WAYS: [Way; 6] = [
    Way { name: "the old channel", from: "over the waterfall", to: "the top of the hill" },
    Way { name: "the plank to the orange stairs", from: "the far roof by the plank", to: "the first roof" },
    Way { name: "the arm of the crane", from: "the chair on the crane's arm", to: "the first roof of the front row's end" },
    Way { name: "the box by the huts", from: "the huts", to: "the first boxes" },
    Way { name: "the gangway from the flats", from: "the first deck", to: "the boxes by the quay" },
    Way { name: "the last houses of the old town", from: "the far corner's roof", to: "the roof by the long lane" },
];

/// The areas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Area {
    Hill,
    Medina,
    Roofs,
    Site,
    Harbor,
    Concrete,
    Park,
    Cliffs,
    Wood,
    Canyon,
    Garage,
    /// The street in the middle, whose houses are the town's own: `src/town.rs`.
    Street,
    /// The house to play tag in, beside the garage. It is not one of [`Area::ALL`], as it has no
    /// race and no line of each kind.
    Taghouse,
    /// Under all of them.
    Underground,
}

impl Area {
    /// All round the street.
    pub const ALL: [Area; 11] = [
        Area::Hill, Area::Medina, Area::Roofs, Area::Site, Area::Harbor,
        Area::Concrete, Area::Park, Area::Cliffs, Area::Wood, Area::Canyon,
        Area::Garage,
    ];

    /// Its middle.
    pub const fn at(self) -> Vec2 {
        match self {
            Area::Hill => vec2(-195.0, -385.0),
            Area::Medina => vec2(195.0, -385.0),
            Area::Roofs => vec2(600.0, -370.0),
            Area::Site => vec2(600.0, 20.0),
            Area::Harbor => vec2(600.0, 390.0),
            Area::Concrete => vec2(195.0, 385.0),
            Area::Park => vec2(-195.0, 385.0),
            Area::Cliffs => vec2(-600.0, 390.0),
            Area::Wood => vec2(-600.0, 20.0),
            Area::Canyon => vec2(-600.0, -370.0),
            Area::Garage => vec2(195.0, -770.0),
            Area::Street => Vec2::ZERO,
            Area::Taghouse => taghouse::MIDDLE,
            Area::Underground => underground::HALL.ground(),
        }
    }

    /// Where runners start in it, from its middle, and what they look at from there.
    pub const fn start(self) -> (Vec2, Vec2) {
        match self {
            Area::Hill => (vec2(-20.0, 150.0), vec2(0.0, -100.0)),
            Area::Medina => (vec2(-10.0, 172.0), vec2(0.0, 0.0)),
            Area::Roofs => (vec2(-62.0, 186.0), vec2(-20.0, 0.0)),
            Area::Site => (vec2(-186.0, 20.0), vec2(0.0, -40.0)),
            Area::Harbor => (vec2(-190.0, 24.0), vec2(0.0, 20.0)),
            Area::Concrete => (vec2(0.0, -150.0), vec2(0.0, 0.0)),
            Area::Park => (vec2(0.0, -150.0), vec2(0.0, 0.0)),
            Area::Cliffs => (vec2(60.0, -120.0), vec2(20.0, 100.0)),
            Area::Wood => (vec2(180.0, 0.0), vec2(0.0, 10.0)),
            Area::Canyon => (vec2(20.0, 165.0), vec2(-30.0, -80.0)),
            Area::Garage => (vec2(-47.0, 160.0), vec2(-47.0, 0.0)),
            Area::Street => (vec2(-300.0, 0.0), vec2(0.0, 0.0)),
            Area::Taghouse => (vec2(-64.0, 78.0), vec2(-64.0, 0.0)),
            Area::Underground => (vec2(-20.0, 0.0), vec2(-100.0, 0.0)),
        }
    }

    /// How high its ground is.
    pub const fn ground(self) -> f32 {
        if matches!(self, Area::Underground) { underground::HALL.z } else { 0.0 }
    }

    /// What its parts are tagged with.
    pub const fn tag(self) -> &'static str {
        match self {
            Area::Hill => "hill",
            Area::Medina => "medina",
            Area::Roofs => "roofs",
            Area::Site => "site",
            Area::Harbor => "harbor",
            Area::Concrete => "concrete",
            Area::Park => "park",
            Area::Cliffs => "cliffs",
            Area::Wood => "wood",
            Area::Canyon => "canyon",
            Area::Garage => "garage",
            Area::Street => "street",
            Area::Taghouse => "taghouse",
            Area::Underground => "underground",
        }
    }

    /// The area `at` is in, on the island or under it.
    pub fn at_place(at: Vec3) -> Option<Area> {
        if at.z < underground::DEEP { Some(Area::Underground) } else { Area::of(at.ground()) }
    }

    /// The area `at` is in, seen from above.
    pub fn of(at: Vec2) -> Option<Area> {
        Area::ALL.into_iter().chain([Area::Taghouse]).find(|area| {
            let off = at - area.at();
            off.x.abs() < 200.0 && off.y.abs() < 190.0
        })
    }
}

/// Sets parts in a frame of its own: x to its right, y to its front and z up.
pub(crate) struct Build<'a> {
    parts: &'a mut Vec<Part>,
    named: &'a mut Named,
    area: Area,
    at: Vec3,
    turn: f32,
}

impl Build<'_> {
    /// The same area from another place in it.
    fn from(&mut self, at: Vec3, turn: f32) -> Build<'_> {
        let at = self.place(at);
        Build { parts: self.parts, named: self.named, area: self.area, at, turn: self.turn + turn }
    }

    fn place(&self, at: Vec3) -> Vec3 {
        let ahead = Vec2::from_angle(self.turn);
        let flat = self.at.ground() + ahead * at.x + ahead.perpendicular() * at.y;
        flat.at_height(self.at.z + at.z)
    }

    fn put(&mut self, form: Form, at: Vec3, turn: f32, paint: Color) -> &mut Part {
        let id = self.parts.len() as u32;
        let part = Part::new(form, self.place(at), self.turn + turn, paint, (self.area.tag(), id));
        self.parts.push(part);
        self.parts.last_mut().expect("one was put")
    }

    /// A block by the middle of its foot.
    fn block(&mut self, foot: Vec3, size: Vec3, paint: Color) -> &mut Part {
        self.turned(foot, size, 0.0, paint)
    }

    fn turned(&mut self, foot: Vec3, size: Vec3, turn: f32, paint: Color) -> &mut Part {
        self.put(Form::Block { size }, foot + vec3(0.0, 0.0, size.z / 2.0), turn, paint)
    }

    /// A block only to look at.
    fn seen(&mut self, foot: Vec3, size: Vec3, paint: Color) -> &mut Part {
        let part = self.turned(foot, size, 0.0, paint);
        part.hard = false;
        part
    }

    /// A plank whose top goes from `a` to `b` along its middle.
    fn plank(&mut self, a: Vec3, b: Vec3, wide: f32, thick: f32, paint: Color) -> &mut Part {
        let way = b - a;
        let level = way.ground().length();
        let tilt = trig::atan2(way.z, level);
        let turn = way.ground().angle();
        // Down from its top, square to it.
        let (sin, cos) = trig::sin_cos(tilt);
        let under = (way.ground().normalized() * sin).at_height(-cos) * (thick / 2.0);
        let part = self.put(Form::Block { size: vec3(way.length(), wide, thick) }, (a + b) * 0.5 + under, turn, paint);
        // One that is level to a hair is level, and a box like any other.
        part.tilt = if way.z.abs() < 0.01 { 0.0 } else { tilt };
        part
    }

    /// A solid of the assets by its foot.
    fn solid(&mut self, name: &'static str, foot: Vec3, turn: f32, scale: f32) -> &mut Part {
        let part = self.put(Form::Solid { name }, foot, turn, paint::STONE);
        part.scale = scale;
        part
    }

    /// Stairs up `rise` from the middle of their foot, to the way `turn` points, each
    /// step a block from the foot.
    fn stairs(&mut self, foot: Vec3, turn: f32, wide: f32, rise: f32, paint: Color) {
        const STEP: (f32, f32) = (4.6, 2.6);
        let count = (rise / STEP.1).ceil() as u32;
        let ahead = Vec2::from_angle(turn);
        for k in 0..count {
            let high = rise * (k + 1) as f32 / count as f32;
            // Each goes on under the next, so there is no crack between them.
            let long = STEP.0 * (count - k) as f32;
            let middle = ahead * (STEP.0 * k as f32 + long / 2.0);
            let size = vec3(long, wide, high - if k == 0 { 0.0 } else { rise * k as f32 / count as f32 });
            self.turned(foot + middle.at_height(high - size.z), size, turn, paint);
        }
    }

    /// Bars to hold on a wall, one a hop over another: `at` is on the wall at the
    /// foot, `out` the way out of it as an angle.
    fn rungs(&mut self, at: Vec3, out: f32, wide: f32, heights: impl IntoIterator<Item = f32>, paint: Color) {
        let way = Vec2::from_angle(out);
        for z in heights {
            self.turned(at + (way * 0.8).at_height(z - 1.4), vec3(1.6, wide, 1.4), out, paint);
        }
    }

    /// A low wall from `a` to `b`, `high` over them.
    fn wall(&mut self, a: Vec3, b: Vec3, thick: f32, high: f32, paint: Color) {
        let up = vec3(0.0, 0.0, high);
        self.plank(a + up, b + up, thick, high, paint);
    }

    /// Something to slide under, `size` of it from `UNDER` over the foot up: how deep it is
    /// and how wide, on two walls that are as deep, one at each side.
    fn gate(&mut self, foot: Vec3, size: Vec3, paint: Color, sides: Color) {
        self.block(foot + vec3(0.0, 0.0, UNDER), size, paint);
        for side in [-1.0, 1.0] {
            self.block(foot + vec3(0.0, side * (size.y / 2.0 - 1.5), 0.0), vec3(size.x, 3.0, UNDER), sides);
        }
    }

    /// A wall across the way, `wide`, with a slot in it to dive through: `sill` over the
    /// foot, `gap` high, and `over` more on it so that no one gets over it.
    fn slot(&mut self, foot: Vec3, wide: f32, (sill, gap, over): (f32, f32, f32), paint: Color, sides: Color) {
        self.block(foot, vec3(3.0, wide, sill), sides);
        self.block(foot + vec3(0.0, 0.0, sill + gap), vec3(3.0, wide, over), paint);
        for side in [-1.0, 1.0] {
            self.block(foot + vec3(0.0, side * (wide / 2.0 + 1.5), 0.0), vec3(5.0, 3.0, sill + gap + over), sides);
        }
    }

    /// A bar whose top is `top` over the foot, over a wall of `sill`, to go under feet first:
    /// what is on it leaves no way over, and hands their room.
    fn under_bar(&mut self, foot: Vec3, wide: f32, (sill, top): (f32, f32), colors: [Color; 4]) {
        let [wall, bar, over, posts] = colors;
        let half = wide / 2.0;
        self.block(foot, vec3(2.0, wide, sill), wall);
        self.plank(foot + vec3(0.0, -half, top), foot + vec3(0.0, half, top), 1.4, 1.4, bar);
        self.block(foot + vec3(0.0, 0.0, top + 4.2), vec3(2.0, wide, 11.0), over);
        for side in [-1.0, 1.0] {
            self.block(foot + vec3(0.0, side * (half + 1.0), 0.0), vec3(2.4, 2.4, top + 15.2), posts);
        }
    }

    /// Posts and a bar on them, `high` over the ground.
    fn rail(&mut self, a: Vec3, b: Vec3, high: f32, paint: Color) {
        let up = vec3(0.0, 0.0, high);
        self.plank(a + up, b + up, 1.4, 1.4, paint);
        for share in [0.04, 0.96] {
            let foot = a + (b - a) * share;
            self.block(foot, vec3(1.2, 1.2, high - 1.0), paint);
        }
    }

    /// A round patch of color, the way a trail is shown on rock.
    fn dot(&mut self, at: Vec3, paint: Color) {
        for turn in [0.0, std::f32::consts::FRAC_PI_4] {
            let part = self.turned(at - vec3(0.0, 0.0, 1.8), vec3(5.0, 5.0, 2.0), turn, paint);
            part.hard = false;
        }
    }

    /// Benches round a middle, their backs to nothing, so friends sit facing in or
    /// out.
    fn ring_of_benches(&mut self, middle: Vec3, radius: f32, count: usize, open: usize, paint: Color) {
        let half = std::f32::consts::PI / count as f32;
        let wide = 2.0 * radius * trig::tan(half) - 3.0;
        for k in open..count {
            let turn = std::f32::consts::TAU * k as f32 / count as f32;
            let at = middle + (Vec2::from_angle(turn) * radius).at_height(0.0);
            self.turned(at, vec3(5.0, wide, 6.0), turn, paint);
        }
    }

    /// An armchair, for whoever gets there. It looks to its front.
    fn chair(&mut self, at: Vec3, turn: f32, paint: Color) {
        let mut chair = self.from(at, turn);
        chair.block(vec3(0.0, 0.0, 0.0), vec3(9.0, 8.0, 6.0), paint);
        chair.block(vec3(-3.5, 0.0, 6.0), vec3(2.0, 8.0, 6.5), paint);
        for y in [-4.8, 4.8] {
            chair.block(vec3(0.5, y, 0.0), vec3(8.0, 1.8, 8.5), paint);
        }
    }

    /// A tree to climb: a trunk of `scale` and limbs, each a height, an angle and how
    /// far it points up, with leaves at their ends and over all.
    fn tree(&mut self, at: Vec3, scale: f32, limbs: &[(f32, f32, f32)], thick: f32) {
        self.solid("trunk", at, 0.4, scale);
        let up = TRUNK.1 * scale;
        for (k, &(z, angle, tilt)) in limbs.iter().enumerate() {
            let limb = self.solid("limb", at + vec3(0.0, 0.0, z), angle, thick);
            limb.tilt = tilt;
            let (sin, cos) = trig::sin_cos(tilt);
            let end = (Vec2::from_angle(angle) * (LIMB.0 * thick * cos)).at_height(z + LIMB.0 * thick * sin);
            self.leaves(at + end + vec3(0.0, 0.0, 9.0), angle, 0.75, k);
        }
        self.leaves(at + vec3(0.0, 0.0, up + 4.0), 0.0, 1.5 * scale.min(1.3), 0);
        self.leaves(at + vec3(14.0, 8.0, up - 6.0), 2.0, 1.2, 1);
        self.leaves(at + vec3(-12.0, 10.0, up - 4.0), 4.0, 1.2, 0);
    }

    fn leaves(&mut self, at: Vec3, turn: f32, scale: f32, k: usize) {
        let name = if k.is_multiple_of(2) { "leaves_a" } else { "leaves_b" };
        self.solid(name, at, turn, scale).hard = false;
    }

    fn mark(&mut self, name: &'static str, level: Level, at: Vec3) {
        let mark = Mark { area: self.area, name, level, at: self.place(at) };
        self.named.marks.push(mark);
    }

    fn line(&mut self, name: &'static str, level: Level, from: Vec3, to: Vec3) {
        let line = Line { area: self.area, name, level, from: self.place(from), to: self.place(to) };
        self.named.lines.push(line);
    }

    fn trick(&mut self, name: &'static str, by: By, level: Level, from: Vec3, to: Vec3) {
        let trick = Trick { area: self.area, name, by, level, from: self.place(from), to: self.place(to) };
        self.named.tricks.push(trick);
    }

    fn flow(&mut self, name: &'static str, level: Level, from: Vec3, legs: &[(Go, Vec3)]) {
        let legs = legs.iter().map(|&(by, to)| (by, self.place(to))).collect();
        let flow = Flow { area: self.area, name, level, from: self.place(from), legs };
        self.named.flows.push(flow);
    }
}

/// `rect` without `holes`, as rects.
fn without(rect: Rect, holes: &[Rect]) -> Vec<Rect> {
    let mut left = vec![rect];
    for hole in holes {
        let mut next = Vec::new();
        for r in left {
            let (x0, y0, x1, y1) = (r.x, r.y, r.x + r.w, r.y + r.h);
            let (a0, b0) = (hole.x.max(x0), hole.y.max(y0));
            let (a1, b1) = ((hole.x + hole.w).min(x1), (hole.y + hole.h).min(y1));
            if a0 >= a1 || b0 >= b1 {
                next.push(r);
                continue;
            }
            let pieces = [(x0, y0, x1, b0), (x0, b1, x1, y1), (x0, b0, a0, b1), (a1, b0, x1, b1)];
            next.extend(pieces.into_iter().filter(|p| p.2 - p.0 > 0.01 && p.3 - p.1 > 0.01).map(|p| Rect::new(p.0, p.1, p.2 - p.0, p.3 - p.1)));
        }
        left = next;
    }
    left
}

/// A block over `rect` from `low` to `high`.
fn slab(parts: &mut Vec<Part>, rect: Rect, low: f32, high: f32, paint: Color, tag: &'static str) {
    let middle = vec2(rect.x + rect.w / 2.0, rect.y + rect.h / 2.0).at_height((low + high) / 2.0);
    let form = Form::Block { size: vec3(rect.w, rect.h, high - low) };
    let id = parts.len() as u32;
    let mut part = Part::new(form, middle, 0.0, paint, (tag, id));
    part.hard = tag != "water";
    parts.push(part);
}

/// The land under it all, with what is dug out of it, and the sea round it.
fn land(parts: &mut Vec<Part>) {
    let round = |land: Rect, by: f32| Rect::new(land.x - by, land.y - by, land.w + by * 2.0, land.h + by * 2.0);
    let [isle, north, west] = LANDS;
    let mouths = underground::mouths().map(|mouth| mouth.open);
    // The sand is dug a little wider than what is on it, so that no two sides are in one plane.
    let dug_in_sand = mouths.map(|mouth| round(mouth, 0.5));
    for piece in without(round(isle, 260.0), &dug_in_sand) {
        slab(parts, piece, BED - 8.0, BED, paint::SAND, "ground");
    }
    // The water is drawn on to where the haze hides it, past where there is a bed.
    let mut wet = without(round(isle, 1200.0), &LANDS);
    wet.extend(without(round(north, 1200.0), &[round(isle, 1200.0)]));
    wet.extend(without(round(west, 1200.0), &[round(isle, 1200.0), round(north, 1200.0)]));
    let mut holes = Vec::new();
    for hole in dug().filter(|hole| *hole != narrows::CANAL) {
        // One that is over another already dug is dug once.
        wet.extend(without(hole, &holes));
        holes.push(hole);
    }
    for rect in wet {
        slab(parts, rect, WATER - 1.0, WATER, paint::WATER, "water");
    }
    slab(parts, site::PIT, BED - 2.0, site::DEEP, paint::SAND, "ground");
    holes.push(site::PIT);
    holes.extend(mouths);
    // Each part of the island has its own ground.
    let grounds = [
        (Rect::new(-820.0, -580.0, 420.0, 400.0), paint::SAND),
        (Rect::new(-820.0, -180.0, 420.0, 390.0), paint::GRASS),
        (Rect::new(-820.0, 210.0, 420.0, 370.0), paint::GRASS),
        (Rect::new(-400.0, -580.0, 800.0, 370.0), paint::PLASTER),
        (Rect::new(-400.0, -210.0, 800.0, 420.0), paint::STONE),
        (Rect::new(-400.0, 210.0, 410.0, 370.0), paint::GRASS),
        (Rect::new(10.0, 210.0, 390.0, 370.0), paint::PAVING),
        (Rect::new(400.0, -580.0, 420.0, 400.0), paint::STONE),
        (Rect::new(400.0, -180.0, 420.0, 390.0), paint::SAND),
        (Rect::new(400.0, 210.0, 420.0, 370.0), paint::STONE),
    ];
    for (rect, color) in grounds {
        for piece in without(rect, &holes) {
            slab(parts, piece, BED - 4.0, 0.0, color, "ground");
        }
    }
    // Roads and paths, a shade on the ground.
    for (k, (rect, color)) in [
        (Rect::new(380.0, -32.0, 34.0, 64.0), paint::ROAD),
        (Rect::new(-420.0, -20.0, 40.0, 40.0), paint::SAND),
        (Rect::new(-390.0, -206.0, 790.0, 18.0), paint::SAND),
        (Rect::new(-390.0, 190.0, 790.0, 18.0), paint::ROAD),
        (Rect::new(-402.0, -206.0, 18.0, 414.0), paint::SAND),
        (Rect::new(384.0, -206.0, 18.0, 414.0), paint::ROAD),
    ]
    .into_iter()
    .enumerate()
    {
        // Each a hair over the last, where they cross.
        slab(parts, rect, -0.1, 0.24 + 0.05 * k as f32, color, "road");
    }
    // The garage's land, which is all one ground as far as the canal, and the bed of the sea round it.
    let mut holes = vec![round(isle, 260.0)];
    holes.extend(dug_in_sand);
    for piece in without(round(north, 260.0), &holes) {
        slab(parts, piece, BED - 8.0, BED, paint::SAND, "ground");
    }
    // No deeper than the land: what is lower counts as a part of the tunnels, `src/older.rs`, and
    // every time on Freight line would be of an older game.
    for piece in without(round(west, 260.0), &[round(isle, 260.0), round(north, 260.0)]) {
        slab(parts, piece, BED - 4.0, BED, paint::SAND, "ground");
    }
    for piece in without(Rect::new(north.x, north.y, narrows::CANAL.x - north.x, north.h), &mouths) {
        slab(parts, piece, BED - 4.0, 0.0, paint::PAVING, "ground");
    }
}

/// Everything but the houses of the street, with what is named on it.
pub fn build(parts: &mut Vec<Part>) -> Named {
    land(parts);
    let mut named = Named::default();
    for area in Area::ALL.into_iter().chain([Area::Street, Area::Taghouse]) {
        let mut b = Build { parts, named: &mut named, area, at: area.at().at_height(0.0), turn: 0.0 };
        match area {
            Area::Hill => hill::build(&mut b),
            Area::Medina => medina::build(&mut b),
            Area::Roofs => roofs::build(&mut b),
            Area::Site => site::build(&mut b),
            Area::Harbor => harbor::build(&mut b),
            Area::Concrete => concrete::build(&mut b),
            Area::Park => park::build(&mut b),
            Area::Cliffs => cliffs::build(&mut b),
            Area::Wood => wood::build(&mut b),
            Area::Canyon => canyon::build(&mut b),
            Area::Garage => {
                garage::build(&mut b);
                narrows::build(&mut b);
            }
            Area::Taghouse => taghouse::build(&mut b),
            Area::Street | Area::Underground => street::build(&mut b),
        }
    }
    underground::build(parts, &mut named);
    named
}
