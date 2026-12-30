//! The town: a street made by code, its buildings with ledges to climb them by.
//!
//! A building is a [`Kind`] at a place, made of [`Part`]s: boxes, and solids of the
//! assets. The same parts are drawn, run into and looked over for ledges, so none
//! can differ from another. What is climbable is not marked anywhere: the maker
//! puts sills, lintels and bands where a wall would have them, no further apart
//! than a runner hops, and [`Ledges::find`] finds them as it finds everything
//! else. A test climbs every building of a kind that says it can be climbed.

use std::sync::OnceLock;

use engine::assets::Assets;
use engine::prelude::*;

use crate::World;
use crate::dress;
use crate::areas::{self, Area, Flow, Line, Mark, Named, Trick, taghouse, underground};
use crate::geom::Solids;
use crate::ledge::Ledges;
use crate::runner::{Place, RUNNER};
use crate::shapes::{RING, ROOF, TANK, TOWER};
use crate::sound::Ground;

/// The colors, each the middle of its ramp in `assets/palette.txt`.
pub mod paint {
    use engine::prelude::Color;

    pub const ROAD: Color = Color::hex(0x4a_50_5e);
    pub const STONE: Color = Color::hex(0x9c_99_a2);
    pub const PLASTER: Color = Color::hex(0xda_b3_8a);
    pub const BRICK: Color = Color::hex(0xab_5a_4c);
    pub const TEAL: Color = Color::hex(0x43_86_98);
    pub const GLASS: Color = Color::hex(0x34_39_45);
    pub const GOLD: Color = Color::hex(0xe5_aa_22);
    pub const GRASS: Color = Color::hex(0x86_a8_55);
    pub const LEAF: Color = Color::hex(0x5f_8f_45);
    pub const SAND: Color = Color::hex(0xe2_cd_94);
    pub const GRANITE: Color = Color::hex(0xa5_a0_96);
    pub const RED_ROCK: Color = Color::hex(0xc9_7a_4a);
    pub const SLATE: Color = Color::hex(0x6d_74_80);
    pub const WOOD: Color = Color::hex(0x9a_6c_43);
    pub const BAMBOO: Color = Color::hex(0xc9_a8_5c);
    pub const WHITE: Color = Color::hex(0xee_ea_e0);
    /// What the white town's ground is, so its walls stand out from it.
    pub const CHALK: Color = Color::hex(0xd3_cc_bd);
    pub const CONCRETE: Color = Color::hex(0xb9_b6_b2);
    pub const PAVING: Color = Color::hex(0x8a_85_8c);
    pub const BLUE: Color = Color::hex(0x3d_72_c4);
    pub const ORANGE: Color = Color::hex(0xe0_6f_35);
    pub const WATER: Color = Color::hex(0x55_9f_b8);
}

/// A floor of a building, in units: 3 meters.
pub const FLOOR: f32 = 24.0;
/// The first ledge over the street: what a standing jump reaches, and no more.
pub const FIRST: f32 = 24.0;
/// How high a sill and a lintel are over their floor, and with the next floor's
/// band they are never more than a hop apart.
pub const SILL: f32 = 7.0;
pub const LINTEL: f32 = 16.0;
/// How far a sill, a lintel and a band stand out from the wall.
const SILL_OUT: f32 = 1.6;
const LINTEL_OUT: f32 = 1.2;
const BAND_OUT: f32 = 2.0;
/// The town's edge: past it is nothing.
pub const TOWN: Vec2 = vec2(760.0, 420.0);

/// A kind of building.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A box with a wall round its roof.
    Block,
    /// Boxes on one another, each smaller: a way up by jumps alone.
    Steps,
    /// A house with a pitched roof.
    House,
    /// A round tower with rings.
    Tower,
    /// Two wings that meet in a corner.
    Wings,
    /// A smooth box with nothing to hold under its roof.
    Blank,
}

impl Kind {
    pub const ALL: [Kind; 6] = [Kind::Block, Kind::Steps, Kind::House, Kind::Tower, Kind::Wings, Kind::Blank];

    /// Whether it is made to be climbed from the street.
    pub fn climbs(self) -> bool {
        self != Kind::Blank
    }
}

