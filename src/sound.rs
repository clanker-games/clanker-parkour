//! What is heard: which sound an event plays and where, and the sounds that last, from the
//! state. Nothing here is state and no move reads it. What each sound is made of is
//! `assets/sounds.toml`, and `docs/sound.md` is the design.

use std::sync::OnceLock;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::areas::{LANDS, WATER, dug, garage, taghouse, underground, wet};
use crate::runner::Mode;
use crate::town::{Form, Part, paint};
use crate::{Event, Seat, World, dress};

/// How far a sound carries, in units: 35 meters.
pub const HEARING: f32 = 280.0;
/// How far over the town a training place is for the ear, and one over the next, so that no one
/// hears a friend who is at another.
const APART: f32 = 4000.0;
/// Down at this speed one lands with all their weight, in units a second. A jump on the level
/// comes down at 57.
const HEAVY: f32 = 85.0;

/// What is underfoot, as a landing on it sounds, and a step in water.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ground {
    /// Stone, concrete, tiles and plaster.
    Hard,
    Wood,
    /// Grass, sand, beds and sofas.
    Soft,
    /// The boxes of the harbor, and the steel of the site.
    Metal,
    Water,
}

impl Ground {
    pub fn of(part: &Part) -> Ground {
        let size = match part.form {
            Form::Block { size } => size,
            Form::Solid { name } => {
                return match name {
                    "patch_grass" | "patch_sand" | "garage_garden" => Ground::Soft,
                    "trunk" | "log" | "limb" => Ground::Wood,
                    _ => Ground::Hard,
                };
            }
        };
        let bright = [paint::TEAL, paint::GOLD, paint::ORANGE, paint::BLUE].contains(&part.paint);
        match part.paint {
            _ if dress::is_box(size) || garage::is_car(size) => Ground::Metal,
            paint::GOLD if part.tag.0 == "prop" => Ground::Wood,
            paint::GRASS | paint::SAND | paint::LEAF => Ground::Soft,
            paint::WOOD | paint::BAMBOO => Ground::Wood,
            _ if bright && part.tag.0 == "home" => Ground::Soft,
            _ if bright && ["prop", "site", "harbor"].contains(&part.tag.0) => Ground::Metal,
            _ => Ground::Hard,
        }
    }
}

/// Where what is at `at` in a training place, or in the town, is for the ear.
fn heard_at(drill: Option<u8>, at: Vec3) -> Vec3 {
    at + vec3(0.0, 0.0, drill.map_or(0.0, |drill| APART * (f32::from(drill) + 1.0)))
}

impl Seat {
    /// Where the sounds they make come from, which is where they are but for a training place's
    /// being far from everywhere.
    pub(crate) fn sounds_from(&self) -> Vec3 {
        heard_at(self.drill(), self.runner.pos)
    }

    /// What their feet are on, or come down on.
    pub(crate) fn treads(&self) -> Ground {
        let (pos, place) = (self.runner.pos, self.place());
        if (place.wet)(pos) {
            return Ground::Water;
        }
        let town = self.town();
        (town.solids.floor(pos + vec3(0.0, 0.0, 2.0), 8.0)).map_or(Ground::Hard, |hit| town.under[hit.piece as usize])
    }
}

