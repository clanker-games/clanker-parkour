//! Where a player sees from. It is the head of their runner, but for three things a
//! neck does and a camera on a stick does not, since what the body does at once is a
//! jolt to who looks out of it:
//!
//! - Over something low the legs come up under a head that goes up by less, so only a
//!   part of that rise is seen, `camera_vault`.
//! - On a bar the head is near the hands, and goes to and fro by less than the body
//!   under it, `camera_swing`.
//! - Any other change of speed, the start of a jump, feet on the ground or hands on a
//!   bar, is taken up over a moment, `camera_ease`. What goes on at one speed is not
//!   behind at all, so a fall is seen where it is.
//!
//! It is all to be looked at: no move reads it. With the three at 1, 1 and 0 the eye is
//! the head and nothing else.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::Tuning;
use crate::bar::WIDEST;
use crate::geom::{Body, Solids, lerp};
use crate::ledge::Ledges;
use crate::runner::{Mode, Place, RUNNER, Runner};
use crate::track::{from_letters, letters};

/// How high the eyes are over the feet, and how much lower on the ground.
const HIGH: f32 = 13.0;
const LOWER: f32 = 6.5;
/// How much of what a move held back is given back in a step once it is over.
const GIVES: f32 = 0.12;
/// The furthest the eye is from the head by what it takes up, in units.
const FURTHEST: f32 = 6.0;
/// The room there is round an eye, which sees nothing that is nearer than a unit.
const NEAR: Body = Body { radius: 1.3, height: 2.6, lift: 0.0 };
/// One who is further than this from where they were a step ago was put there.
const PUT: f32 = 8.0;

/// The eye of a player, one step after their runner each step.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(into = "String", try_from = "String")]
pub struct Eye {
    /// Where it is, and how fast it goes.
    pub at: Vec3,
    pub vel: Vec3,
    /// Where it would be if it took up nothing.
    aim: Vec3,
    /// What a move holds back of the head's way: which move, and what is left to give back of
    /// what the one before held, or to take of what this one began with.
    held: Vec3,
    by: Holds,
    rest: Vec3,
}

/// The head of a body that stands or hangs straight, wherever the runner is.
pub fn head(runner: &Runner) -> Vec3 {
    runner.shown() + vec3(0.0, 0.0, HIGH - LOWER * runner.low)
}

/// The moves that hold back a part of the head's way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Holds {
    Nothing,
    Vault,
    Swing,
}

/// An eye in a state is whole numbers of this part of a unit, as a pose is, and so small ones
/// of how fast it goes, in letters: one who joins a match is sent little, and has it as
/// everyone else does.
const FINE: f32 = 256.0;
const FAST: f32 = 32.0;

fn fine(v: Vec3, part: f32) -> Vec3 {
    vec3((v.x * part).round(), (v.y * part).round(), (v.z * part).round()) * (1.0 / part)
}

impl From<Eye> for String {
    fn from(eye: Eye) -> String {
        let mut bytes = Vec::with_capacity(34);
        for x in [eye.aim.x, eye.aim.y, eye.aim.z] {
            bytes.extend(&((x * FINE).round() as i32).to_le_bytes()[..3]);
        }
        for (v, part) in [(eye.at - eye.aim, FINE), (eye.vel, FAST), (eye.held, FINE), (eye.rest, FINE)] {
            bytes.extend([v.x, v.y, v.z].into_iter().flat_map(|x| ((x * part).round() as i16).to_le_bytes()));
        }
        bytes.push(eye.by as u8);
        // Most of the time no move holds anything.
        while bytes.last() == Some(&0) {
            bytes.pop();
        }
        letters(&bytes)
    }
}

impl TryFrom<String> for Eye {
    type Error = &'static str;

    fn try_from(text: String) -> Result<Eye, &'static str> {
        let mut bytes = from_letters(&text)?;
        if bytes.len() > 34 {
            return Err("an eye is 34 bytes");
        }
        bytes.resize(34, 0);
        let place = |k: usize| (i32::from_le_bytes([0, bytes[k], bytes[k + 1], bytes[k + 2]]) >> 8) as f32 / FINE;
        let way = |k: usize, part: f32| {
            let [x, y, z] = [0, 2, 4].map(|axis| f32::from(i16::from_le_bytes([bytes[k + axis], bytes[k + axis + 1]])) / part);
            vec3(x, y, z)
        };
        let aim = vec3(place(0), place(3), place(6));
        let by = match bytes[33] {
            0 => Holds::Nothing,
            1 => Holds::Vault,
            2 => Holds::Swing,
            _ => return Err("no move holds an eye by that number"),
        };
        Ok(Eye { at: aim + way(9, FINE), vel: way(15, FAST), aim, held: way(21, FINE), rest: way(27, FINE), by })
    }
}

