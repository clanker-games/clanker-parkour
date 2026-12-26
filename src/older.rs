//! Whether a time is of the game as it is now. A shared world keeps times for longer than the
//! island and the moves stay as they are, and a time from before a wall was moved, or a sprint
//! made faster, is not one to be held to. So each run has a [`Ground`]: the patches of the
//! island it went over, and a number made of what stands on them and of how a body moves.
//! When a world is opened the number is made again, and a run whose number is another is old.
//!
//! No one has to say that something changed. What stands there is read from the triangles, and
//! how a body moves from [`proof`]: its numbers in `tuning.toml`, and ten runs in a yard of boxes
//! that go through every move but the crawl, for a change in the code. One that shows in none of
//! them is hardly one that a time would show.

use std::sync::OnceLock;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::Tuning;
use crate::geom::{Solids, cross};
use crate::ledge::Ledges;
use crate::runner::{Mode, Moves, Place, RUNNER, Runner, Want};
use crate::track::{Track, from_letters, letters};

/// How wide a patch of the island is, in units.
const PATCH: f32 = 32.0;
/// What stands this far from a run is of it: what hands and feet reach.
const REACH: f32 = 10.0;
/// Parts of a unit that places are told apart in: a wall that is moved less is not moved.
const FINE: f32 = 16.0;

/// What is lower than this is of the underground, and what is higher of the island: a run on the
/// one is no older for a change to the other.
const UNDER: f32 = -20.0;
/// The two of them, as the bits a [`Ground`] says where it is by.
const ISLAND: u8 = 1;
const BELOW: u8 = 2;
/// A triangle that is longer than this and no higher than feet on the ground is a part of that
/// ground: how it is cut into triangles is no matter, only what there is of it in a patch.
const WIDE: f32 = 100.0;

/// Goes on with a number, `hash`, from another.
fn mix(hash: u32, more: u32) -> u32 {
    (hash.rotate_left(5) ^ more).wrapping_mul(0x9e37_79b1)
}

pub(crate) fn mix_place(hash: u32, at: Vec3) -> u32 {
    [at.x, at.y, at.z].into_iter().fold(hash, |hash, along| mix(hash, (along * FINE).round() as i32 as u32))
}

/// The patches a run went over, two bytes each, and the number of what was there.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ground {
    #[serde(rename = "at")]
    patches: Patches,
    #[serde(rename = "is")]
    number: u32,
    /// Whether it was on the island, in the underground or both.
    #[serde(rename = "in", default = "on_the_island", skip_serializing_if = "is_the_island")]
    levels: u8,
}

fn on_the_island() -> u8 {
    ISLAND
}

fn is_the_island(levels: &u8) -> bool {
    *levels == ISLAND
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(into = "String", try_from = "String")]
struct Patches(Vec<u8>);

impl From<Patches> for String {
    fn from(patches: Patches) -> String {
        letters(&patches.0)
    }
}

impl TryFrom<String> for Patches {
    type Error = &'static str;

    fn try_from(text: String) -> Result<Patches, &'static str> {
        let bytes = from_letters(&text)?;
        if bytes.len().is_multiple_of(2) { Ok(Patches(bytes)) } else { Err("a patch of ground is cut off") }
    }
}

impl Ground {
    /// Of a run on what `solids` has, by one who moves by `moves`.
    pub fn of(track: &Track, solids: &Solids, moves: &Moves) -> Ground {
        let patch = |along: f32| (along / PATCH).floor().clamp(-128.0, 127.0) as i8;
        let mut patches: Vec<(i8, i8)> = Vec::new();
        let mut levels = 0;
        for at in track.places() {
            levels |= if at.z < UNDER { BELOW } else { ISLAND };
            for i in patch(at.x - REACH)..=patch(at.x + REACH) {
                patches.extend((patch(at.y - REACH)..=patch(at.y + REACH)).map(|j| (i, j)));
            }
        }
        patches.sort_unstable();
        patches.dedup();
        let patches = Patches(patches.into_iter().flat_map(|(i, j)| [i as u8, j as u8]).collect());
        let levels = if levels == 0 { ISLAND } else { levels };
        let number = Ground::number(&patches, levels, solids, moves);
        Ground { patches, number, levels }
    }

    /// Whether it is as it was: the same things stand there, and a body moves as it did.
    pub fn is_as_it_was(&self, solids: &Solids, moves: &Moves) -> bool {
        self.number == Ground::number(&self.patches, self.levels, solids, moves)
    }