/// One building, as it is asked for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Building {
    pub kind: Kind,
    pub at: Vec2,
    pub turn: f32,
    pub floors: u32,
    pub paint: Color,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Form {
    Block { size: Vec3 },
    Solid { name: &'static str },
}

/// One thing that stands still.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    pub form: Form,
    /// A block's middle, a solid's foot.
    pub at: Vec3,
    pub turn: f32,
    /// How far its own x points up, in radians: a plank that leans, a limb.
    pub tilt: f32,
    /// A solid's size, 1 as its mesh has it. A block has its own.
    pub scale: f32,
    pub paint: Color,
    pub tag: (&'static str, u32),
    /// Whether it is there to stand on, run into and hold. Leaves, water and paint
    /// are only seen.
    pub hard: bool,
}

impl Part {
    pub fn new(form: Form, at: Vec3, turn: f32, paint: Color, tag: (&'static str, u32)) -> Part {
        Part { form, at, turn, tilt: 0.0, scale: 1.0, paint, tag, hard: true }
    }

    /// Its turn, every way.
    fn turned(&self) -> Turn3 {
        Turn3::about_z(self.turn) * Turn3::about(vec3(0.0, 1.0, 0.0), -self.tilt)
    }
}

/// The town as it stands: its parts, and what was worked out from them.
#[derive(Clone, Debug)]
pub struct Town {
    pub parts: Vec<Part>,
    pub buildings: Vec<Building>,
    /// Places worth getting to, in the areas.
    pub marks: Vec<Mark>,
    pub lines: Vec<Line>,
    pub tricks: Vec<Trick>,
    pub flows: Vec<Flow>,
    pub solids: Solids,
    /// What each thing of `solids` is to the feet on it, by its number there.
    pub under: Vec<Ground>,
    pub ledges: Ledges,
    /// What it is dressed with, which is only seen and no part of the rest.
    pub dress: Vec<Part>,
    /// The parts and the dress as they are drawn.
    looks: Vec<Look>,
}

/// A frame of a building's own: x along its front and y to its front.
#[derive(Clone, Copy)]
struct Site {
    at: Vec2,
    turn: f32,
    tag: (&'static str, u32),
}

impl Site {
    fn place(&self, x: f32, y: f32) -> Vec2 {
        let ahead = Vec2::from_angle(self.turn);
        self.at + ahead * x + ahead.perpendicular() * y
    }

    fn block(&self, parts: &mut Vec<Part>, center: Vec3, size: Vec3, paint: Color) {
        let at = self.place(center.x, center.y).at_height(center.z);
        parts.push(Part::new(Form::Block { size }, at, self.turn, paint, self.tag));
    }

    fn solid(&self, parts: &mut Vec<Part>, name: &'static str, at: Vec3) {
        let at = self.place(at.x, at.y).at_height(at.z);
        parts.push(Part::new(Form::Solid { name }, at, self.turn, paint::STONE, self.tag));
    }

    /// A box from the ground, `floors` high, with bands and windows, and what its
    /// four walls have. `open` says which walls have windows: front, back, right,
    /// left.
    fn body(&self, parts: &mut Vec<Part>, middle: Vec2, size: Vec2, floors: u32, color: Color, open: [bool; 4]) {
        let high = floors as f32 * FLOOR;
        self.block(parts, middle.at_height(high / 2.0), size.at_height(high), color);
        for floor in 1..=floors {
            // A hair under the roof, so the two tops are not one face drawn twice.
            let z = floor as f32 * FLOOR - if floor == floors { 0.1 } else { 0.0 };
            // A band all round, its top at the floor. Its corners are its own.
            let round = size + vec2(BAND_OUT, BAND_OUT) * 2.0;
            self.block(parts, middle.at_height(z - 0.8), round.at_height(1.6), paint::STONE);
            for (side, open) in open.into_iter().enumerate() {
                if open && floor < floors {
                    self.windows(parts, middle, size, side, z);
                }
            }
        }
        if open[0] {
            // A door, only to look at.
            let at = middle + vec2(0.0, size.y / 2.0);
            self.block(parts, at.at_height(8.0), vec3(9.0, 0.4, 16.0), paint::ROAD);
        }
    }

    /// The windows of one wall of a floor whose own height is `z`.
    fn windows(&self, parts: &mut Vec<Part>, middle: Vec2, size: Vec2, side: usize, z: f32) {
        let (width, off) = if side < 2 { (size.x, size.y / 2.0) } else { (size.y, size.x / 2.0) };
        let count = ((width - 4.0) / 18.0).floor().max(1.0) as u32;
        for k in 0..count {
            let s = (k as f32 + 0.5 - count as f32 / 2.0) * 18.0;
            // On this wall: `s` along it, `out` from it, and as wide as `w`.
            let mut hang = |out: f32, high: f32, w: f32, tall: f32, color: Color| {
                let past = off + out / 2.0;
                let (at, flat) = match side {
                    0 => (vec2(s, past), vec2(w, out)),
                    1 => (vec2(s, -past), vec2(w, out)),
                    2 => (vec2(past, s), vec2(out, w)),
                    _ => (vec2(-past, s), vec2(out, w)),
                };
                self.block(parts, (middle + at).at_height(z + high), flat.at_height(tall), color);
            };
            hang(0.3, (SILL + LINTEL - 1.2) / 2.0, 9.0, LINTEL - SILL - 1.2, paint::GLASS);
            hang(SILL_OUT, SILL - 0.6, 11.0, 1.2, paint::STONE);
            hang(LINTEL_OUT, LINTEL - 0.6, 11.0, 1.2, paint::STONE);
        }
    }

    /// A low wall round a roof, thin enough to grip.
    fn parapet(&self, parts: &mut Vec<Part>, middle: Vec2, size: Vec2, z: f32, color: Color) {
        const THICK: f32 = 1.6;
        const TALL: f32 = 5.0;
        let (x, y) = ((size.x - THICK) / 2.0, (size.y - THICK) / 2.0);
        for (at, flat) in [
            (vec2(0.0, y), vec2(size.x, THICK)),
            (vec2(0.0, -y), vec2(size.x, THICK)),
            (vec2(x, 0.0), vec2(THICK, size.y - THICK * 2.0)),
            (vec2(-x, 0.0), vec2(THICK, size.y - THICK * 2.0)),
        ] {
            self.block(parts, (middle + at).at_height(z + TALL / 2.0), flat.at_height(TALL), color);
        }
    }
}

impl Building {
    /// Its size seen from above, in its own frame.
    pub fn size(&self) -> Vec2 {
        match self.kind {
            Kind::Block | Kind::Blank => vec2(80.0, 60.0),
            Kind::Steps => vec2(96.0, 76.0),
            Kind::House => vec2(ROOF.0 - 6.0, ROOF.1 - 6.0),
            Kind::Tower => vec2(TOWER.1 * 2.0, TOWER.1 * 2.0),
            Kind::Wings => vec2(110.0, 90.0),
        }
    }

    /// How high its roof is, where a runner who climbed it stands.
    pub fn roof(&self) -> f32 {
        match self.kind {
            Kind::Tower => TOWER.2,
            _ => self.floors as f32 * FLOOR,
        }
    }

    /// A place on the street before its front wall, `out` from it.
    pub fn front(&self, along: f32, out: f32) -> Vec2 {
        Site { at: self.at, turn: self.turn, tag: ("", 0) }.place(along, self.size().y / 2.0 + out)
    }

    /// Its parts, added to a list, tagged as building `id`.
    pub fn build(&self, id: u32, parts: &mut Vec<Part>) {
        let site = Site { at: self.at, turn: self.turn, tag: ("building", id) };
        let (size, high) = (self.size(), self.roof());
        match self.kind {
            Kind::Block => {
                site.body(parts, Vec2::ZERO, size, self.floors, self.paint, [true; 4]);
                site.parapet(parts, Vec2::ZERO, size, high, self.paint);
                site.solid(parts, "tank", vec3(-size.x / 4.0, -size.y / 5.0, high));
                site.block(parts, vec3(size.x / 4.0, 0.0, high + 4.0), vec3(14.0, 10.0, 8.0), paint::STONE);
            }
            Kind::Blank => {
                site.block(parts, vec3(0.0, 0.0, high / 2.0), size.at_height(high), self.paint);
            }
            Kind::Steps => {
                for floor in 0..self.floors {
                    // Each step is as deep as a runner needs to jump again.
                    let less = floor as f32 * 11.0;
                    let flat = size - vec2(less, less) * 2.0;
                    if flat.x.min(flat.y) < 20.0 {
                        break;
                    }
                    let z = floor as f32 * FLOOR;
                    let color = if floor % 2 == 0 { self.paint } else { paint::STONE };
                    site.block(parts, vec3(0.0, 0.0, z + FLOOR / 2.0), flat.at_height(FLOOR), color);
                }
            }
            Kind::House => {
                site.body(parts, Vec2::ZERO, size, self.floors, self.paint, [true; 4]);
                site.solid(parts, "roof", vec3(0.0, 0.0, high));
                // A chimney through the slope.
                site.block(parts, vec3(20.0, -12.0, high + 12.0), vec3(7.0, 7.0, 24.0), paint::STONE);
            }
            Kind::Tower => {
                site.solid(parts, "tower", Vec3::ZERO);
                let mut z = FIRST;
                while z < TOWER.2 - 4.0 {
                    site.solid(parts, "ring", vec3(0.0, 0.0, z - RING.1));
                    z += 10.0;
                }
            }
            Kind::Wings => {
                // One along the back, one to the front on the left, a floor lower.
                let back = vec2(size.x, 44.0);
                let front = vec2(46.0, size.y - back.y);
                let (at_back, at_front) = (vec2(0.0, -(size.y - back.y) / 2.0), vec2(-(size.x - front.x) / 2.0, back.y / 2.0));
                site.body(parts, at_back, back, self.floors, self.paint, [true, true, true, true]);
                site.body(parts, at_front, front, self.floors, self.paint, [true, false, true, true]);
            }
        }
    }
}

/// The buildings of the street, north and south of the road, by a seed.
pub fn buildings(seed: u64) -> Vec<Building> {
    let mut rng = Rng::new(seed);
    let paints = [paint::PLASTER, paint::BRICK, paint::STONE, paint::TEAL];
    let north = [Kind::House, Kind::Block, Kind::Tower, Kind::Steps, Kind::Wings];
    let south = [Kind::Blank, Kind::Wings, Kind::House, Kind::Block, Kind::Steps];
    let mut all = Vec::new();
    for (row, side) in [(north, -1.0), (south, 1.0)] {
        let mut x = -310.0;
        for kind in row {
            let floors = match kind {
                Kind::House => 2,
                Kind::Steps => 3,
                _ => rng.range_i32(3, 6) as u32,
            };
            let paint = match kind {
                Kind::House => paint::PLASTER,
                _ => paints[rng.index(paints.len())],
            };
            // Most stand along the road, and some a little askew.
            let askew = if rng.chance(0.4) { rng.range_f32(-0.35, 0.35) } else { 0.0 };
            let turn = askew + if side > 0.0 { std::f32::consts::PI } else { 0.0 };
            let mut building = Building { kind, at: Vec2::ZERO, turn, floors, paint };
            let size = building.size();
            x += size.x / 2.0;
            building.at = vec2(x, side * (52.0 + size.y / 2.0));
            x += size.x / 2.0 + rng.range_f32(26.0, 40.0);
            all.push(building);
        }
    }
    all
}

/// What stands in the street itself: things to jump, and a bridge.
fn street(parts: &mut Vec<Part>) {
    let site = |tag| Site { at: Vec2::ZERO, turn: 0.0, tag };
    let ground = site(("ground", 0));
    // The road is a shade on the ground, too low to trip on.
    ground.block(parts, vec3(0.0, 0.0, 0.05), vec3(TOWN.x, 64.0, 0.3), paint::ROAD);
    for (id, (x, y, size, color)) in [
        (-250.0, 38.0, vec3(12.0, 12.0, 12.0), paint::GOLD),
        (-236.0, 40.0, vec3(12.0, 12.0, 24.0), paint::GOLD),
        (-120.0, -36.0, vec3(48.0, 18.0, 20.0), paint::TEAL),
        (-30.0, 36.0, vec3(40.0, 4.0, 9.0), paint::BRICK),
        (80.0, -34.0, vec3(4.0, 24.0, 16.0), paint::BRICK),
        (150.0, 38.0, vec3(30.0, 14.0, 14.0), paint::TEAL),
        (190.0, 0.0, vec3(6.0, 40.0, 7.0), paint::GOLD),
    ]
    .into_iter()
    .enumerate()
    {
        let block = Site { at: vec2(x, y), turn: 0.1 * id as f32, tag: ("prop", id as u32) };
        block.block(parts, vec3(0.0, 0.0, size.z / 2.0), size, color);
    }
    // A footbridge over the road on two posts, to hang from over a drop.
    let bridge = site(("bridge", 0));
    bridge.block(parts, vec3(20.0, 0.0, 47.0), vec3(16.0, 112.0, 2.0), paint::STONE);
    for y in [-40.0, 40.0] {
        bridge.block(parts, vec3(20.0, y, 23.0), vec3(6.0, 6.0, 46.0), paint::STONE);
    }
}

/// The parts as triangles.
pub fn solids(parts: &[Part], assets: &Assets) -> Solids {
    let mut solids = Solids::new();
    for part in parts.iter().filter(|part| part.hard) {
        match part.form {
            Form::Block { size } if part.tilt == 0.0 => {
                solids.add_block(part.at, size, part.turn);
            }
            Form::Block { size } => {
                solids.add_turned_block(part.at, size, part.turned());
            }
            Form::Solid { name } => {
                let mesh = assets.mesh(name).unwrap_or_else(|| panic!("no mesh `{name}`"));
                let ahead = Vec2::from_angle(part.turn);
                let turned = part.turned();
                let corners: Vec<Vec3> = (mesh.corners().iter())
                    .map(|corner| {
                        let (x, y, z) = (corner.x * part.scale, corner.y * part.scale, corner.height * part.scale);
                        if part.tilt != 0.0 {
                            return part.at + turned.apply(vec3(x, y, z));
                        }
                        part.at + (ahead * x + ahead.perpendicular() * y).at_height(z)
                    })
                    .collect();
                let triangles: Vec<[usize; 3]> = (mesh.triangles().iter())
                    .map(|facet| facet.corners)
                    .collect();
                solids.add(&corners, &triangles);
            }
        }
    }
    solids.finish();
    solids
}

impl Town {
    /// A town of these buildings on the street.
    pub fn of(buildings: Vec<Building>) -> Town {
        let mut parts = Vec::new();
        let ground = Site { at: Vec2::ZERO, turn: 0.0, tag: ("ground", 0) };
        ground.block(&mut parts, vec3(0.0, 0.0, -5.0), TOWN.at_height(10.0), paint::STONE);
        Town::on(parts, buildings)
    }

    /// The whole island: the street in the middle, and the areas round it.
    pub fn whole(buildings: Vec<Building>) -> Town {
        let mut parts = Vec::new();
        let Named { marks, lines, tricks, flows } = areas::build(&mut parts);
        crate::home::build(&mut parts);
        let mut town = Town { marks, lines, tricks, flows, ..Town::on(parts, buildings) };
        town.dress = dress::set(&town);
        crate::home::dress(&mut town.dress);
        town.looks = looks(&town.parts, &town.dress);
        town
    }

    fn on(mut parts: Vec<Part>, buildings: Vec<Building>) -> Town {
        street(&mut parts);
        for (id, building) in buildings.iter().enumerate() {
            building.build(id as u32, &mut parts);
        }
        Town::from_parts(parts, buildings)
    }

    /// A town of any parts, its ledges found on them.
    pub fn from_parts(parts: Vec<Part>, buildings: Vec<Building>) -> Town {
        let solids = solids(&parts, assets());
        let under = parts.iter().filter(|part| part.hard).map(Ground::of).collect();
        let ledges = Ledges::find(&solids, &RUNNER);
        let looks = looks(&parts, &[]);
        Town { parts, buildings, marks: Vec::new(), lines: Vec::new(), tricks: Vec::new(), flows: Vec::new(), solids, under, ledges, dress: Vec::new(), looks }
    }

    pub fn place(&self) -> Place<'_> {
        Place { solids: &self.solids, ledges: &self.ledges, wet: areas::in_water }
    }

    /// Everything that can be made out from `eye` at a step of the game: what the haze
    /// hides whole and what is too small for how far it is are left out.
    pub fn draw(&self, d: &mut DrawList, eye: Vec3, tick: u32) {
        let (island, below) = underground::seen_from(eye);
        let by_the_house = taghouse::seen_from(eye);
        for look in &self.looks {
            if if look.deep { !below(look.middle, look.round) } else { !island || !by_the_house(look.house, look.middle, look.round) } {
                continue;
            }
            let part = self.parts.get(look.part).unwrap_or_else(|| &self.dress[look.part - self.parts.len()]);
            let away = (look.middle - eye).length() - look.round;
            // Nor is a tree one looks out of.
            if away > look.far || (look.middle - eye).ground().length() < look.hollow {
                continue;
            }
            // The sea goes by under its surface.
            let drift = if part.paint == paint::WATER { vec3(tick as f32 * 0.03, tick as f32 * 0.012, 0.0) } else { Vec3::ZERO };
            match part.form {
                Form::Block { size } => {
                    let block = d.block(part.at, size, part.paint);
                    let block = if part.tilt == 0.0 { block.turn(part.turn) } else { block.orient(part.turned()) };
                    let block = if look.casts { block } else { block.no_shadow() };
                    let block = if let Some(name) = look.face { block.surface(name).surface_at(part.at + drift) } else { block };
                    block.tag(part.tag.0, part.tag.1);
                }
                Form::Solid { name } => {
                    let solid = d.solid(name, part.at);
                    let solid = if part.tilt == 0.0 { solid.turn(part.turn) } else { solid.orient(part.turned()) };
                    let solid = if part.scale == 1.0 { solid } else { solid.scale(part.scale) };
                    let solid = if look.casts { solid } else { solid.no_shadow() };
                    let solid = if let Some(name) = look.face { solid.surface(name).surface_at(part.at) } else { solid };
                    solid.tag(part.tag.0, part.tag.1);
                }
            }
        }
    }
}

/// How a part is drawn, worked out once.
#[derive(Clone, Copy, Debug)]
struct Look {
    /// Its place in the parts, and past those in the dress.
    part: usize,
    middle: Vec3,
    /// How far it goes from its middle.
    round: f32,
    /// How far from the eye it is left out.
    far: f32,
    /// Its surface.
    face: Option<&'static str>,
    casts: bool,
    /// Whether it is of the underground, and whether in the tag house.
    deep: bool,
    house: taghouse::Side,
    /// How near its trunk an eye is among its leaves, 0 for what has none.
    hollow: f32,
}

/// The looks of a town's parts, those of one mesh one after another: a graphics card
/// draws a run of one mesh at once, and a town of single things a thousand times over.
fn looks(parts: &[Part], dress: &[Part]) -> Vec<Look> {
    let assets = assets();
    let mut looks: Vec<Look> = (parts.iter().chain(dress).enumerate())
        .map(|(index, part)| {
            let (middle, round) = round(part, assets);
            // A solid that is only seen is thin, and gone sooner than a wall.
            let small = if part.hard || matches!(part.form, Form::Block { .. }) { SMALL } else { SMALL_SEEN };
            let deep = part.tag.0 == Area::Underground.tag() || middle.z < underground::DEEP && part.tag.0 == "water";
            // What is round one down there would leave all of it in its shadow.
            let shell = deep && (matches!(part.form, Form::Solid { .. }) || round > 60.0);
            let casts = !shell && (part.hard || matches!(part.form, Form::Solid { name } if casts(name, round)));
            let hollow = match part.form {
                Form::Solid { name: "pine" } => 15.0 * part.scale,
                Form::Solid { name: "cypress" } => 6.0 * part.scale,
                _ => 0.0,
            };
            Look { hollow, part: index, middle, round, far: SEEN.min(round * small), face: face_of(part), casts, deep, house: taghouse::side(part) }
        })
        .collect();
    let of = |look: &Look| parts.get(look.part).unwrap_or_else(|| &dress[look.part - parts.len()]);
    looks.sort_by_key(|look| match of(look).form {
        Form::Block { .. } => ("", look.face.is_some()),
        Form::Solid { name } => (name, look.face.is_some()),
    });
    looks
}

/// Whether a solid that is only seen casts a shadow: what stands up and is no small
/// thing. What lies flat on a wall or the ground has none to cast.
fn casts(name: &str, round: f32) -> bool {
    const FLAT: [&str; 15] = ["paint", "window", "door", "arch", "shop", "patch", "puddle", "shore", "foam", "hatch", "cargo", "mural", "tagged", "rock_art", "litter"];
    round > SHADED && !FLAT.iter().any(|flat| name.starts_with(flat))
}

fn assets() -> &'static Assets {
    Assets::of::<World>().unwrap_or_else(|errors| panic!("{errors}"))
}

/// The surface of `assets/surfaces.txt` a part's faces have: what its paint is made
/// of, but for a box of the harbor. A thin thing has none.
fn face_of(part: &Part) -> Option<&'static str> {
    let size = match part.form {
        Form::Block { size } => size,
        Form::Solid { name } => {
            return match name {
                "roof" => Some("tiles"),
                "patch_grass" => Some("turf"),
                "patch_sand" => Some("dunes"),
                "trunk" | "log" | "limb" => Some("bark"),
                "tower" | "hull" => Some("blocks"),
                "garage_garden" => Some("turf"),
                _ if name.starts_with("garage_") => Some("panels"),
                _ if name.starts_with("tunnel_") || name.starts_with("hall_arch") => Some("bricks"),
                _ if name.starts_with("floor_") || name.starts_with("hall_floor") => Some("flags"),
                _ if name.starts_with("bed_") || name.starts_with("pale_") => Some("strata"),
                _ => None,
            };
        }
    };
    let (thin, thick) = (size.x.min(size.y).min(size.z), size.x.max(size.y).max(size.z));
    let middle = size.x + size.y + size.z - thin - thick;
    if middle < 5.0 {
        return None;
    }
    // The boxes of the harbor, wherever they got to, and the crates in the street.
    match part.paint {
        _ if dress::is_box(size) => return Some("ribs"),
        paint::TEAL if part.tag.0 == "prop" => return Some("ribs"),
        paint::GOLD if part.tag.0 == "prop" => return Some("boards"),
        paint::WHITE if part.tag.0 == Area::Underground.tag() && part.hard && size.z > 12.0 => return Some("bricks"),
        _ => {}
    }
    const MADE_OF: [(Color, &str); 13] = [
        (paint::GRASS, "turf"), (paint::SAND, "dunes"), (paint::STONE, "flags"), (paint::PAVING, "paving"), (paint::BRICK, "bricks"),
        (paint::WOOD, "boards"), (paint::BAMBOO, "boards"), (paint::CONCRETE, "panels"),
        (paint::CHALK, "flags"), (paint::WATER, "ripples"), (paint::GRANITE, "flags"), (paint::RED_ROCK, "strata"),
        (paint::GLASS, "panes"),
    ];
    MADE_OF.into_iter().find(|(color, _)| *color == part.paint).map(|(_, name)| name)
}