/// What the move it is at holds back of the way its feet go.
fn holds(runner: &Runner, place: Place<'_>, tuning: &Tuning) -> (Holds, Vec3) {
    match runner.mode {
        Mode::Vault { from, .. } => {
            let up = (runner.shown().z - from.z).max(0.0);
            (Holds::Vault, vec3(0.0, 0.0, up * (1.0 - tuning.camera_vault)))
        }
        Mode::Swing { bar, along, side, angle, .. } => {
            let feet = |angle: f32| Some(place.ledges.bar(bar)?.feet(&RUNNER, along, place.ledges.bar(bar)?.across * side, angle));
            let out = feet(angle).zip(feet(0.0)).map_or(Vec3::ZERO, |(out, under)| out - under);
            (Holds::Swing, out * (1.0 - tuning.camera_swing))
        }
        _ => (Holds::Nothing, Vec3::ZERO),
    }
}

impl Eye {
    fn new(runner: &Runner) -> Eye {
        let at = head(runner);
        Eye { at, vel: runner.vel, aim: at, held: Vec3::ZERO, by: Holds::Nothing, rest: Vec3::ZERO }.fine()
    }

    /// As it is in a state.
    fn fine(self) -> Eye {
        let [at, aim, held, rest] = [self.at, self.aim, self.held, self.rest].map(|v| fine(v, FINE));
        Eye { at, vel: fine(self.vel, FAST), aim, held, rest, by: self.by }
    }

    /// The eye a step after `eye`, or a new one for who has none.
    pub fn step(eye: Option<Eye>, runner: &Runner, place: Place<'_>, tuning: &Tuning) -> Eye {
        let head = head(runner);
        let Some(mut eye) = eye.filter(|eye| (eye.aim + eye.held - head).length() < PUT) else {
            return Eye::new(runner);
        };
        let (by, holds) = holds(runner, place, tuning);
        // A vault takes a step to begin and a part of one to end in which the body is where it
        // was: the run goes on for who sees it.
        let vaults = by == Holds::Vault || eye.by == Holds::Vault;
        // One move after another goes on from what the last one held.
        eye.rest = if by == eye.by { eye.rest * (1.0 - GIVES) } else { eye.held - holds };
        (eye.by, eye.held) = (by, holds + eye.rest);
        let aim = head - eye.held;
        // How far it was behind before this step, and how fast the head goes in it.
        let (gap, goes) = (eye.aim - eye.at, (aim - eye.aim) * (1.0 / DT));
        let goes = if vaults { runner.vel.ground().at_height(goes.z) } else { goes };
        eye.aim = aim;
        if tuning.camera_ease <= 0.0 {
            (eye.at, eye.vel) = (aim, goes);
            return eye.fine();
        }
        // A weight on a spring that never swings past, and is pulled along at the speed of
        // the head: only a change of that speed parts them.
        let stiff = 1.0 / tuning.camera_ease.max(DT);
        eye.vel = eye.vel + (gap * (stiff * stiff) + (goes - eye.vel) * (2.0 * stiff)) * DT;
        eye.at = eye.at + eye.vel * DT;
        let off = eye.at - aim;
        if off.length() > FURTHEST {
            eye.at = aim + off * (FURTHEST / off.length());
        }
        eye.fine()
    }
}

/// Where one sees from whose head is at `head` and whose eye has gone to `eye`: as far there
/// as nothing is close before it, or in it.
pub fn clear(solids: &Solids, head: Vec3, eye: Vec3) -> Vec3 {
    let free = |at: Vec3| solids.fits(&NEAR, at - vec3(0.0, 0.0, NEAR.radius)) && solids.ray(head, at).is_none();
    (1..=8).rev().map(|part| lerp(head, eye, part as f32 / 8.0)).find(|at| free(*at)).unwrap_or(head)
}

/// Whether `at` is on a bar: thin enough to see past, and too thin to hide anyone.
fn on_a_bar(ledges: &Ledges, at: Vec3) -> bool {
    ledges.near(at.ground(), WIDEST).into_iter().filter_map(|id| ledges.bar(ledges.get(id)?.bar?)).any(|bar| {
        let way = bar.b - bar.a;
        let along = ((at - bar.a).dot(way) / way.dot(way)).clamp(0.0, 1.0);
        let off = at - lerp(bar.a, bar.b, along);
        off.ground().length() < bar.wide * 0.5 + 0.2 && (-WIDEST - 0.2..0.2).contains(&off.z)
    })
}

/// How much of the way from `head` to `wanted`, behind it, the eye goes that looks at a runner:
/// to a little before what is in between. A bar is not: one who swings on it goes to and fro
/// under it, and each time the view would be at their neck for a moment.
pub fn behind(place: Place<'_>, head: Vec3, wanted: Vec3) -> f32 {
    let long = (wanted - head).length();
    let mut from = 0.0;
    // In at one side of a bar and out at the other, a few of them in a row.
    for _ in 0..16 {
        let Some(hit) = place.solids.ray(lerp(head, wanted, from), wanted) else {
            break;
        };
        let share = from + (1.0 - from) * hit.share;
        if !on_a_bar(place.ledges, hit.at) {
            return (share * 0.88).max(0.08);
        }
        from = share + 0.05 / long;
        if from >= 1.0 {
            break;
        }
    }
    let free = |share: f32| place.solids.fits(&NEAR, lerp(head, wanted, share) - vec3(0.0, 0.0, NEAR.radius));
    if from == 0.0 || free(1.0) { 1.0 } else { 0.88 }
}