    fn number(patches: &Patches, levels: u8, solids: &Solids, moves: &Moves) -> u32 {
        // A triangle's place among the others is no matter, so theirs are summed.
        let mut stands = 0u32;
        for &[i, j] in patches.0.as_chunks::<2>().0 {
            let patch = u32::from(i) << 8 | u32::from(j);
            let (i, j) = (i as i8, j as i8);
            let low = vec2(f32::from(i), f32::from(j)) * PATCH;
            let mut wide = [0.0; 4];
            solids.over(low, low + vec2(PATCH, PATCH), |corners| {
                let highest = corners.iter().map(|at| at.z).fold(f32::NEG_INFINITY, f32::max);
                if levels & if highest < UNDER { BELOW } else { ISLAND } == 0 {
                    return;
                }
                let long = (0..3).map(|k| (corners[k] - corners[(k + 1) % 3]).length()).fold(0.0, f32::max);
                if long > WIDE && (UNDER..=1.0).contains(&highest) {
                    for (sum, more) in wide.iter_mut().zip(flat(corners, low)) {
                        *sum += more;
                    }
                    return;
                }
                let one = corners.into_iter().fold(0x51_7c_c1, mix_place);
                stands = stands.wrapping_add(mix(one, patch));
            });
            // Whole numbers, and none of them near where one would be rounded up or down.
            let one = wide.into_iter().fold(0x2f_0b_33, |hash, sum| mix(hash, (sum / 4.0 + 0.37).round() as i32 as u32));
            stands = stands.wrapping_add(mix(one, patch));
        }
        mix(stands, proof(moves))
    }
}

/// What there is of a triangle over the patch at `low`: how large it is as seen along x, y and
/// z, and that times how high it is. Of two triangles these are the same as of the two that a
/// cut makes of them, and where two sides lie on one another there is nothing.
fn flat(corners: [Vec3; 3], low: Vec2) -> [f32; 4] {
    let mut shape = corners.map(|at| at - low.at_height(0.0)).to_vec();
    let sides: [fn(Vec3) -> f32; 4] = [|at| at.x, |at| PATCH - at.x, |at| at.y, |at| PATCH - at.y];
    for inside in sides {
        let whole = std::mem::take(&mut shape);
        for (k, &at) in whole.iter().enumerate() {
            let next = whole[(k + 1) % whole.len()];
            let (one, other) = (inside(at), inside(next));
            if one >= 0.0 {
                shape.push(at);
            }
            if (one >= 0.0) != (other >= 0.0) {
                shape.push(at + (next - at) * (one / (one - other)));
            }
        }
    }
    let mut sums = [0.0; 4];
    for k in 2..shape.len() {
        let out = cross(shape[k - 1] - shape[0], shape[k] - shape[0]) * 0.5;
        let high = (shape[0].z + shape[k - 1].z + shape[k].z) / 3.0;
        for (sum, more) in sums.iter_mut().zip([out.x, out.y, out.z, out.z * high]) {
            *sum += more;
        }
    }
    sums
}

/// How long one of the yard's runs does a thing: up to a place along it, in the air until the
/// top of a jump, or for some steps.
#[derive(Clone, Copy)]
enum Until {
    At(f32),
    For(u32),
}
use Until::{At, For};

/// What is held: `j` jump, `d` drop, `s` sprint, and `-` no way to go.
type Legs = &'static [(Until, &'static str)];

/// Where each of the runs goes, all to the east: how far south it is in the yard, how high it
/// begins, a turn of its way, what it does, and the boxes that stand there, each its middle and
/// its size.
struct Try {
    high: f32,
    turn: f32,
    legs: Legs,
    boxes: &'static [(Vec3, Vec3)],
}

const TRIES: [Try; 10] = [
    // Run, sprint, a leap off the sprint, and a slide.
    Try { high: 0.0, turn: 0.0, legs: &[(For(40), ""), (For(50), "s"), (For(8), "sj"), (For(60), "s"), (For(30), "sd"), (For(20), "")], boxes: &[] },
    // Over something low, a jump off the next, and down.
    Try { high: 0.0, turn: 0.0, legs: &[(At(110.0), ""), (For(12), "j"), (For(70), "")], boxes: &[(vec3(60.0, 0.0, 4.0), vec3(6.0, 60.0, 8.0)), (vec3(115.0, 0.0, 4.0), vec3(6.0, 60.0, 8.0))] },
    // Up a wall, onto the top and over it.
    Try { high: 0.0, turn: 0.0, legs: &[(At(50.0), ""), (For(60), "j"), (For(80), "")], boxes: &[(vec3(80.0, 0.0, 17.0), vec3(40.0, 60.0, 34.0))] },
    // Along a wall and off it.
    Try { high: 0.0, turn: 0.35, legs: &[(At(40.0), ""), (For(22), "j"), (For(3), ""), (For(10), "j"), (For(60), "")], boxes: &[(vec3(130.0, 30.0, 40.0), vec3(260.0, 20.0, 80.0))] },
    // Off a roof, to land on one's feet with a roll.
    Try { high: 80.0, turn: 0.0, legs: &[(At(24.0), ""), (For(42), ""), (For(20), "d"), (For(50), "")], boxes: &[(vec3(0.0, 0.0, 40.0), vec3(40.0, 40.0, 80.0))] },
    // And off a higher one with none.
    Try { high: 130.0, turn: 0.0, legs: &[(At(24.0), ""), (For(160), "")], boxes: &[(vec3(0.0, 0.0, 65.0), vec3(40.0, 40.0, 130.0))] },
    // Head first.
    Try { high: 0.0, turn: 0.0, legs: &[(For(40), "s"), (For(7), "sj"), (For(5), ""), (For(20), "s"), (For(80), "")], boxes: &[] },
    // A bar to swing on, and off it again.
    Try { high: 0.0, turn: 0.0, legs: &[(At(82.0), ""), (For(8), "j"), (For(60), ""), (For(8), "j"), (For(60), "")], boxes: &[(vec3(100.0, 0.0, 25.0), vec3(1.4, 30.0, 1.4))] },
    // And one to go under, feet first.
    Try { high: 0.0, turn: 0.0, legs: &[(At(82.0), ""), (For(3), "j"), (For(4), ""), (For(20), "d"), (For(60), "")], boxes: &[(vec3(100.0, 0.0, 20.3), vec3(1.4, 60.0, 1.4))] },
    // Head first through a long low gap.
    Try { high: 0.0, turn: 0.0, legs: &[(For(40), "s"), (For(7), "sj"), (For(5), ""), (For(20), "s"), (For(200), "")], boxes: &[(vec3(92.0, 0.0, 5.0), vec3(80.0, 60.0, 10.0)), (vec3(92.0, 0.0, 28.5), vec3(80.0, 60.0, 22.0))] },
];