/// One of a few recordings of the same thing, by where it happened: no two steps in a row are at
/// one place, and it is the same one for all who hear it.
fn one_of(sounds: &[&'static str], at: Vec3) -> &'static str {
    sounds[((at.x * 0.37 + at.y * 0.61 + at.z * 0.23).abs() as usize) % sounds.len()]
}

const STEPS_SOFT: [&str; 4] = ["step_soft_1", "step_soft_2", "step_soft_3", "step_soft_4"];
const STEPS_WATER: [&str; 4] = ["step_water_1", "step_water_2", "step_water_3", "step_water_4"];
const LANDINGS: [&str; 2] = ["land_1", "land_2"];
/// The same step and landing down in the underground, where the walls give them back.
const STEPS_DEEP: [&str; 4] = ["step_deep_1", "step_deep_2", "step_deep_3", "step_deep_4"];
const LANDINGS_DEEP: [&str; 2] = ["land_deep_1", "land_deep_2"];
const JUMPS: [&str; 3] = ["jump_1", "jump_2", "jump_3"];

/// The sound of an event for seat `seat`. What a body does all hear, from where it is; what one
/// does in a menu is theirs alone.
pub fn of(event: &Event, seat: u32) -> Option<&'static str> {
    let own = |whose: u32, sound: &'static str| (whose == seat).then_some(sound);
    let plays = |players: u32, sound: &'static str| (players >> seat & 1 == 1).then_some(sound);
    match *event {
        // One step for all that is dry, as the owner has it for now.
        Event::Stepped { on: Ground::Water, at, .. } => Some(one_of(&STEPS_WATER, at)),
        Event::Stepped { at, .. } => Some(one_of(if at.z < underground::DEEP { &STEPS_DEEP } else { &STEPS_SOFT }, at)),
        Event::Landed { on: Ground::Water, .. } => Some("splash"),
        Event::Landed { speed, .. } if speed > HEAVY => Some("land_heavy"),
        // And one landing.
        Event::Landed { at, .. } => Some(one_of(if at.z < underground::DEEP { &LANDINGS_DEEP } else { &LANDINGS }, at)),
        Event::Jumped { at, .. } => Some(one_of(&JUMPS, at)),
        Event::Caught { .. } => Some("catch"),
        // The feet that come down after it are enough: the owner wants none of its own.
        Event::Climbed { .. } => None,
        Event::Hopped { .. } | Event::Leapt { .. } => Some("leap"),
        Event::Dropped { .. } => Some("let_go"),
        Event::Vaulted { .. } => Some("vault"),
        Event::WallRan { .. } => Some("on_wall"),
        Event::Kicked { .. } => Some("kick"),
        Event::Swung { .. } => Some("grab_bar"),
        Event::Flew { .. } => Some("fly"),
        Event::Slid { .. } => Some("slide_in"),
        Event::Rolled { .. } => Some("roll"),
        Event::Fell { .. } => Some("tumble"),
        Event::GotUp { .. } => Some("get_up"),
        Event::Dived { .. } => Some("dive"),
        Event::WentUnder { .. } => Some("under_bar"),
        // A friend is in: all are told.
        Event::Joined { .. } => Some("joined"),
        Event::Left { .. } => None,
        Event::Returned { seat: whose } => own(whose, "returned"),
        Event::Opened { seat: whose, .. } => own(whose, "opened"),
        Event::Dressed { seat: whose } => own(whose, "dressed"),
        Event::WentTo { seat: whose, .. } | Event::WentHome { seat: whose } => own(whose, "travel"),
        Event::Passed { seat: whose, .. } => own(whose, "passed"),
        Event::Learned { seat: whose, .. } => own(whose, "learned"),
        Event::PhoneOut { seat: whose } => own(whose, "phone_out"),
        Event::PhoneAway { seat: whose } => own(whose, "phone_away"),
        Event::Dialed { seat: whose, .. } => own(whose, "dial"),
        Event::Tuned { .. } | Event::Welcomed { .. } | Event::Practised { .. } => None,
        Event::HintsBack { seat: whose } => own(whose, "passed"),
        Event::FlagPlanted { .. } => Some("flag"),
        // A race to try, and a best time that is beaten, are for all.
        Event::RacePlanted { .. } => Some("race"),
        Event::Raced { best: true, .. } => Some("best"),
        Event::Raced { seat: whose, .. } => own(whose, "finished"),
        Event::OnTheMark { seat: whose } => own(whose, "mark"),
        Event::SetOff { seat: whose } => own(whose, "set_off"),
        Event::WentBy { seat: whose } => own(whose, "went_by"),
        Event::Missed { seat: whose } | Event::Grounded { seat: whose } => own(whose, "missed"),
        Event::GroundRuled { seat: whose } | Event::WayAsked { seat: whose } => own(whose, "mark"),
        Event::WayEnded { seat: whose, there: true } => own(whose, "went_by"),
        Event::WayEnded { seat: whose, there: false } => own(whose, "flags_up"),
        Event::FlagsUp { seat: whose } | Event::RaceLeft { seat: whose } => own(whose, "flags_up"),
        // A round of tag is heard by all who are in it, wherever they are.
        Event::TagBegan { players, .. } => plays(players, "tag_begins"),
        Event::TagOn { players, .. } => plays(players, "tag_on"),
        Event::Tagged { seat: whose, .. } if whose == seat => Some("tag_you"),
        Event::Tagged { by: Some(whose), .. } if whose == seat => Some("tag_passed"),
        Event::Tagged { players, .. } => plays(players, "tag"),
        Event::TagJoined { players, .. } => plays(players, "tag_joined"),
        Event::TagLeft { players, .. } => plays(players, "tag_left"),
        Event::TagOver { players } => plays(players, "tag_over"),
    }
}

/// Where an event's sound comes from, or none for one that is only said.
pub fn place(event: &Event) -> Option<[f32; 3]> {
    match *event {
        Event::Stepped { at, .. }
        | Event::Jumped { at, .. }
        | Event::Landed { at, .. }
        | Event::Caught { at, .. }
        | Event::Climbed { at, .. }
        | Event::Hopped { at, .. }
        | Event::Leapt { at, .. }
        | Event::Dropped { at, .. }
        | Event::Vaulted { at, .. }
        | Event::WallRan { at, .. }
        | Event::Kicked { at, .. }
        | Event::Swung { at, .. }
        | Event::Flew { at, .. }
        | Event::Slid { at, .. }
        | Event::Rolled { at, .. }
        | Event::Fell { at, .. }
        | Event::GotUp { at, .. }
        | Event::Dived { at, .. }
        | Event::WentUnder { at, .. }
        | Event::FlagPlanted { at, .. } => Some(at.into()),
        _ => None,
    }
}

/// Places along the water's edge, not far from one another: the rim of the land and of what is
/// dug out of it.
fn shore() -> &'static [Vec2] {
    static SHORE: OnceLock<Vec<Vec2>> = OnceLock::new();
    const EACH: f32 = 40.0;
    SHORE.get_or_init(|| {
        let rim = |rect: Rect| {
            let corners = [vec2(rect.x, rect.y), vec2(rect.x + rect.w, rect.y), vec2(rect.x + rect.w, rect.y + rect.h), vec2(rect.x, rect.y + rect.h)];
            (0..4).flat_map(move |k| {
                let (from, to) = (corners[k], corners[(k + 1) % 4]);
                let count = ((to - from).length() / EACH).ceil().max(1.0) as usize;
                (0..count).map(move |n| from + (to - from) * (n as f32 / count as f32))
            })
        };
        // Where one land joins another there is no water.
        let sides = [vec2(2.0, 2.0), vec2(2.0, -2.0), vec2(-2.0, 2.0), vec2(-2.0, -2.0)];
        let by_water = |at: &Vec2| sides.into_iter().any(|off| wet(*at + off));
        LANDS.into_iter().chain(dug()).flat_map(rim).filter(by_water).collect()
    })
}

