//! What the island is dressed with: plants, shop fronts, washing, foam on the shore,
//! clouds. None of it is run into, held or stood on, so it changes no route and no
//! ledge, and it is no part of [`Town::parts`]. It is set out once the town stands,
//! by looking at the town: a window gets its bars where there is glass, and grass
//! grows where the ground is free.
//!
//! So that nobody runs through what looks solid, what stands in the way of feet is
//! no higher than a knee, thinner than an arm, or leaves. The rest is flat on a wall,
//! over heads or out of reach.

use engine::prelude::*;

use crate::areas::{Area, LANDS, WATER, garage, wet};
use crate::shapes::GARAGE;
use crate::town::{Building, Form, Kind, Part, TOWN, Town, paint};

const PI: f32 = std::f32::consts::PI;
const HALF: f32 = std::f32::consts::FRAC_PI_2;
const TAU: f32 = std::f32::consts::TAU;

/// A flat piece of ground, by its paint.
struct Flat {
    low: Vec2,
    high: Vec2,
    top: f32,
    paint: Color,
}

struct Set<'a> {
    town: &'a Town,
    flats: Vec<Flat>,
    parts: Vec<Part>,
    rng: Rng,
}

/// Everything the town is dressed with.
pub fn set(town: &Town) -> Vec<Part> {
    // What is on the ground, each over the ones before it.
    let flats = (town.parts.iter())
        .filter_map(|part| match part.form {
            Form::Block { size } if part.turn == 0.0 && part.tilt == 0.0 && size.x.min(size.y) > 16.0 => {
                let (half, top) = (vec2(size.x, size.y) / 2.0, part.at.z + size.z / 2.0);
                (top.abs() < 0.8).then(|| Flat { low: part.at.ground() - half, high: part.at.ground() + half, top, paint: part.paint })
            }
            _ => None,
        })
        .collect();
    let mut set = Set { town, flats, parts: Vec::new(), rng: Rng::new(2025) };
    set.openings();
    set.boxes();
    for building in &town.buildings {
        set.house(building);
    }
    set.street();
    set.shores();
    set.edges();
    set.flows();
    set.hill();
    set.medina();
    set.roofs();
    set.site();
    set.harbor();
    set.concrete();
    set.park();
    set.cliffs();
    set.wood();
    set.canyon();
    set.garage();
    set.parts
}

/// A block's flat face, as something on a wall has it: the middle of the face, the way
/// out of the wall, and how high it is.
struct Face {
    at: Vec3,
    out: f32,
    high: f32,
}