/// How far apart the runs are in the yard, and the most steps one takes.
const LANES: f32 = 200.0;
const LONGEST: u32 = 400;

fn yard() -> (Solids, Ledges) {
    let mut solids = Solids::new();
    solids.add_block(vec3(300.0, 800.0, -5.0), vec3(1600.0, 2400.0, 10.0), 0.0);
    for (lane, one) in TRIES.iter().enumerate() {
        for (at, size) in one.boxes {
            solids.add_block(*at + vec3(0.0, lane as f32 * LANES, 0.0), *size, 0.0);
        }
    }
    solids.finish();
    let ledges = Ledges::find(&solids, &RUNNER);
    (solids, ledges)
}

/// Goes through every run of the yard by `moves`, a step after another.
pub fn tries(moves: &Moves, mut each: impl FnMut(&Runner)) {
    static YARD: OnceLock<(Solids, Ledges)> = OnceLock::new();
    let (solids, ledges) = YARD.get_or_init(yard);
    let place = Place { solids, ledges, wet: |_| false };
    for (lane, one) in TRIES.iter().enumerate() {
        let way = Vec2::from_angle(one.turn);
        let mut runner = Runner::new(vec3(0.0, lane as f32 * LANES, one.high), one.turn);
        let (mut did, mut left) = (Vec::new(), LONGEST);
        for (until, held) in one.legs {
            let mut gone = 0;
            while left > 0 && match until { At(x) => runner.pos.x < *x, For(steps) => gone < *steps } {
                let holds = |key: char| held.contains(key);
                let go = if holds('-') { Vec2::ZERO } else { way };
                runner.step(place, moves, Want { go, jump: holds('j'), drop: holds('d'), sprint: holds('s') }, &mut did);
                each(&runner);
                (gone, left) = (gone + 1, left - 1);
            }
        }
    }
}

/// The game's own moves and their number, which takes some milliseconds to make: `World::new`
/// asks for it, so that it is there before anyone plays.
pub(crate) fn usual() -> &'static (Moves, u32) {
    static USUAL: OnceLock<(Moves, u32)> = OnceLock::new();
    USUAL.get_or_init(|| {
        let moves = Tuning::default().moves;
        let number = prove(&moves);
        (moves, number)
    })
}

/// A number of how a body moves by `moves`: of each of its numbers, and of where a body is at
/// each step of the yard's runs.
pub fn proof(moves: &Moves) -> u32 {
    let (usual, number) = usual();
    if moves == usual { *number } else { prove(moves) }
}

fn prove(moves: &Moves) -> u32 {
    let mut hash = Save::of(moves).json().bytes().fold(0x9e_37, |hash, byte| mix(hash, u32::from(byte)));
    tries(moves, |runner| hash = mix(mix_place(hash, runner.pos), kind(runner.mode)));
    hash
}

/// Each move by a number of its own.
fn kind(mode: Mode) -> u32 {
    match mode {
        Mode::Ground => 0,
        Mode::Air => 1,
        Mode::Hang { .. } => 2,
        Mode::Way { .. } => 3,
        Mode::Vault { .. } => 4,
        Mode::Wall { .. } => 5,
        Mode::Swing { .. } => 6,
        Mode::Slide { .. } => 7,
        Mode::Roll { .. } => 8,
        Mode::Down { .. } => 9,
        Mode::Rise { .. } => 10,
        Mode::Dive { .. } => 11,
        Mode::Crawl { .. } => 12,
        Mode::Under { .. } => 13,
    }
}