/// Where the sea is heard from at `ear`: the middle of the shore in hearing, the near of it
/// weighed most, so that it goes with one who walks along it. None with no shore so near.
pub fn sea(ear: Vec3) -> Option<Vec3> {
    let (mut sum, mut weights) = (Vec2::ZERO, 0.0);
    for &at in shore() {
        let to = at - ear.ground();
        let near = 1.0 - to.length() / HEARING;
        if near > 0.0 {
            sum += to * (near * near);
            weights += near * near;
        }
    }
    (weights > 0.0).then(|| (ear.ground() + sum * (1.0 / weights)).at_height(WATER))
}

/// A bird that calls now and then: every so many steps, from so many on, one of its calls.
struct Bird {
    each: u32,
    from: u32,
    /// Its calls and how many steps each lasts.
    calls: &'static [(&'static str, u32)],
    at: Vec3,
    level: f32,
}

const SONGS: &[(&str, u32)] = &[("bird_song_1", 111), ("bird_song_2", 114), ("bird_song_3", 114), ("bird_song_4", 114)];

/// The birds that sing: in the wood, in the park and by the white houses.
const BIRDS: [Bird; 4] = [
    Bird { each: 560, from: 40, calls: SONGS, at: vec3(-640.0, -20.0, 46.0), level: 0.55 },
    Bird { each: 710, from: 330, calls: SONGS, at: vec3(-540.0, 90.0, 40.0), level: 0.5 },
    Bird { each: 640, from: 200, calls: SONGS, at: vec3(-230.0, 420.0, 36.0), level: 0.5 },
    Bird { each: 830, from: 510, calls: SONGS, at: vec3(-210.0, -330.0, 60.0), level: 0.4 },
];

/// Every so many steps one of the gulls overhead calls, for so many.
const GULL: (u32, u32) = (420, 132);