impl Set<'_> {
    fn put(&mut self, name: &'static str, at: Vec3, turn: f32, scale: f32) -> &mut Part {
        let mut part = Part::new(Form::Solid { name }, at, turn, paint::STONE, ("dress", self.parts.len() as u32));
        part.scale = scale;
        part.hard = false;
        self.parts.push(part);
        self.parts.last_mut().expect("one was put")
    }

    fn mark(&mut self, middle: Vec3, size: Vec3, turn: f32, paint: Color) {
        let mut part = Part::new(Form::Block { size }, middle, turn, paint, ("dress", self.parts.len() as u32));
        part.hard = false;
        self.parts.push(part);
    }

    fn turn(&mut self) -> f32 {
        self.rng.range_f32(0.0, TAU)
    }

    fn pick(&mut self, names: &[&'static str]) -> &'static str {
        names[self.rng.index(names.len())]
    }

    /// The paint and the height of the ground at `at`, where it is ground.
    fn ground(&self, at: Vec2) -> Option<(Color, f32)> {
        let on = |flat: &&Flat| at.x > flat.low.x && at.y > flat.low.y && at.x < flat.high.x && at.y < flat.high.y;
        (self.flats.iter().filter(on)).max_by(|a, b| a.top.total_cmp(&b.top)).map(|flat| (flat.paint, flat.top))
    }

    /// Where feet would be at `at`, looked for from `high` down, if nothing is within
    /// `room` of it at the height of a knee.
    fn free(&self, at: Vec2, high: f32, room: f32) -> Option<f32> {
        let solids = &self.town.solids;
        let z = solids.floor(at.at_height(high), high + 1.0)?.at.z;
        let knee = at.at_height(z + 3.0);
        let clear = (0..8).all(|k| solids.ray(knee, knee + (Vec2::from_angle(TAU * k as f32 / 8.0) * room).at_height(0.0)).is_none());
        clear.then_some(z)
    }

    /// Sets one of `names` at each of `count` places of `rect`, tried at random, where
    /// the ground is one of `paints` and free for `room` round it.
    fn scatter(&mut self, rect: Rect, count: usize, names: &[&'static str], paints: &[Color], room: f32, scale: (f32, f32)) {
        for _ in 0..count {
            let at = vec2(self.rng.range_f32(rect.x, rect.x + rect.w), self.rng.range_f32(rect.y, rect.y + rect.h));
            let (name, turn, size) = (self.pick(names), self.turn(), self.rng.range_f32(scale.0, scale.1));
            let Some((_, z)) = self.ground(at).filter(|(paint, _)| paints.contains(paint)) else { continue };
            if self.free(at, 60.0, room).is_some_and(|floor| floor < 1.0) {
                self.put(name, at.at_height(z), turn, size);
            }
        }
    }

    /// The same at the feet of walls: from places of `rect` along the ground to the
    /// first wall within `far`, and `off` back from it.
    fn by_walls(&mut self, rect: Rect, count: usize, names: &[&'static str], paints: &[Color], off: f32, scale: (f32, f32)) {
        for _ in 0..count {
            let at = vec2(self.rng.range_f32(rect.x, rect.x + rect.w), self.rng.range_f32(rect.y, rect.y + rect.h));
            let (name, turn, size) = (self.pick(names), self.turn(), self.rng.range_f32(scale.0, scale.1));
            let way = Vec2::from_angle(turn);
            if self.free(at, 60.0, off).is_none_or(|floor| floor > 1.0) {
                continue;
            }
            let knee = at.at_height(5.0);
            let Some(hit) = self.town.solids.ray(knee, knee + (way * 60.0).at_height(0.0)) else { continue };
            let at = (hit.at + hit.normal * off).ground();
            if let Some((_, z)) = self.ground(at).filter(|(paint, _)| paints.contains(paint)) {
                self.put(name, at.at_height(z), turn, size);
            }
        }
    }

    /// On a wall met from `from` along `turn`: its place there and the way out of it.
    fn wall(&self, from: Vec3, turn: f32) -> Option<(Vec3, f32)> {
        let hit = self.town.solids.ray(from, from + (Vec2::from_angle(turn) * 120.0).at_height(0.0))?;
        (hit.normal.z.abs() < 0.1).then(|| (hit.at, hit.normal.ground().angle()))
    }

    /// The same, if the wall is bare and flat for `wide` along it and `high` up from
    /// `from`.
    fn bare_wall(&self, from: Vec3, turn: f32, wide: f32, high: f32) -> Option<(Vec3, f32)> {
        let (at, out) = self.wall(from, turn)?;
        let way = Vec2::from_angle(out);
        let bare = (0..9).all(|k| {
            let (s, z) = ((k % 3) as f32 * 0.5 - 0.5, (k / 3) as f32 * 0.46 + 0.04);
            let near = at + (way * 3.0 + way.perpendicular() * (s * wide)).at_height(z * high);
            !self.town.solids.inside(near) && self.wall(near, out + PI).is_some_and(|(hit, _)| ((hit - near).length() - 3.0).abs() < 0.2)
        });
        bare.then_some((at, out))
    }

    /// The face of a thin block that looks out of the wall it is on.
    fn face(&self, part: &Part) -> Option<Face> {
        let Form::Block { size } = part.form else { return None };
        let (thin, along) = if size.x < size.y { (size.x, part.turn) } else { (size.y, part.turn + HALF) };
        let way = Vec2::from_angle(along);
        let out = [along, along + PI].into_iter().find(|turn| {
            let way = Vec2::from_angle(*turn);
            self.town.solids.inside(part.at - (way * (thin / 2.0 + 1.0)).at_height(0.0)) && !self.town.solids.inside(part.at + (way * (thin / 2.0 + 1.0)).at_height(0.0))
        })?;
        let toward = if (out - along).abs() < 0.1 { 1.0 } else { -1.0 };
        Some(Face { at: part.at + (way * (toward * thin / 2.0)).at_height(0.0), out, high: size.z })
    }

    /// Bars, shutters and flowers on the windows, and doors on the doors.
    fn openings(&mut self) {
        let town = self.town;
        for part in &town.parts {
            let Form::Block { size } = part.form else { continue };
            let (thin, wide) = (size.x.min(size.y), size.x.max(size.y));
            if part.turn == 0.0 && part.tilt != 0.0 || thin > 0.9 {
                continue;
            }
            let glass = part.paint == paint::GLASS;
            let door = !glass && wide <= 9.0 && size.z >= 13.0;
            if !glass && !door {
                continue;
            }
            let Some(face) = self.face(part) else { continue };
            let foot = face.at - vec3(0.0, 0.0, face.high / 2.0);
            let inner = foot - (Vec2::from_angle(face.out) * 0.35).at_height(0.0);
            match (part.tag.0, glass) {
                ("building", true) => {
                    // One house has one kind of shutter, and only some have flowers.
                    let kinds: [&[&'static str]; 5] = [
                        &["window_b", "window_b", "window_a"], &["window_a", "window_d", "window_c"], &["window_g", "window_g", "window_d"],
                        &["window_e", "window_a", "window_e"], &["window_f", "window_a", "window_d"],
                    ];
                    let name = self.pick(kinds[part.tag.1 as usize % 5]);
                    self.put(name, inner, face.out, 1.0);
                }
                ("building", false) => {
                    let name = ["door_a", "door_b", "door_c"][part.tag.1 as usize % 3];
                    self.put(name, foot, face.out, 1.0);
                }
                ("hill", true) => {
                    let name = if part.at.x < Area::Hill.at().x { "window_g" } else { "window_f" };
                    self.put(name, inner, face.out, 0.72);
                }
                ("medina", true) => {
                    let name = self.pick(&["window_g", "window_b", "window_a"]);
                    self.put(name, inner, face.out, face.high / 8.0);
                }
                ("hill", false) => {
                    let name = if part.paint == paint::BLUE { "arch_c" } else { "arch_b" };
                    self.put(name, foot, face.out, 0.95);
                    if self.rng.chance(0.6) {
                        let side = Vec2::from_angle(face.out);
                        let pot = self.pick(&["pot_a", "pot_b", "pot_c"]);
                        self.put(pot, foot + (side * 3.4 + side.perpendicular() * 8.2).at_height(0.0), 0.0, 0.9);
                    }
                }
                ("medina", false) => {
                    let name = self.pick(&["arch_a", "arch_b"]);
                    self.put(name, foot, face.out, 0.95);
                    let side = Vec2::from_angle(face.out);
                    self.put("lantern", foot + (side.perpendicular() * 7.4).at_height(14.0), face.out, 1.0);
                }
                ("concrete", false) => {
                    let step = Vec2::from_angle(face.out);
                    if self.rng.chance(0.4) {
                        let pot = self.pick(&["pot_a", "pot_b", "pot_c"]);
                        self.put(pot, foot + (step * 2.6 + step.perpendicular() * -6.2).at_height(0.0), 0.0, 0.7);
                    }
                }
                _ => {}
            }
        }
    }

    /// The harbor's boxes, wherever one has got to, and the coolers on the tall houses.
    fn boxes(&mut self) {
        let town = self.town;
        for part in &town.parts {
            let Form::Block { size } = part.form else { continue };
            if part.tilt != 0.0 {
                continue;
            }
            let ahead = Vec2::from_angle(part.turn);
            if is_box(size) {
                for side in [-1.0, 1.0] {
                    let (end, long) = (ahead * (side * size.x / 2.0), ahead.perpendicular() * (side * size.y / 2.0));
                    let foot = part.at - vec3(0.0, 0.0, size.z / 2.0);
                    if !town.solids.inside(part.at + (end * 1.1).at_height(0.0)) {
                        self.put("hatch", foot + end.at_height(0.0), end.angle(), 1.0);
                    }
                    if part.paint != paint::WHITE && !town.solids.inside(part.at + (long * 1.3).at_height(0.0)) && self.rng.chance(0.55) {
                        let name = self.pick(&["cargo_a", "cargo_b"]);
                        self.put(name, foot + long.at_height(0.0), long.angle(), 1.0);
                    }
                }
            } else if part.tag.0 == "roofs" && size == vec3(4.4, 9.0, 5.0) {
                self.put("fan", part.at + (ahead * 2.2).at_height(-2.5), part.turn, 1.0);
            }
        }
    }

    /// A house of the street: shops on the ground floor, what grows up its sides, and
    /// what stands on its roof.
    fn house(&mut self, building: &Building) {
        let (size, high) = (building.size(), building.roof());
        let ahead = Vec2::from_angle(building.turn);
        let side = ahead.perpendicular();
        let at = |x: f32, y: f32, z: f32| (building.at + ahead * x + side * y).at_height(z);
        // The ways out of its four walls: front, back, right, left.
        let (front, right) = (side.angle(), ahead.angle());
        let shops = ["shop_a", "shop_b", "shop_c"];
        match building.kind {
            Kind::Block => {
                for x in [-25.0, 25.0] {
                    let shop = self.pick(&shops);
                    self.put(shop, at(x, size.y / 2.0, 0.0), front, 1.0);
                }
                self.put("ivy", at(-size.x / 2.0, 6.0, 0.0), right + PI, 0.95);
                self.put("sign_b", at(11.0, size.y / 2.0, 16.5), front, 1.0);
                self.put("aerial", at(size.x * 0.32, -size.y * 0.3, high), right + 0.4, 1.2);
                self.put("dish", at(-size.x * 0.05, -size.y * 0.32, high), front, 1.1);
                self.put("pot_a", at(-size.x * 0.4, size.y * 0.36, high), 0.0, 1.2);
                self.put("pot_c", at(-size.x * 0.3, size.y * 0.38, high), 0.0, 1.2);
            }
            Kind::Wings => {
                let shop = self.pick(&shops);
                self.put(shop, at(20.0, -1.0, 0.0), front, 1.0);
                let shop = self.pick(&shops);
                self.put(shop, at(size.x / 2.0, -size.y / 2.0 + 22.0, 0.0), right, 1.0);
                self.put("climber", at(-size.x / 2.0, 20.0, 0.0), right + PI, 0.95);
                self.put("aerial", at(size.x * 0.3, -size.y * 0.3, high), right, 1.2);
                self.put("washing", at(4.0, -size.y * 0.22, high + 9.0), right, 1.1);
                for x in [-9.6, 17.6] {
                    self.mark(at(x, -size.y * 0.22, high + 4.6), vec3(0.6, 0.6, 9.2), building.turn, paint::WOOD);
                }
            }
            Kind::House => {
                self.put("climber", at(24.0, size.y / 2.0, 0.0), front, 0.95);
                self.put("ivy", at(size.x / 2.0, -8.0, 0.0), right, 1.0);
                for x in [-8.6, 8.6] {
                    self.put("pot_c", at(x, size.y / 2.0 + 3.6, 0.0), 0.0, 1.1);
                }
                self.put("aerial", at(-22.0, 0.0, high + 17.0), right, 1.0);
            }
            Kind::Steps => {
                // Gardens on its steps, by the wall of the next.
                for floor in 0..building.floors {
                    let less = floor as f32 * 11.0;
                    let (x, y) = (size.x / 2.0 - less, size.y / 2.0 - less);
                    let z = (floor + 1) as f32 * 24.0;
                    if floor + 1 < building.floors {
                        for (px, py) in [(x - 9.6, y - 3.0), (-x + 9.6, y - 3.0), (-x + 3.0, -y + 9.6)] {
                            let bush = self.pick(&["bush_a", "bush_b", "bush_b"]);
                            self.put(bush, at(px, py, z), px, 0.55);
                        }
                    }
                    let name = if floor % 2 == 0 { "ivy" } else { "climber" };
                    self.put(name, at(-x * 0.4, y, z - 24.0), front, 0.85);
                }
                self.put("shop_c", at(18.0, size.y / 2.0, 0.0), front, 1.0);
            }
            Kind::Tower => {
                for k in 0..5 {
                    let turn = building.turn + TAU * (k as f32 + 0.5) / 16.0 * 3.0;
                    let out = Vec2::from_angle(turn) * (size.x / 2.0 * 0.985);
                    let z = 28.0 + 20.0 * k as f32;
                    self.put("arch_b", (building.at + out).at_height(z + 0.4), turn, 0.42);
                }
                let turn = building.turn + TAU * 4.5 / 16.0;
                self.put("arch_b", (building.at + Vec2::from_angle(turn) * (size.x / 2.0 * 0.975)).at_height(0.0), turn, 1.0);
                self.put("aerial", building.at.at_height(high), 0.3, 1.0);
            }
            Kind::Blank => {
                self.put("mural", at(-19.0, size.y / 2.0, 14.0), front, 1.15);
                self.put("shop_b", at(22.0, size.y / 2.0, 0.0), front, 1.0);
                self.put("awning_a", at(-19.0, size.y / 2.0, 13.5), front, 0.8);
                self.put("door_a", at(-19.0, size.y / 2.0, 0.0), front, 0.85);
                self.put("tagged_a", at(size.x / 2.0, 6.0, 3.0), right, 1.1);
                self.put("tagged_b", at(-size.x / 2.0, -8.0, 4.0), right + PI, 1.1);
                for x in [-0.32, 0.0, 0.32] {
                    self.put("window_a", at(size.x * x, -size.y / 2.0, high * 0.5), front + PI, 1.0);
                }
                self.put("dish", at(18.0, 12.0, high), front, 1.2);
                self.put("aerial", at(-20.0, -10.0, high), front, 1.3);
            }
        }
    }

    /// The road: its lines, its lamps, its lids and what hangs over it.
    fn street(&mut self) {
        let long = TOWN.x / 2.0;
        for k in 0..30 {
            let x = -long + 14.0 + 25.6 * k as f32;
            // None on the walk over, nor at the ends.
            if (x + 108.0).abs() > 14.0 && (x - 66.0).abs() > 14.0 {
                self.mark(vec3(x, 0.0, 0.18), vec3(11.0, 1.2, 0.3), 0.0, paint::WHITE);
            }
        }
        for x in [-108.0, 66.0] {
            for k in 0..8 {
                self.mark(vec3(x, -26.0 + 7.4 * k as f32, 0.18), vec3(14.0, 3.6, 0.3), 0.0, paint::WHITE);
            }
        }
        for side in [-1.0, 1.0] {
            // The kerb.
            self.mark(vec3(0.0, side * 32.4, 0.2), vec3(TOWN.x, 1.6, 0.7), 0.0, paint::GRANITE);
            for k in 0..10 {
                let at = vec2(-330.0 + 73.0 * k as f32 + if side > 0.0 { 36.0 } else { 0.0 }, side * 35.4);
                // None in the way of who goes down the stairs.
                let before = crate::areas::underground::mouths().iter().any(|mouth| mouth.sees.contains(at));
                if !before && self.free(at, 60.0, 2.6).is_some_and(|z| z < 1.0) {
                    self.put("lamp", at.at_height(0.0), -side * HALF, 1.0);
                }
            }
        }
        for (x, y) in [(-284.0, 14.0), (-84.0, -12.0), (40.0, -15.0), (232.0, -13.0)] {
            self.put("manhole", vec3(x, y, 0.36), 0.0, 1.0);
        }
        for (x, y, turn) in [(-205.0, -16.0, PI), (222.0, 16.0, 0.0), (262.0, -16.0, PI)] {
            self.put("arrow", vec3(x, y, 0.36), turn, 1.1);
        }
        for (x, y, scale) in [(-140.0, -21.0, 0.3), (30.0, -20.0, 0.35), (212.0, 24.0, 0.28)] {
            self.put("puddle", vec3(x, y, 0.36), x, scale);
        }
        self.traffic();
        // Flags from house to house, each line in three that hang as one.
        for x in [-226.0, -62.0, 172.0] {
            for (y, z, tilt) in [(-38.0, 56.6, -0.16), (0.0, 53.6, 0.0), (38.0, 56.6, 0.16)] {
                self.put("bunting", vec3(x, y, z), HALF, 0.97).tilt = tilt;
            }
        }
        let ground = Rect::new(-TOWN.x / 2.0, -TOWN.y / 2.0, TOWN.x, TOWN.y);
        self.by_walls(ground, 170, &["grass_a", "grass_b", "flowers_a", "bush_a", "pot_c", "pot_b"], &[paint::STONE], 3.0, (0.7, 1.0));
        self.scatter(ground, 60, &["petals", "litter", "grass_b"], &[paint::STONE], 9.0, (0.6, 1.0));
    }

    /// What stands in the lane: glass, doors, lamps and wheels on the buses and the lorry,
    /// and lamps on the light over the walk.
    fn traffic(&mut self) {
        let (lane, half) = (23.5, 8.5);
        for (from, to, bus) in [(-226.0, -150.0, true), (-66.0, 34.0, false), (98.0, 164.0, true)] {
            let long: f32 = to - from;
            for side in [-1.0, 1.0] {
                let y = lane + side * (half + 0.05);
                if bus {
                    // Glass all along with a post every so often, and a band under it.
                    let count = (long / 12.0) as usize;
                    for k in 0..count {
                        let x = from + long * (k as f32 + 0.5) / count as f32;
                        self.mark(vec3(x, y, 14.6), vec3(long / count as f32 - 1.8, 0.3, 6.4), 0.0, paint::GLASS);
                    }
                    self.mark(vec3((from + to) / 2.0, y, 8.6), vec3(long, 0.2, 1.4), 0.0, paint::WHITE);
                    if side < 0.0 {
                        for x in [from + 30.0, to - 5.5] {
                            self.mark(vec3(x, y - 0.1, 10.6), vec3(7.0, 0.3, 14.4), 0.0, paint::SLATE);
                            self.mark(vec3(x, y - 0.3, 11.0), vec3(0.5, 0.2, 13.0), 0.0, paint::WHITE);
                        }
                    }
                } else {
                    // Boards round a load, and the cab at its front.
                    for k in 0..7 {
                        let x = from + 4.0 + 12.6 * k as f32;
                        self.mark(vec3(x, y, 12.6), vec3(1.2, 0.5, 18.6), 0.0, paint::STONE);
                    }
                    self.mark(vec3(to - 8.0, y, 14.6), vec3(9.0, 0.3, 6.0), 0.0, paint::GLASS);
                    self.mark(vec3(to - 15.2, y, 12.4), vec3(1.0, 0.5, 19.0), 0.0, paint::SLATE);
                }
                let wheels: &[f32] = if bus { &[12.0, -13.0] } else { &[10.0, 20.0, -9.0] };
                for &off in wheels {
                    let x = if off > 0.0 { from + off } else { to + off };
                    // Two squares across each other are round enough from a roof.
                    for turn in [0.0, PI / 4.0] {
                        let mut part = Part::new(Form::Block { size: vec3(5.4, 0.8, 5.4) }, vec3(x, y, 3.9), 0.0, paint::ROAD, ("dress", self.parts.len() as u32));
                        (part.tilt, part.hard) = (turn, false);
                        self.parts.push(part);
                    }
                    self.mark(vec3(x, y + side * 0.45, 3.9), vec3(2.0, 0.2, 2.0), 0.0, paint::STONE);
                }
            }
            // The ends: glass across, and lamps low down.
            for (x, way, lamp) in [(to, 1.0, paint::WHITE), (from, -1.0, paint::ORANGE)] {
                if bus || way > 0.0 {
                    self.mark(vec3(x + way * 0.05, lane, 14.4), vec3(0.3, 14.0, 7.4), 0.0, paint::GLASS);
                }
                for side in [-1.0, 1.0] {
                    self.mark(vec3(x + way * 0.1, lane + side * 6.2, 5.6), vec3(0.3, 2.4, 1.8), 0.0, lamp);
                }
            }
        }
        for x in [-260.0, -245.0] {
            for side in [-1.0, 1.0] {
                for turn in [0.0, PI / 4.0] {
                    let mut part = Part::new(Form::Block { size: vec3(5.0, 1.0, 5.0) }, vec3(x, lane + side * 5.4, 3.6), 0.0, paint::ROAD, ("dress", self.parts.len() as u32));
                    (part.tilt, part.hard) = (turn, false);
                    self.parts.push(part);
                }
            }
        }
        for (k, color) in [paint::BRICK, paint::GOLD, paint::TEAL].into_iter().enumerate() {
            self.mark(vec3(-106.6, 37.0, 48.0 - 3.0 * k as f32), vec3(1.2, 2.2, 2.2), 0.0, color);
        }
    }

    /// Shallows and foam all along the island. The garage's land has its own set with it.
    fn shores(&mut self) {
        self.shore(LANDS[0], 1.0);
        // The canal is too narrow for any.
        for rect in crate::areas::dug().filter(|rect| *rect != crate::areas::narrows::CANAL) {
            self.shore(rect, if rect.h.min(rect.w) < 90.0 { 0.45 } else { 0.8 });
        }
    }

    /// Foam along the sides of `rect`, wherever there is land to one side and water to the other.
    fn shore(&mut self, rect: Rect, scale: f32) {
        let corners = [vec2(rect.x, rect.y), vec2(rect.x + rect.w, rect.y), vec2(rect.x + rect.w, rect.y + rect.h), vec2(rect.x, rect.y + rect.h)];
        for side in 0..4 {
            let (from, to) = (corners[side], corners[(side + 1) % 4]);
            let (way, long) = ((to - from).normalized(), (to - from).length());
            let step = 60.0 * scale;
            for k in 0..(long / step).ceil() as usize {
                // The last goes back over the one before it, so it ends with the line.
                let middle = from + way * (step * (k as f32 + 0.5)).min(long - step / 2.0);
                let off = way.perpendicular() * 3.0;
                let sides = [wet(middle + off), wet(middle - off)];
                if sides[0] && sides[1] {
                    continue;
                }
                // It is drawn also where two lands meet, so that nothing else is strewn otherwise.
                let name = self.pick(&["shore_a", "shore_b"]);
                if sides[0] != sides[1] {
                    let lift = 0.02 * (k % 2) as f32;
                    self.put(name, middle.at_height(WATER + 0.1 + lift), way.angle() + if sides[0] { 0.0 } else { PI }, scale);
                }
            }
        }
    }

    /// Where one ground ends and the next begins, each goes a little way into the other.
    fn edges(&mut self) {
        for (paint, name, seed) in [(paint::SAND, "patch_sand", 0.0), (paint::GRASS, "patch_grass", 0.3), (paint::PLASTER, "patch_earth", 0.6)] {
            let edges: Vec<(Vec2, Vec2)> = (self.flats.iter())
                .filter(|flat| flat.paint == paint && (flat.high - flat.low).length() > 60.0)
                .flat_map(|flat| {
                    let (a, c) = (flat.low, flat.high);
                    [(a, vec2(c.x, a.y)), (vec2(c.x, a.y), c), (c, vec2(a.x, c.y)), (vec2(a.x, c.y), a)]
                })
                .collect();
            for (from, to) in edges {
                let (way, long) = ((to - from).normalized(), (to - from).length());
                let mut s = 9.0 + seed * 20.0;
                while s < long - 9.0 {
                    let scale = self.rng.range_f32(0.35, 0.8);
                    let middle = from + way * s;
                    let turn = self.turn();
                    let lift = self.rng.range_f32(0.3, 0.55);
                    s += self.rng.range_f32(17.0, 30.0);
                    // Not on its own ground on both sides, and nowhere over an edge.
                    let off = way.perpendicular() * 4.0;
                    let sides = [self.ground(middle + off), self.ground(middle - off)];
                    if sides.iter().flatten().filter(|side| side.0 == paint).count() != 1 {
                        continue;
                    }
                    let far = 29.0 * scale;
                    let held = (0..8).all(|k| self.ground(middle + Vec2::from_angle(TAU * k as f32 / 8.0) * far).is_some());
                    if held && !wet(middle) {
                        self.put(name, middle.at_height(lift), turn, scale);
                    }
                }
            }
        }
    }

    /// An arrow painted where each long line begins, and on what it goes over next.
    fn flows(&mut self) {
        let town = self.town;
        for flow in &town.flows {
            let mut from = flow.from;
            for (k, &(_, to)) in flow.legs.iter().enumerate() {
                let way = (to - from).ground();
                // From where one stands, or a few steps on from where one lands.
                let at = from.ground() + way.normalized() * if k == 0 { 6.0 } else { 3.0 };
                let round = (0..6).map(|k| at + Vec2::from_angle(TAU * k as f32 / 6.0) * 6.5);
                let flat = |at: Vec2| town.solids.floor(at.at_height(from.z + 3.0), 6.0).filter(|hit| (hit.at.z - from.z).abs() < 0.3);
                if way.length() > 1.0 && flat(at).is_some() && round.filter(|at| flat(*at).is_some()).count() == 6 {
                    let scale = if k == 0 { 0.85 } else { 0.55 };
                    // White, but on what is pale itself.
                    const DARK: [Color; 6] = [paint::BRICK, paint::RED_ROCK, paint::ORANGE, paint::ROAD, paint::SLATE, paint::TEAL];
                    let on = |part: &&Part| match part.form {
                        Form::Block { size } => {
                            let off = at - part.at.ground();
                            let ahead = Vec2::from_angle(part.turn);
                            part.hard && (part.at.z + size.z / 2.0 - from.z).abs() < 0.5
                                && off.dot(ahead).abs() < size.x / 2.0 && off.dot(ahead.perpendicular()).abs() < size.y / 2.0
                        }
                        Form::Solid { name } => name.starts_with("bed_") && (part.at.ground() - at).length() < 30.0,
                    };
                    let dark = town.parts.iter().filter(on).any(|part| DARK.contains(&part.paint) || matches!(part.form, Form::Solid { .. }));
                    let name = if dark { "arrow" } else { "arrow_pale" };
                    self.put(name, at.at_height(from.z + 0.4), way.angle(), scale);
                }
                from = to;
            }
        }
    }

    fn all_of(area: Area) -> Rect {
        let at = area.at();
        Rect::new(at.x - 204.0, at.y - 194.0, 408.0, 388.0)
    }

    /// Pots by the edges of the roofs of an area, from `low` to `high` up.
    fn pots(&mut self, area: Area, low: f32, high: f32, names: &[&'static str], share: f32) {
        let town = self.town;
        let tag = area.tag();
        for part in &town.parts {
            let Form::Block { size } = part.form else { continue };
            let top = part.at.z + size.z / 2.0;
            if part.tag.0 != tag || !part.hard || part.tilt != 0.0 || size.x.min(size.y) < 22.0 || size.x.max(size.y) > 130.0 || top < low || top > high {
                continue;
            }
            let ahead = Vec2::from_angle(part.turn);
            for (x, y) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
                if !self.rng.chance(share) {
                    continue;
                }
                let at = part.at.ground() + ahead * (x * (size.x / 2.0 - 3.6)) + ahead.perpendicular() * (y * (size.y / 2.0 - 3.6));
                if self.free(at, top + 2.0, 3.0).is_some_and(|z| (z - top).abs() < 0.1) {
                    let (name, turn) = (self.pick(names), self.turn());
                    self.put(name, at.at_height(top), turn, 1.0);
                }
            }
        }
    }

    /// Things in a frame of an area's own.
    fn group(&mut self, area: Area, things: &[(&'static str, f32, f32, f32, f32, f32)]) {
        let middle = area.at();
        for &(name, x, y, z, turn, scale) in things {
            self.put(name, middle.at_height(0.0) + vec3(x, y, z), turn, scale);
        }
    }

    /// Lines of washing or of flags across the lanes of an area, wherever two walls
    /// stand close over one of `count` places.
    fn lines(&mut self, area: Area, count: usize, height: (f32, f32), most: f32, names: &[&'static str]) {
        let rect = Self::all_of(area);
        let mut set: Vec<Vec3> = Vec::new();
        for _ in 0..count * 40 {
            if set.len() >= count {
                break;
            }
            let at = vec3(self.rng.range_f32(rect.x, rect.x + rect.w), self.rng.range_f32(rect.y, rect.y + rect.h), self.rng.range_f32(height.0, height.1));
            let turn = if self.rng.chance(0.5) { 0.0 } else { HALF };
            let name = self.pick(names);
            let long = if name == "washing" { 24.0 } else { 40.0 };
            if self.town.solids.inside(at) || set.iter().any(|other| (*other - at).length() < 46.0) {
                continue;
            }
            let (Some(a), Some(b)) = (self.wall(at, turn), self.wall(at, turn + PI)) else { continue };
            let gap = (a.0 - b.0).length();
            if !(7.0..=most.min(long * 1.15)).contains(&gap) {
                continue;
            }
            // Its cloth hangs clear of what is under it.
            let middle = (a.0 + b.0) * 0.5;
            if self.town.solids.ray(middle, middle - vec3(0.0, 0.0, 14.0)).is_some() {
                continue;
            }
            self.put(name, middle, turn, (gap / long).max(0.62));
            set.push(middle);
        }
    }

    fn hill(&mut self) {
        let rect = Self::all_of(Area::Hill);
        self.pots(Area::Hill, 14.0, 90.0, &["pot_a", "pot_b", "pot_c", "pot_b"], 0.35);
        self.scatter(rect, 60, &["dry_grass", "pebbles_c", "grass_a"], &[paint::PLASTER], 5.0, (0.8, 1.2));
        self.by_walls(rect, 70, &["bush_b", "grass_b", "flowers_b", "bush_a"], &[paint::PLASTER], 3.4, (0.7, 1.1));
        self.stand(rect, 13, "cypress", &[paint::PLASTER], 10.0, 26.0);
        // Flowers down the white walls and vines up the old ones, where a wall is bare.
        let mut vines = 0;
        for _ in 0..400 {
            let step = 15.0 * self.rng.index(4) as f32;
            let from = vec3(self.rng.range_f32(rect.x, rect.x + rect.w), self.rng.range_f32(rect.y, rect.y + rect.h), step + 0.4);
            if vines >= 9 || self.town.solids.inside(from) {
                continue;
            }
            let turn = HALF * self.rng.index(4) as f32;
            if let Some((at, out)) = self.bare_wall(from, turn, 13.0, 18.0) {
                let near = |part: &Part| matches!(part.form, Form::Solid { name } if ["arch", "window", "climb", "ivy"].iter().any(|start| name.starts_with(start))) && (part.at - at).ground().length() < 16.0;
                if !self.parts.iter().any(near) {
                    let name = self.pick(&["climber", "ivy", "climber"]);
                    self.put(name, at - vec3(0.0, 0.0, 0.4), out, 0.72);
                    vines += 1;
                }
            }
        }
        self.group(Area::Hill, &[
            ("parasol_b", 76.0, -58.0, 45.0, 0.2, 1.0), ("parasol_b", 120.0, -86.0, 45.0, 0.5, 1.0), ("parasol_a", -4.0, 96.0, 20.0, 0.1, 0.9),
            ("bunting", -1.0, -132.0, 79.0, 0.1, 0.9),
        ]);
    }

    fn medina(&mut self) {
        let rect = Self::all_of(Area::Medina);
        self.pots(Area::Medina, 28.0, 60.0, &["pot_a", "pot_b", "pot_a", "pot_c"], 0.32);
        self.lines(Area::Medina, 12, (27.0, 33.0), 30.0, &["washing", "bunting", "washing"]);
        self.by_walls(rect, 60, &["pot_a", "pot_b", "sacks", "rope", "dry_grass"], &[paint::PLASTER], 3.6, (0.8, 1.1));
        self.scatter(rect, 40, &["petals", "pebbles_c", "dry_grass"], &[paint::PLASTER], 5.0, (0.7, 1.0));
        // A palm in the pot of each courtyard, and by the gate.
        for part in &self.town.parts {
            if part.tag.0 == "medina" && part.paint == paint::TEAL && matches!(part.form, Form::Block { size } if size.x == 7.0) {
                let turn = part.at.x;
                self.put("palm", part.at + vec3(0.0, 0.0, 2.0), turn, 1.0);
            }
        }
        self.group(Area::Medina, &[
            ("palm", -76.0, 156.0, 0.0, 0.4, 1.0), ("palm", 57.0, 154.0, 0.0, 2.8, 1.15), ("palm", 63.0, 157.0, 0.0, 1.4, 0.9),
            ("lantern", -36.5, 153.0, 22.0, HALF, 1.4), ("lantern", 28.5, 153.0, 22.0, HALF, 1.4),
            ("awning_c", -4.0, 151.6, 23.0, HALF, 1.2), ("bunting", -4.0, 158.0, 41.0, 0.0, 1.05),
            ("rope", -60.0, 140.0, 10.0, 0.0, 1.0), ("pot_b", -8.0, 18.0, 11.4, 0.0, 0.5),
        ]);
        // Cloth over the ways in.
        for (x, y, turn) in [(-90.0, 40.0, HALF), (24.0, 104.0, -HALF), (140.0, 60.0, PI), (-30.0, -90.0, HALF), (80.0, 20.0, 0.0)] {
            let from = Area::Medina.at().at_height(17.0) + vec3(x, y, 0.0);
            if let Some((at, out)) = (!self.town.solids.inside(from)).then(|| self.wall(from, turn)).flatten() {
                let name = self.pick(&["awning_a", "awning_b", "awning_c"]);
                self.put(name, at + vec3(0.0, 0.0, 2.6), out, 0.8);
            }
        }
    }

    fn roofs(&mut self) {
        let rect = Self::all_of(Area::Roofs);
        self.pots(Area::Roofs, 60.0, 160.0, &["pot_a", "aerial", "dish", "pot_c", "pot_b"], 0.6);
        self.lines(Area::Roofs, 9, (34.0, 90.0), 38.0, &["washing", "bunting", "washing"]);
        self.by_walls(rect, 70, &["grass_b", "litter", "sacks", "pot_a", "traffic_cone"], &[paint::STONE], 3.4, (0.7, 1.0));
        self.scatter(rect, 30, &["puddle", "manhole"], &[paint::STONE], 8.0, (0.25, 0.45));
        // Shops along the lanes, on the walls that have no scaffold.
        let mut count = 0;
        for _ in 0..200 {
            let from = vec3(self.rng.range_f32(rect.x, rect.x + rect.w), self.rng.range_f32(rect.y, rect.y + rect.h), 5.0);
            let turn = HALF * self.rng.index(4) as f32;
            if count >= 12 || self.town.solids.inside(from) {
                continue;
            }
            let Some((at, out)) = self.bare_wall(from, turn, 28.0, 14.0) else { continue };
            let side = Vec2::from_angle(out).perpendicular();
            let open = self.parts.iter().filter(|part| matches!(part.form, Form::Solid { name } if name.starts_with("shop"))).all(|part| (part.at.ground() - at.ground()).length() > 34.0);
            if open {
                let shop = self.pick(&["shop_a", "shop_b", "shop_c"]);
                self.put(shop, at.ground().at_height(0.0), out, 1.0);
                self.put("sign_a", at.ground().at_height(24.0) + (side * 15.0).at_height(0.0), out, 1.2);
                count += 1;
            }
        }
    }

    fn site(&mut self) {
        let rect = Self::all_of(Area::Site);
        self.scatter(rect, 46, &["traffic_cone", "planks", "rods", "sacks", "rope", "pebbles_c", "pebbles_a"], &[paint::SAND], 8.0, (0.8, 1.1));
        self.scatter(rect, 70, &["dry_grass", "pebbles_c", "grass_a"], &[paint::SAND], 5.0, (0.7, 1.1));
        self.scatter(rect, 10, &["patch_earth"], &[paint::SAND], 16.0, (0.4, 0.8));
        // Tracks of the digger.
        for k in 0..16 {
            let at = Area::Site.at() + vec2(-190.0 + 5.2 * k as f32, 156.0 - 1.6 * k as f32);
            for side in [-9.0, 9.0] {
                // None over the pit.
                if self.town.solids.floor((at + vec2(side * 0.3, side)).at_height(1.0), 2.0).is_none() {
                    continue;
                }
                self.mark((at + vec2(side * 0.3, side)).at_height(0.05), vec3(2.6, 6.0, 0.3), -0.3, paint::BAMBOO);
            }
        }
        self.group(Area::Site, &[
            ("traffic_cone", -160.0, 60.0, 0.0, 0.0, 1.2), ("traffic_cone", -148.0, 62.0, 0.0, 0.3, 1.2), ("traffic_cone", -136.0, 63.0, 0.0, 0.6, 1.2),
            ("rods", -40.0, -58.0, 24.0, 0.3, 1.0), ("sacks", 30.0, -92.0, 24.0, 0.0, 1.2), ("sacks", 12.0, -60.0, 48.0, 1.0, 1.2),
            ("planks", -30.0, -96.0, 72.0, 0.4, 1.0), ("rope", 50.0, -90.0, 96.0, 0.0, 1.2), ("rods", 10.0, -92.0, 96.0, 1.4, 1.0),
            ("tagged_a", -101.0 + 1.6, 130.0, 6.0, 0.0, 1.2),
        ]);
    }

    fn harbor(&mut self) {
        let rect = Self::all_of(Area::Harbor);
        let z = WATER + 0.14;
        self.scatter(rect, 40, &["rope", "sacks", "planks", "puddle", "litter"], &[paint::STONE], 8.0, (0.6, 1.0));
        self.by_walls(rect, 40, &["grass_b", "dry_grass"], &[paint::STONE], 2.4, (0.7, 1.0));
        // Lines on the quay, the way the crane goes.
        for y in [-36.0, 22.0] {
            let at = Area::Harbor.at() + vec2(66.0, y);
            self.mark(at.at_height(0.05), vec3(240.0, 1.4, 0.4), 0.0, paint::SLATE);
        }
        self.group(Area::Harbor, &[
            ("foam", -116.0, 49.5, z, 0.0, 0.75), ("foam", -114.0, 79.5, z, 1.0, 0.75), ("foam", -132.0, 114.0, z, 2.0, 0.5),
            ("foam", -104.0, 114.0, z, 2.5, 0.5), ("foam", -132.0, 154.0, z, 0.4, 0.5), ("foam", -104.0, 154.0, z, 1.2, 0.5),
            ("foam", -30.5, 114.0, z, 3.0, 0.75), ("foam", -21.5, 154.0, z, 4.0, 0.75), ("foam", 125.0, 124.0, z, 0.0, 1.5),
            ("buoy", -62.0, 134.0, WATER, 0.0, 1.0), ("buoy", 40.0, 160.0, WATER, 0.0, 1.0), ("buoy", 60.0, 128.0, WATER, 1.0, 1.0),
            ("rope", -88.0, 20.0, 6.6, 0.0, 0.8), ("rope", 20.0, 20.0, 6.6, 0.0, 0.8), ("rope", -18.0, 72.0, 3.0, 0.0, 1.0),
            ("bunting", -34.0, 68.0, 42.0, 0.06, 0.9), ("window_a", 126.0, 32.0, 6.0, PI, 1.0),
            ("planks", -84.0, 186.0, WATER + 2.0, 0.5, 1.0),
        ]);
    }

    fn concrete(&mut self) {
        let rect = Self::all_of(Area::Concrete);
        self.by_walls(rect, 110, &["grass_b", "grass_a", "flowers_a", "litter"], &[paint::PAVING], 2.6, (0.7, 1.0));
        self.scatter(rect, 30, &["puddle", "litter", "grass_b"], &[paint::PAVING], 8.0, (0.35, 0.7));
        self.lines(Area::Concrete, 3, (55.0, 80.0), 30.0, &["washing"]);
        // Paint on the walls, where nobody minds.
        for (name, x, y, z, turn, scale) in [
            ("mural", 116.0, 10.0, 34.0, HALF, 1.7), ("mural", 6.0, -50.0, 0.6, HALF, 0.92), ("tagged_a", 60.0, 200.0, 4.0, -HALF, 1.6),
            ("tagged_b", -2.0, -170.0, 7.0, HALF, 0.82), ("tagged_b", 185.0, 150.0, 6.0, PI, 0.95), ("tagged_a", 20.0, 50.0, 6.0, 0.0, 0.95),
            ("tagged_b", -104.0, -140.0, 0.8, HALF, 0.55), ("ivy", -70.0, 190.0, 0.4, -HALF, 1.3), ("ivy", 120.0, 190.0, 0.4, -HALF, 1.5),
            ("climber", 90.0, 20.0, 1.0, HALF, 1.1),
        ] {
            let from = Area::Concrete.at().at_height(0.0) + vec3(x, y, z);
            if self.town.solids.inside(from) {
                continue;
            }
            let (wide, high) = match name {
                "mural" => (28.0, 22.0),
                "ivy" | "climber" => (14.0, 22.0),
                _ => (26.0, 9.0),
            };
            if let Some((at, out)) = self.bare_wall(from, turn, wide * scale, high * scale) {
                self.put(name, at, out, scale);
            }
        }
        self.group(Area::Concrete, &[
            ("football", -20.0, 40.0, 0.1, 0.4, 1.0), ("hopscotch", -48.0, 60.0, 0.2, 0.3, 1.0),
            ("grass_a", -90.0, -44.0, 12.0, 0.0, 1.0), ("grass_b", -120.0, -118.0, 12.0, 1.0, 1.0), ("flowers_a", -70.0, -118.0, 12.0, 1.0, 1.0),
        ]);
    }

    fn park(&mut self) {
        let rect = Self::all_of(Area::Park);
        self.scatter(rect, 330, &["grass_a", "grass_b", "grass_a", "flowers_a", "flowers_b"], &[paint::GRASS], 4.0, (0.8, 1.3));
        self.by_walls(rect, 60, &["grass_a", "grass_b", "flowers_b", "bush_b"], &[paint::GRASS], 3.0, (0.8, 1.1));
        self.scatter(rect, 14, &["patch_deep", "patch_deep", "patch_earth"], &[paint::GRASS], 14.0, (0.4, 0.8));
        // Lines on the soft ground: a ring round the middle, and a court.
        let middle = Area::Park.at() + vec2(-88.0, 0.0);
        for k in 0..40 {
            let way = Vec2::from_angle(TAU * k as f32 / 40.0);
            for (far, color) in [(24.0, paint::WHITE), (66.0, paint::GOLD)] {
                if k % 2 == 0 || far < 30.0 {
                    let at = middle + way * far;
                    if self.ground(at).is_some_and(|(paint, _)| paint == paint::TEAL) {
                        self.mark(at.at_height(0.3), vec3(1.0, TAU * far / 40.0, 0.2), way.angle(), color);
                    }
                }
            }
        }
        let court = Area::Park.at() + vec2(92.0, 0.0);
        for (x, y, w, h) in [(0.0, -80.0, 128.0, 1.0), (0.0, 80.0, 128.0, 1.0), (-64.0, 0.0, 1.0, 161.0), (64.0, 0.0, 1.0, 161.0), (0.0, 0.0, 128.0, 1.0)] {
            self.mark((court + vec2(x, y)).at_height(0.3), vec3(w, h, 0.2), 0.0, paint::WHITE);
        }
        self.group(Area::Park, &[
            ("hopscotch", 44.0, -20.0, 0.42, 0.2, 1.0), ("football", 100.0, -44.0, 0.3, 0.0, 1.0), ("football", -20.0, 130.0, 0.0, 1.0, 1.0),
            ("bunting", 118.0, 14.0, 47.0, 0.0, 0.6), ("tagged_b", 74.0, -121.9, 20.0, HALF, 1.6), ("mural", 124.0, -121.9, 17.0, HALF, 1.0),
            ("pot_b", -78.0, -8.0, 20.0, 0.0, 1.0), ("parasol_a", 170.0, 90.0, 0.0, 0.3, 1.1),
        ]);
        self.trees(rect, 8, 26.0);
    }

    /// Firs, and what falls from them.
    fn trees(&mut self, rect: Rect, count: usize, room: f32) {
        self.stand(rect, count, "pine", &[paint::GRASS], room, 34.0);
    }

    /// `count` trees that are only seen, `room` from anything hard and `off` from every
    /// way someone goes.
    fn stand(&mut self, rect: Rect, count: usize, name: &'static str, paints: &[Color], room: f32, off: f32) {
        let town = self.town;
        let mut stand: Vec<Vec2> = Vec::new();
        for _ in 0..count * 60 {
            if stand.len() >= count {
                break;
            }
            let at = vec2(self.rng.range_f32(rect.x, rect.x + rect.w), self.rng.range_f32(rect.y, rect.y + rect.h));
            let (scale, turn) = (self.rng.range_f32(0.8, 1.35), self.turn());
            let grows = self.ground(at).is_some_and(|(paint, _)| paints.contains(&paint));
            let way = in_the_way(town, at, off);
            if grows && !way && stand.iter().all(|other| (*other - at).length() > 24.0) && self.free(at, 90.0, room).is_some_and(|z| z < 1.0) {
                self.put(name, at.at_height(0.0), turn, scale);
                self.put("litter", at.at_height(0.0), turn, 1.4);
                stand.push(at);
            }
        }
    }

    fn cliffs(&mut self) {
        let rect = Self::all_of(Area::Cliffs);
        let whole = Rect::new(rect.x, rect.y, rect.w, rect.h);
        self.scatter(whole, 420, &["grass_a", "grass_b", "grass_a", "flowers_a", "pebbles_a"], &[paint::GRASS], 4.0, (0.9, 1.5));
        self.by_walls(whole, 90, &["grass_a", "bush_a", "flowers_a", "pebbles_c"], &[paint::GRASS], 3.0, (0.8, 1.2));
        self.scatter(whole, 16, &["patch_deep", "patch_earth", "patch_sand"], &[paint::GRASS], 14.0, (0.4, 0.9));
        self.trees(whole, 7, 24.0);
        // Foam round what stands in the sea, and grass on the tops of it.
        let z = WATER + 0.14;
        let mut things: Vec<(&'static str, f32, f32, f32, f32, f32)> = Vec::new();
        for (k, (x, y, wide)) in [(-112.0, 122.0, 3.7), (-2.0, 134.0, 3.1), (-223.5, 165.0, 2.8), (153.0, 136.0, 3.1)].into_iter().enumerate() {
            things.push(("foam", x, y, z, k as f32, wide));
        }
        things.extend([("buoy", 60.0, 180.0, WATER, 0.0, 1.0), ("parasol_a", 154.0, 66.0, 5.3, 0.0, 1.0), ("parasol_b", 136.0, 62.0, 5.3, 0.4, 0.9)]);
        self.group(Area::Cliffs, &things);
        for mark in &self.town.marks {
            if mark.area == Area::Cliffs {
                for k in 0..4 {
                    let at = mark.at.ground() + Vec2::from_angle(k as f32 * 1.7 + 0.5) * (6.0 + 2.5 * k as f32);
                    if let Some(z) = self.free(at, mark.at.z + 6.0, 1.0).filter(|z| (z - mark.at.z).abs() < 4.0) {
                        self.put(["grass_a", "flowers_a", "grass_b", "pebbles_c"][k], at.at_height(z), k as f32, 1.1);
                    }
                }
            }
        }
    }

    fn wood(&mut self) {
        let rect = Self::all_of(Area::Wood);
        self.scatter(rect, 260, &["fern", "grass_b", "grass_a", "fern", "litter"], &[paint::GRASS], 4.0, (0.9, 1.5));
        self.scatter(rect, 40, &["mushrooms", "flowers_a", "pebbles_a"], &[paint::GRASS], 3.0, (0.9, 1.3));
        self.scatter(rect, 90, &["litter", "pebbles_c", "dry_grass", "litter"], &[paint::SAND], 4.0, (0.8, 1.2));
        self.by_walls(rect, 130, &["fern", "grass_b", "mushrooms", "fern", "pebbles_a"], &[paint::GRASS, paint::SAND], 3.0, (0.8, 1.3));
        self.scatter(rect, 14, &["patch_deep", "patch_moss", "patch_earth"], &[paint::GRASS], 10.0, (0.4, 0.9));
        self.trees(rect, 22, 18.0);
        self.group(Area::Wood, &[("cairn", 150.0, 26.0, 0.0, 0.0, 1.2), ("cairn", 56.0, 60.0, 0.0, 1.0, 1.0)]);
    }

    fn canyon(&mut self) {
        let rect = Self::all_of(Area::Canyon);
        self.scatter(rect, 170, &["dry_grass", "pebbles_b", "pebbles_c", "dry_grass", "scrub"], &[paint::SAND], 4.5, (0.8, 1.3));
        self.by_walls(rect, 110, &["pebbles_b", "scrub", "dry_grass", "pebbles_b"], &[paint::SAND], 4.0, (0.9, 1.4));
        self.by_walls(rect, 16, &["cactus", "cactus", "cairn"], &[paint::SAND], 5.0, (0.8, 1.15));
        // Reeds and grass by the water.
        for _ in 0..260 {
            let at = vec2(self.rng.range_f32(rect.x, rect.x + rect.w), self.rng.range_f32(rect.y + 200.0, rect.y + rect.h));
            let (name, turn) = (self.pick(&["reeds", "grass_b", "reeds", "bush_a"]), self.turn());
            let by = (0..8).any(|k| wet(at + Vec2::from_angle(TAU * k as f32 / 8.0) * 7.0));
            if by && !wet(at) && self.free(at, 60.0, 4.0).is_some_and(|z| z.abs() < 1.0) {
                self.put(name, at.at_height(0.0), turn, 0.9);
            }
        }
        // What someone drew on the red fin and on the walls of the gorge.
        for (x, y, z, turn) in [(0.0, 90.0, 12.0, PI), (-60.0, 110.0, 14.0, 0.0), (60.0, 60.0, 5.0, -HALF)] {
            let from = Area::Canyon.at().at_height(0.0) + vec3(x, y, z);
            if let Some((at, out)) = (!self.town.solids.inside(from)).then(|| self.bare_wall(from, turn, 24.0, 12.0)).flatten() {
                self.put("rock_art", at, out, 1.1);
            }
        }
        for mark in &self.town.marks {
            if mark.area == Area::Canyon {
                for (k, name) in ["dry_grass", "pebbles_b", "scrub", "cairn"].into_iter().enumerate() {
                    let at = mark.at.ground() + Vec2::from_angle(k as f32 * 1.6 + 0.2) * (9.0 + 2.0 * k as f32);
                    if let Some(z) = self.free(at, mark.at.z + 6.0, 2.0).filter(|z| (z - mark.at.z).abs() < 3.0) {
                        self.put(name, at.at_height(z), k as f32, 0.9);
                    }
                }
            }
        }
    }

    /// Bays and arrows along the deck, lights under it, and what grows in the garden and outside.
    fn garage(&mut self) {
        self.shore(LANDS[1], 1.0);
        self.shore(LANDS[2], 1.0);
        let middle = (Area::Garage.at() + garage::MIDDLE).at_height(0.0);
        for turn in 0..GARAGE.turns {
            self.put("paint_bays", middle + vec3(0.0, 0.0, GARAGE.rise * turn as f32), 0.0, 1.0);
            for k in 0..6 {
                let side = 4.0 + 8.0 * k as f32;
                let at = middle + GARAGE.on(turn, side, 53.0, 0.5);
                let slope = trig::atan2(GARAGE.rise, TAU * 53.0);
                self.put("arrow", at, GARAGE.way(side).angle() + HALF, 1.0).tilt = slope;
                // Under the deck over it, where there is one.
                if turn + 1 < GARAGE.turns {
                    let at = middle + GARAGE.on(turn + 1, side, 58.0, -GARAGE.thick - 0.3);
                    self.mark(at, vec3(15.0, 2.0, 0.8), GARAGE.way(side).angle(), paint::WHITE);
                }
            }
        }
        for side in [2.0, 12.0, 22.0, 38.0] {
            let at = middle + GARAGE.on(3, side, 95.6, 0.0);
            self.put("lamp", at, GARAGE.way(side).angle() + PI, 0.8);
        }
        // The garden, but not in the car.
        for k in 0..46 {
            let far = 24.0 * self.rng.range_f32(0.1, 1.0).sqrt();
            let turn = self.turn();
            let at = middle + (Vec2::from_angle(turn) * far).at_height(0.0);
            if let Some(z) = self.free(at.ground(), 8.0, 1.2).filter(|z| *z < 2.0) {
                let name = ["grass_a", "fern", "flowers_a", "grass_b", "flowers_b"][k % 5];
                self.put(name, at.ground().at_height(z), turn, 0.9);
            }
        }
        let rect = Self::all_of(Area::Garage);
        self.by_walls(rect, 120, &["grass_b", "litter", "grass_a", "dry_grass"], &[paint::PAVING, paint::ROAD], 2.6, (0.7, 1.0));
        self.scatter(rect, 40, &["puddle", "litter", "grass_b", "manhole"], &[paint::PAVING, paint::ROAD], 6.0, (0.3, 0.6));
        self.group(Area::Garage, &[
            ("traffic_cone", -50.0, 78.0, 0.0, 0.0, 1.2), ("traffic_cone", -47.0, 70.0, 0.0, 0.4, 1.2), ("traffic_cone", -96.0, 78.0, 0.0, 0.8, 1.2),
            ("arrow", -83.0, 122.0, 0.4, -HALF, 1.0), ("arrow", -61.0, 106.0, 0.4, HALF, 1.0),
        ]);
        // The ground of the old town goes a little way over the edge of the paving, beside the road.
        let edge = LANDS[0].y;
        for k in 0..5 {
            let (turn, scale, off) = (self.turn(), self.rng.range_f32(0.32, 0.48), self.rng.range_f32(-3.0, 3.0));
            self.put("patch_earth", vec3(17.0 + 16.0 * k as f32, edge + off, 0.3 + 0.04 * k as f32), turn, scale);
        }
        // On the outside of the lanes, where no one runs, and the last houses of the old town.
        self.group(Area::Garage, &[
            ("mural", 42.0, 101.1, 8.0, HALF, 1.4), ("tagged_a", 78.0, 101.1, 12.0, HALF, 1.0), ("mural_walls", 85.0, 38.1, 72.0, HALF, 1.1),
            ("mural_coil", 65.9, -62.0, 84.0, PI, 1.8),
            ("arch_a", 150.0, 166.0, 0.0, 0.0, 0.95), ("arch_b", 174.0, 182.0, 0.0, HALF, 0.95), ("arch_a", 124.0, 140.0, 0.0, HALF, 0.95),
            ("lantern", 131.4, 140.0, 14.0, HALF, 1.0), ("lantern", 150.0, 158.6, 14.0, 0.0, 1.0), ("awning_a", 100.0, 120.0, 19.0, PI, 0.9),
            ("palm", 96.0, 178.0, 0.0, 0.7, 1.0), ("pot_a", 145.0, 105.0, 44.0, 0.0, 1.0), ("pot_c", 115.0, 183.0, 42.0, 0.0, 1.0),
        ]);
    }
}

/// Whether `at` is within `room` of a line or a trick, or of the way people look and go
/// from where they start.
fn in_the_way(town: &Town, at: Vec2, room: f32) -> bool {
    town.lines.iter().any(|line| away(at, line.from.ground(), line.to.ground()) < room)
        || town.tricks.iter().any(|trick| away(at, trick.from.ground(), trick.to.ground()) < room)
        || Area::ALL.into_iter().any(|area| {
            // The camera is some way behind who starts.
            let (from, to) = (area.at() + area.start().0, area.at() + area.start().1);
            away(at, from - (to - from).normalized() * 70.0, to) < room + 8.0
        })
}

/// A box of the harbor.
pub fn is_box(size: Vec3) -> bool {
    size == vec3(48.0, 20.0, 20.0)
}

/// How far `at` is from the line `from` to `to`.
fn away(at: Vec2, from: Vec2, to: Vec2) -> f32 {
    let way = to - from;
    let share = ((at - from).dot(way) / way.dot(way).max(1.0)).clamp(0.0, 1.0);
    (at - (from + way * share)).length()
}

/// What is far over the island and out to sea, at a step of the game: it drifts, and is
/// the same for everyone in a match.
pub fn draw_far(d: &mut DrawList, tick: u32) {
    let time = tick as f32 / 60.0;
    // Clouds go slowly over, and come back on the other side.
    let mut rng = Rng::new(77);
    for k in 0..22 {
        // The last few are north of the garage.
        let y = if k < 18 { -1100.0 + 2200.0 * (k as f32 + 0.5) / 18.0 } else { -1180.0 - 100.0 * (k - 18) as f32 };
        let x = rng.range_f32(-1500.0, 1500.0);
        let (z, scale) = (rng.range_f32(300.0, 420.0), rng.range_f32(0.7, 1.5));
        let x = (x + time * 1.6 + 1500.0).rem_euclid(3000.0) - 1500.0;
        d.solid(if k % 2 == 0 { "cloud_a" } else { "cloud_b" }, vec3(x, y, z)).turn(0.3 * (k % 5) as f32 - 0.6).scale(scale).no_shadow().tag("cloud", k);
    }
    for (k, (x, y, scale)) in [(-1420.0, -240.0, 1.5), (-1250.0, 760.0, 1.1), (1440.0, -420.0, 1.6), (1300.0, 760.0, 1.0), (240.0, -1560.0, 1.7), (-520.0, 1200.0, 1.2), (560.0, 1240.0, 0.8)].into_iter().enumerate() {
        d.solid(if k % 2 == 0 { "islet_a" } else { "islet_b" }, vec3(x, y, WATER)).turn(k as f32 * 1.3).scale(scale).no_shadow().tag("islet", k as u32);
    }
    // Boats that lean and rise with the sea.
    for (k, (x, y, turn)) in [(-980.0, 330.0, 0.6), (-300.0, 860.0, -0.5), (330.0, 830.0, 2.6), (1060.0, 330.0, 1.9), (980.0, -180.0, 0.3), (-560.0, -860.0, 2.9)].into_iter().enumerate() {
        let (sin, cos) = trig::sin_cos(time * 0.9 + k as f32 * 2.0);
        let lean = Turn3::about_z(turn) * Turn3::about(vec3(1.0, 0.0, 0.0), 0.06 + 0.04 * cos);
        let on = Vec2::from_angle(turn) * (60.0 * trig::sin(time * 0.03 + k as f32));
        d.solid("sailboat", (vec2(x, y) + on).at_height(WATER + 0.6 * sin)).orient(lean).scale(1.2).no_shadow().tag("sailboat", k as u32);
    }
    // Clear of the tag house, which is as high as they are.
    for (k, (x, y, z)) in [(-70.0, -1180.0, 215.0), (900.0, 700.0, 260.0)].into_iter().enumerate() {
        let (sin, cos) = trig::sin_cos(time * 0.02 + k as f32 * 2.0);
        d.solid("balloon", vec3(x + 120.0 * cos, y + 60.0 * sin, z + 10.0 * trig::sin(time * 0.11))).scale(1.5).no_shadow().tag("balloon", k as u32);
    }
    // Gulls, round and round over the harbor, the cliffs and the sea by the park.
    for k in 0..GULLS {
        let (at, turn) = gull(k, tick);
        // A few beats, then a glide.
        let beat = (tick / 9 + k * 5) % 22;
        let name = if beat < 8 && beat % 2 == 1 { "gull_down" } else { "gull_up" };
        d.solid(name, at).turn(turn + HALF).tag("gull", k);
    }
}

/// How many gulls there are.
pub const GULLS: u32 = 14;

/// Where a gull is at a step of the game, and how far round its ring.
pub fn gull(k: u32, tick: u32) -> (Vec3, f32) {
    let (time, n) = (tick as f32 / 60.0, k as f32);
    let (x, y) = [(600.0, 470.0), (-620.0, 500.0), (-160.0, 610.0)][k as usize % 3];
    let (far, fast) = (50.0 + 9.0 * n, 0.32 - 0.012 * n);
    let turn = time * fast + n * 1.9;
    let at = vec2(x, y) + Vec2::from_angle(turn) * far;
    let z = 95.0 + 6.0 * (k % 5) as f32 + 5.0 * trig::sin(time * 0.5 + n);
    (at.at_height(z), turn)
}