/// Past this the haze hides everything. It is where [`crate::HAZE`] is full.
pub const SEEN: f32 = 1100.0;
/// How many times as far as it is wide a thing is still drawn: at this it is some
/// four pixels of the canvas.
const SMALL: f32 = 150.0;
/// The same for a small thing that is only seen, a tuft of grass or a pot.
const SMALL_SEEN: f32 = 36.0;
/// What is only seen and goes no further than this from its foot casts no shadow.
const SHADED: f32 = 9.5;

/// The middle of a part and how far it goes from there.
fn round(part: &Part, assets: &Assets) -> (Vec3, f32) {
    match part.form {
        Form::Block { size } => (part.at, size.length() * 0.5),
        Form::Solid { name } => {
            let mesh = assets.mesh(name).unwrap_or_else(|| panic!("no mesh `{name}`"));
            let corners = || mesh.corners().iter().map(|c| vec3(c.x, c.y, c.height));
            if part.tag.0 == Area::Underground.tag() {
                // Its own meshes have their places in them.
                let middle = corners().fold(Vec3::ZERO, |sum, at| sum + at) * (1.0 / mesh.corners().len() as f32);
                return (part.at + middle, corners().map(|at| (at - middle).length()).fold(0.0, f32::max));
            }
            let far = corners().map(Vec3::length).fold(0.0, f32::max);
            (part.at, far * part.scale)
        }
    }
}

/// The seed of the one town so far. It is the same for everyone in a match, and no
/// part of the state.
pub const SEED: u64 = 7;

/// The town everyone runs in, worked out once.
pub fn town() -> &'static Town {
    static TOWN: OnceLock<Town> = OnceLock::new();
    TOWN.get_or_init(|| Town::whole(buildings(SEED)))
}

/// The tank stands on roofs that have this much room.
const _: () = assert!(TANK.1 < 12.0);