/// How near a lamp of the underground is when it is first heard, in units.
const HUMS: f32 = 70.0;
const DRIPS: [&str; 3] = ["drip_1", "drip_2", "drip_3"];
/// How many steps there are from one drop at a place to the next, at the least, and how many one
/// is heard.
const DRIP_EACH: u32 = 300;
const DRIP_LONG: u32 = 60;
/// Every so many steps a train goes by far off, for so many.
const RUMBLE: (u32, u32) = (3300, 540);

/// How loud the wind is for one who falls so fast, and how high it sounds. There is none on the
/// ground: the owner found it bad there twice.
fn wind(falls: f32) -> (f32, f32) {
    let rush = ((falls - 70.0) / 90.0).clamp(0.0, 1.0);
    (rush, 0.9 + 0.25 * rush)
}

impl World {
    /// Where a seat hears from: their head, with the view's right to their right.
    pub(crate) fn hears(&self, seat: u32) -> Option<Listener> {
        let own = self.seat(seat as usize)?;
        Some(own.camera(&self.tuning).listener(heard_at(own.drill(), own.head())))
    }

    /// The sounds that last, as a seat hears them.
    pub(crate) fn sounds_on(&self, seat: u32, voices: &mut Voices) {
        let Some(own) = self.seat(seat as usize) else {
            return;
        };
        let held = matches!(own.runner.mode, Mode::Way { .. } | Mode::Hang { .. });
        let (level, pitch) = wind(if held { 0.0 } else { -own.runner.vel.z });
        voices.play("wind").level(level).pitch(pitch);

        // Far down under the street one hears nothing of the island, and there alone what is there.
        if own.drill().is_none() {
            if own.head().z > underground::DEEP {
                // Nor does the day come far into the tag house.
                let out = 1.0 - taghouse::within_it(own.head());
                if let Some(at) = sea(own.head()).filter(|_| out > 0.0) {
                    voices.play("sea").place(at.into()).level(out);
                }
                if out > 0.5 {
                    self.birds(voices);
                }
            } else {
                self.deep(own.head(), voices);
            }
        }
        if let Some(station) = own.radio.station() {
            // The station goes on whether anyone listens or not: friends who have the same one
            // on hear the same bar.
            voices.play(station.sound).level(own.radio.level()).since(u64::from(self.tick));
        }
    }

    /// What there is to hear in the underground by one whose head is at `ear`: a lamp that is
    /// near, water that drips into a trench, and now and then a train a long way off.
    fn deep(&self, ear: Vec3, voices: &mut Voices) {
        let near = underground::lamps().iter().map(|lamp| (lamp.at - ear).length()).fold(f32::INFINITY, f32::min);
        voices.play("lamp_hum").level((1.0 - near / HUMS).clamp(0.0, 1.0).powi(2));
        for (k, &drip) in DRIPS.iter().enumerate() {
            // Each place has its own time, and of those that share a sound one is heard at once.
            let falls = |n: usize| (self.tick + n as u32 * 97) % (DRIP_EACH + n as u32 % 7 * 23);
            let places = underground::drips().iter().enumerate().skip(k).step_by(DRIPS.len());
            let heard = places.filter(|&(n, at)| falls(n) < DRIP_LONG && (*at - ear).length() < HEARING).map(|(n, &at)| (falls(n), at));
            if let Some((since, at)) = heard.min_by_key(|one| one.0) {
                voices.play(drip).place(at.into()).since(u64::from(since));
            }
        }
        let since = self.tick % RUMBLE.0;
        if since >= RUMBLE.0 - RUMBLE.1 {
            voices.play("far_train").since(u64::from(since + RUMBLE.1 - RUMBLE.0));
        }
    }

    fn birds(&self, voices: &mut Voices) {
        for bird in &BIRDS {
            let on = self.tick.wrapping_add(bird.each - bird.from);
            let (turn, since) = (on / bird.each, on % bird.each);
            // By turns, but not in order.
            let (call, long) = bird.calls[(turn.wrapping_mul(7) + bird.from) as usize % bird.calls.len()];
            if since < long {
                voices.play(call).level(bird.level).place(bird.at.into()).since(u64::from(since));
            }
        }
        let (each, long) = GULL;
        let (turn, since) = (self.tick / each, self.tick % each);
        if since < long {
            let at = dress::gull(turn.wrapping_mul(5) % dress::GULLS, self.tick).0;
            voices.play("gull").level(0.6).place(at.into()).since(u64::from(since));
        }
    }
}
