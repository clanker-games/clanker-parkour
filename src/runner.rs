//! A runner: runs, jumps, catches a ledge, hangs, goes along it and round its
//! corners, climbs up, hops to the next one, and drops or leaps off. Over low
//! things is `vault.rs`, under them `slide.rs`, feet on walls `wall.rs`, swinging
//! `bar.rs`, feet first under a bar `under.rs`, head first through a gap `dive.rs`, and
//! what a fall does `fall.rs`.
//!
//! Which move it is, where two could be:
//!
//! - On the ground a press of jump is a jump where that clears what is ahead, and a
//!   vault where it would run into it.
//! - In the air feet that land come first, then hands on a ledge or a bar, then feet
//!   on a wall, and those only while jump is held.
//! - Drop, held, is none of them. Pressed there by one who comes at a bar it is the way
//!   under it.
//! - Sprint, pressed in the air, is a dive, and that holds nothing until it is over.
//! - Drop, pressed on the ground, is a slide at a run, and else down over an edge to
//!   hang. Pressed just before a landing it is a roll.
//!
//! It is moved by a [`Want`], a way to go on the ground and three buttons, and knows
//! nothing of a camera, a mouse or a view, so it is the same seen from behind or
//! through its eyes. Runners do not know of one another: any number hang from one
//! ledge and none is in another's way.
//!
//! Nothing here is drawn from chance, and the same press in the same place does
//! the same thing. A choice between ledges goes to the least [`Moves`] score,
//! then to the lower number.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::fall::{Lands, Limp};
use crate::geom::{Body, Solids, lerp};
use crate::ledge::{End, Hanger, Ledge, Ledges, LinkKind, stand_spot};
use crate::vault::By;

/// How a runner is built, in units, 8 to a meter: 1.8 m tall, and 2.1 m from the
/// feet to the hands over the head. It is not in the tuning, since the ledges are
/// found for it.
pub const RUNNER: Hanger = Hanger {
    body: Body { radius: 2.4, height: 14.4, lift: 3.2 },
    reach: 16.8,
    out: 3.4,
};

/// How far a foot finds the ground beside the body's middle, so the edge of a
/// roof holds until the runner is well over it.
const FOOT: f32 = 1.7;
/// How long a body hangs in a crack before it hops out, two for each step.
const CAUGHT_UP: u32 = 10;
/// How long one in the air stays within how far of one place before it is held by
/// something: the top of a jump is a third of that.
const STAYS: u32 = 36;
const SHAKES: f32 = 1.5;
/// How many hops it tries before it is set down beside the crack.
const HOPS_OUT: u32 = 2;
/// How far from the end of a ledge that goes on to nothing the hands stop.
const HAND: f32 = 1.4;
/// Steps for which the speed that something took is still there for a move that
/// begins there: a press a little after running into a wall is as good as before.
const CARRIED: u32 = 12;
/// Steps a press of drop may come before the jump and still be meant for a bar in the air.
const WITH_JUMP: u32 = 4;
/// How low over the feet a bar is swung on by one who runs at it.
const BAR_LOW: f32 = 8.0;
/// Over half way: a stick that leans this much a way means that way.
const LEANS: f32 = 0.5;

/// The numbers that say how it feels, from `[moves]` of `tuning.toml`, which says
/// what each does.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Moves {
    pub run_speed: f32,
    pub run_gain: f32,
    pub run_stop: f32,
    pub run_ease: f32,
    pub sprint_speed: f32,
    pub sprint_gain: f32,
    pub air_gain: f32,
    pub gravity: f32,
    pub fall_most: f32,
    pub jump_height: f32,
    pub jump_early: u32,
    pub jump_late: u32,
    pub catch_out: f32,
    pub catch_side: f32,
    pub catch_over: f32,
    pub catch_low: f32,
    pub catch_rise: f32,
    pub catch_facing: f32,
    pub catch_steps: u32,
    pub catch_held: bool,
    pub clamber_height: f32,
    pub climb_steps: u32,
    pub climb_speed: f32,
    pub push_steps: u32,
    pub along_speed: f32,
    pub hop_height: f32,
    pub leap_side: f32,
    pub leap_back: f32,
    pub leap_height: f32,
    pub vault_speed: f32,
    pub vault_height: f32,
    pub vault_self: f32,
    pub vault_deep: f32,
    pub vault_drop: f32,
    pub vault_down: f32,
    pub wall_hold: u32,
    pub wall_speed: f32,
    pub wall_up: f32,
    pub wall_steps: u32,
    pub wall_gravity: f32,
    pub wall_rise: f32,
    pub wall_fall: f32,
    pub wall_kick: f32,
    pub wall_kick_height: f32,
    pub wall_most: f32,
    pub swing_length: f32,
    pub swing_gravity: f32,
    pub swing_pump: f32,
    pub swing_rest: f32,
    pub swing_most: f32,
    pub swing_kick: f32,
    pub swing_wait: u32,
    pub slide_speed: f32,
    pub slide_end: f32,
    pub slide_ease: f32,
    pub slide_turn: f32,
    pub slide_most: f32,
    pub slide_crawl: f32,
    pub slide_least: u32,
    pub dive_after: u32,
    pub dive_speed: f32,
    pub dive_down: f32,
    pub dive_turn: f32,
    pub dive_nudge: f32,
    pub under_early: u32,
    pub under_speed: f32,
    pub under_kick: f32,
    pub under_up: f32,
    pub fall_safe: f32,
    pub fall_roll: f32,
    pub roll_from: f32,
    pub roll_early: u32,
    pub roll_again: u32,
    pub roll_speed: f32,
    pub roll_steps: u32,
    pub down_least: u32,
    pub down_most: u32,
    pub rise_steps: u32,
}

/// What a player wants of their runner in a step.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Want {
    /// The way to go, seen from above in the world, at most 1 long.
    pub go: Vec2,
    pub jump: bool,
    pub drop: bool,
    pub sprint: bool,
}

/// What a runner is at.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "at", rename_all = "snake_case")]
pub enum Mode {
    Ground,
    Air,
    /// Hanging from a ledge, `along` units from its `a`. `round` is how far round
    /// a corner, 0 on the ledge itself, toward 1 past its `b` and −1 past its `a`.
    Hang { ledge: u32, along: f32, round: f32 },
    /// On a way whose end is sure: a catch, a climb, a way down to hang.
    Way { from: Vec3, via: Vec3, to: Vec3, step: u32, steps: u32, end: WayEnd },
    /// Over something low from `from`, `way` from above, at `speed`: `edge` units to
    /// its edge, which is `top` high, and `end` to where it is over.
    Vault { from: Vec3, way: Vec2, speed: f32, edge: f32, top: f32, end: f32, step: u32 },
    /// With feet on the wall whose way out is `out`: up it for a `side` of 0, or along
    /// it, to the right of one who faces it for 1 and to the left for −1.
    Wall { out: Vec2, side: f32, step: u32 },
    /// Under a bar, `along` units from its `a`, `angle` radians out toward the way it
    /// was caught, which is the bar's `across` for a `side` of 1 and back for −1, and
    /// swinging at `speed`.
    Swing { bar: u32, along: f32, side: f32, angle: f32, speed: f32 },
    /// Down on the ground and going on, for `step` steps, on what goes up at `tilt`
    /// radians the way it goes.
    Slide { step: u32, tilt: f32 },
    /// Over the shoulder after a far fall.
    Roll { step: u32, steps: u32 },
    /// Limp, after a fall that was too hard, and on the way up again from that.
    Down { step: u32 },
    Rise { step: u32, steps: u32 },
    /// Head first through the air. It began `from` feet there, and has been `held` `near`
    /// one place for so many steps.
    Dive { step: u32, from: Vec3, near: Vec3, held: u32 },
    /// On one's front, where there is no room for more.
    Crawl { step: u32 },
    /// Feet first under a bar `edge` ahead of `from`, with what is `wide` of it and its top
    /// at `top`: `low` is where feet that stood would be as the body is under it, and `end`
    /// how far on hands let go.
    Under { from: Vec3, way: Vec2, speed: f32, edge: f32, wide: f32, top: f32, low: f32, end: f32, step: u32 },
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "end", rename_all = "snake_case")]
pub enum WayEnd {
    Hang { ledge: u32, along: f32 },
    Stand { ledge: u32 },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Runner {
    /// Between the feet, or under the body of one who hangs.
    pub pos: Vec3,
    pub vel: Vec3,
    /// The way the body faces.
    pub heading: f32,
    pub mode: Mode,
    /// Steps a press of jump is still good for, and steps since the ground went.
    pub jump_kept: u32,
    pub off_ground: u32,
    /// Steps the stick has been held at the wall while hanging.
    pub pushed: u32,
    /// After a drop, only ledges lower than this are caught, until the ground.
    pub below: Option<f32>,
    /// The way at the wall it hopped or leapt along, until it lands or holds on
    /// again: hands reach for that wall with the stick held along it.
    pub wall: Option<Vec2>,
    /// How far under `pos` it is drawn: a step up is made at once and shown over
    /// a few steps.
    pub sunk: f32,
    /// How long it has been in the air and not come down, two for each step: the body is between two
    /// rocks, or under the lean of one, where there is nothing for feet.
    #[serde(default)]
    pub caught_up: u32,
    /// Where it has been in the air for `stays` steps and got no further from than a
    /// body shakes in a crack.
    #[serde(default)]
    pub stays_at: Vec3,
    #[serde(default)]
    pub stays: u32,
    /// How many hops out of a crack it has made since it last stood or held on.
    #[serde(default)]
    pub hops_out: u32,
    /// How far through its strides it is, in radians, for the figure's limbs.
    pub stride: f32,
    pub held_jump: bool,
    pub held_drop: bool,
    #[serde(default)]
    pub held_sprint: bool,
    /// Steps jump has been held for.
    #[serde(default)]
    pub jump_for: u32,
    /// How high it last stood or held on: what goes up a wall is counted from there.
    #[serde(default)]
    pub footing: f32,
    /// The speed something it ran into took, and the steps it is still good for.
    #[serde(default)]
    pub carried: Vec2,
    #[serde(default)]
    pub carried_for: u32,
    /// The way out of the wall its feet were last on, until it stands or holds on.
    #[serde(default)]
    pub ran: Option<Vec2>,
    /// Steps left for a press to kick off the wall its feet were just on, and for hands
    /// to leave the wall it kicked off alone.
    #[serde(default)]
    pub wall_late: u32,
    #[serde(default)]
    pub kicked: u32,
    /// How far off `pos` it is drawn, for a hold it is brought to at once.
    #[serde(default)]
    pub slack: Vec3,
    /// Steps a press of drop is still good for a slide, for a roll, and until a next one
    /// counts for a roll again.
    #[serde(default)]
    pub drop_kept: u32,
    #[serde(default)]
    pub roll_kept: u32,
    #[serde(default)]
    pub roll_wait: u32,
    /// Steps a press of drop in the air is still good for the way under a bar.
    #[serde(default)]
    pub under_kept: u32,
    /// How low its head is, from 0 on its feet to 1 on the ground, for the camera.
    #[serde(default)]
    pub low: f32,
    /// How much faster than a run it goes, from 0 to 1 at a full sprint, for the camera.
    #[serde(default)]
    pub rush: f32,
    /// Whether it has fallen so far that no roll saves it, which is only shown: hands and feet
    /// that find something on the way still do.
    #[serde(default)]
    pub lost: bool,
    /// The body of one who is down, as it lies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limp: Option<Box<Limp>>,
}

/// What a runner did in a step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Did {
    Jumped,
    Landed { speed: f32 },
    Caught { ledge: u32 },
    Climbed { ledge: u32 },
    Hopped,
    Leapt,
    Dropped,
    /// Over something low, or up on it.
    Vaulted,
    /// Feet are on a wall, and go up it or along it.
    WallRan { up: bool },
    /// Off a wall.
    Kicked,
    /// Hands are on a bar.
    Swung { bar: u32 },
    /// Off a bar that swung.
    Flew,
    Slid,
    /// Out of a far fall and on.
    Rolled,
    /// A fall that was too hard.
    Fell,
    GotUp,
    /// Head first.
    Dived,
    /// Feet first under a bar.
    WentUnder,
}

/// What stands still, and the ledges found on it.
#[derive(Clone, Copy)]
pub struct Place<'a> {
    pub solids: &'a Solids,
    pub ledges: &'a Ledges,
    /// Whether feet there are in water: it is soft to fall into.
    pub wet: fn(Vec3) -> bool,
}

/// The speed up that rises `height` against `gravity`.
pub(crate) fn rise(height: f32, gravity: f32) -> f32 {
    (2.0 * height * gravity).sqrt()
}

/// `angle` brought into −π to π.
pub fn wrapped(angle: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    ((angle + PI).rem_euclid(TAU) - PI).clamp(-PI, PI)
}

/// `from` moved toward `to` by at most `most`.
fn toward(from: Vec2, to: Vec2, most: f32) -> Vec2 {
    let gap = to - from;
    let length = gap.length();
    if length <= most { to } else { from + gap * (most / length) }
}

/// Where the hands of one who hangs are, and the way out of the wall there.
pub fn hold(ledges: &Ledges, ledge: u32, along: f32, round: f32) -> Option<(Vec3, Vec2)> {
    let one = ledges.get(ledge)?;
    if round == 0.0 {
        return Some((one.at(along), one.out));
    }
    let end = if round > 0.0 { End::B } else { End::A };
    let two = ledges.get(one.link(end)?.to)?;
    let to = if round > 0.0 { two.a } else { two.b };
    let share = round.abs();
    let out = (one.out * (1.0 - share) + two.out * share).normalized();
    Some((lerp(one.end(end), to, share), out))
}

impl Runner {
    pub fn new(pos: Vec3, heading: f32) -> Runner {
        Runner {
            pos,
            vel: Vec3::ZERO,
            heading,
            mode: Mode::Ground,
            jump_kept: 0,
            off_ground: 0,
            pushed: 0,
            below: None,
            wall: None,
            sunk: 0.0,
            caught_up: 0,
            hops_out: 0,
            stays_at: pos,
            stays: 0,
            stride: 0.0,
            held_jump: false,
            held_drop: false,
            held_sprint: false,
            jump_for: 0,
            footing: pos.z,
            carried: Vec2::ZERO,
            carried_for: 0,
            ran: None,
            wall_late: 0,
            kicked: 0,
            slack: Vec3::ZERO,
            drop_kept: 0,
            roll_kept: 0,
            roll_wait: 0,
            under_kept: 0,
            low: 0.0,
            rush: 0.0,
            lost: false,
            limp: None,
        }
    }

    /// The ledge it holds or is on its way to or over.
    pub fn ledge(&self) -> Option<u32> {
        match self.mode {
            Mode::Hang { ledge, .. } => Some(ledge),
            Mode::Way { end: WayEnd::Hang { ledge, .. } | WayEnd::Stand { ledge }, .. } => Some(ledge),
            _ => None,
        }
    }

    /// Where it is drawn, between the feet.
    pub fn shown(&self) -> Vec3 {
        self.pos + self.slack - vec3(0.0, 0.0, self.sunk)
    }

    /// Goes to `at` in one step, and is seen to in a few.
    pub(crate) fn moved_at_once(&mut self, at: Vec3) {
        self.slack = self.slack + self.pos - at;
        self.pos = at;
    }

    /// Hands or feet have a hold of something: what is counted from the last one
    /// begins again.
    pub(crate) fn hold_on(&mut self) {
        self.vel = Vec3::ZERO;
        (self.pushed, self.carried_for, self.kicked, self.wall_late) = (0, 0, 0, 0);
        (self.wall, self.ran) = (None, None);
        self.jump_kept = 0;
    }

    pub fn step(&mut self, place: Place<'_>, moves: &Moves, want: Want, did: &mut Vec<Did>) {
        let pressed_drop = want.drop && !self.held_drop;
        self.jump_for = if want.jump { self.jump_for + 1 } else { 0 };
        self.jump_kept = if want.jump && !self.held_jump {
            // A swing comes round in its own time.
            if matches!(self.mode, Mode::Swing { .. }) { moves.swing_wait.max(1) } else { moves.jump_early.max(1) }
        } else {
            self.jump_kept.saturating_sub(1)
        };
        // A press for a slide has to be held till it begins. One for a roll is a press, and
        // those that come too fast after one another are none.
        self.drop_kept = match want.drop {
            true if pressed_drop => moves.jump_early.max(1),
            true => self.drop_kept.saturating_sub(1),
            false => 0,
        };
        (self.roll_kept, self.roll_wait) = (self.roll_kept.saturating_sub(1), self.roll_wait.saturating_sub(1));
        if pressed_drop && self.roll_wait == 0 {
            (self.roll_kept, self.roll_wait) = (moves.roll_early, moves.roll_again);
        }
        // One for the way under a bar counts on while it is held, and one that comes a little
        // before the jump is kept for it.
        self.under_kept = match self.mode {
            Mode::Air if pressed_drop => moves.under_early,
            Mode::Air if want.drop && self.under_kept > 0 => (self.under_kept - 1).max(1),
            Mode::Ground if pressed_drop => WITH_JUMP,
            _ => self.under_kept.saturating_sub(1),
        };
        let (before, news) = (self.mode, did.len());
        let pressed_sprint = want.sprint && !self.held_sprint;
        (self.held_jump, self.held_drop, self.held_sprint) = (want.jump, want.drop, want.sprint);
        self.sunk *= 0.8;
        if self.sunk.abs() < 0.01 {
            self.sunk = 0.0;
        }
        self.slack = self.slack * 0.75;
        if self.slack.length() < 0.01 {
            self.slack = Vec3::ZERO;
        }
        self.carried_for = self.carried_for.saturating_sub(1);
        self.kicked = self.kicked.saturating_sub(1);
        self.wall_late = self.wall_late.saturating_sub(1);
        match self.mode {
            Mode::Ground => self.run(place, moves, want, pressed_drop, did),
            Mode::Air => {
                if pressed_sprint && self.dive(place, moves, want, did) {
                    self.on_dive(place, moves, want, did);
                } else {
                    self.fly(place, moves, want, did);
                }
            }
            Mode::Hang { .. } => self.hang(place, moves, want, pressed_drop, did),
            Mode::Way { .. } => self.on_way(place, moves, want),
            Mode::Vault { .. } => self.on_vault(place, moves, did),
            Mode::Wall { .. } => self.on_wall(place, moves, want, pressed_drop, did),
            Mode::Swing { .. } => self.swing(place, moves, want, pressed_drop, did),
            Mode::Slide { .. } => self.on_slide(place, moves, want, did),
            Mode::Roll { .. } => self.on_roll(place, want),
            Mode::Down { .. } => self.on_down(place, moves, want, did),
            Mode::Rise { .. } => self.on_rise(),
            Mode::Dive { .. } => self.on_dive(place, moves, want, did),
            Mode::Crawl { .. } => self.on_crawl(place, moves, want),
            Mode::Under { .. } => self.on_under(place, moves),
        }
        if self.mode == Mode::Air && matches!(before, Mode::Ground | Mode::Slide { .. }) && self.under_kept > 0 {
            // By a jump, and not off an edge.
            self.under_kept = if did[news..].contains(&Did::Jumped) { moves.under_early } else { 0 };
        }
        let low = match self.mode {
            Mode::Slide { .. } | Mode::Down { .. } | Mode::Dive { .. } | Mode::Crawl { .. } => true,
            // Up again as it ends.
            Mode::Roll { step, steps } => step * 10 < steps * 6,
            _ => false,
        };
        self.low += (if low { 1.0 } else { 0.0 } - self.low) * 0.18;
        if self.low < 0.01 {
            self.low = 0.0;
        }
        self.lost = self.is_lost(place, moves);
        let over = self.vel.ground().length() - moves.run_speed;
        let rush = (over / (moves.sprint_speed - moves.run_speed).max(1.0)).clamp(0.0, 1.0);
        self.rush += (rush - self.rush) * 0.07;
        if self.rush < 0.01 {
            self.rush = 0.0;
        }
    }

    pub(crate) fn face(&mut self, way: Vec2, most: f32) {
        if way.length() > 0.01 {
            let turn = wrapped(way.angle() - self.heading);
            self.heading = wrapped(self.heading + turn.clamp(-most, most));
        }
    }

    /// Where the ground is for feet at `feet`: under the body's middle, or else
    /// under a foot beside it.
    pub(crate) fn ground(&self, place: Place<'_>, feet: Vec3, up: f32, down: f32) -> Option<f32> {
        let look = |aside: Vec2| {
            let at = (feet.ground() + aside).at_height(feet.z + up);
            Some(place.solids.floor(at, up + down)?.at.z)
        };
        // A step down beside a slope would put the body into it: stay up on a foot
        // until there is room.
        if let Some(z) = look(Vec2::ZERO)
            && (z >= feet.z - 0.5 || place.solids.fits(self.body(), feet.ground().at_height(z)))
        {
            return Some(z);
        }
        const S: f32 = std::f32::consts::FRAC_1_SQRT_2 * FOOT;
        const FEET: [Vec2; 8] = [
            vec2(FOOT, 0.0), vec2(S, S), vec2(0.0, FOOT), vec2(-S, S),
            vec2(-FOOT, 0.0), vec2(-S, -S), vec2(0.0, -FOOT), vec2(S, -S),
        ];
        FEET.into_iter().filter_map(look).reduce(f32::max)
    }

    /// Moves the body out of what it is in. On the ground only sideways, so
    /// nothing low lifts it, and what it runs into takes only the speed into it.
    pub(crate) fn clear(&mut self, place: Place<'_>, level: bool) {
        for _ in 0..5 {
            let Some(push) = place.solids.push(self.body(), self.pos) else {
                return;
            };
            let flat = push.way.ground();
            let way = if level && flat.length() > 0.2 {
                flat.normalized().at_height(0.0)
            } else {
                push.way
            };
            let share = way.dot(push.way).max(0.2);
            self.pos = self.pos + way * (push.depth / share + 0.001);
            let into = self.vel.dot(way);
            if into < 0.0 {
                self.vel = self.vel + way * -into;
            }
        }
    }

    /// The speed it goes at, or what something just took of it.
    fn going(&self, came: Vec2) -> Vec2 {
        if self.carried_for > 0 && self.carried.length() > came.length() { self.carried } else { came }
    }

    /// Keeps the speed `came` for a little where something took a part of it.
    fn carry(&mut self, came: Vec2) {
        if came.length() - self.vel.ground().length() > 4.0 && came.length() > self.going(Vec2::ZERO).length() {
            (self.carried, self.carried_for) = (came, CARRIED);
        }
    }

    fn run(&mut self, place: Place<'_>, moves: &Moves, want: Want, pressed_drop: bool, did: &mut Vec<Did>) {
        (self.below, self.wall, self.ran, self.kicked, self.wall_late) = (None, None, None, 0, 0);
        // At a run a press is a slide, unless the run is at an edge.
        if pressed_drop && self.way_down(place, moves) {
            did.push(Did::Dropped);
            return;
        }
        if self.drop_kept > 0 && self.slide(moves, did) {
            self.on_slide(place, moves, want, did);
            return;
        }
        let gain = if want.go == Vec2::ZERO { moves.run_stop } else { moves.run_gain };
        let now = self.vel.ground();
        let going = self.going(now);
        if self.jump_kept > 0 && self.vault(place, moves, want, going, By::Press, did)
            || self.vault(place, moves, want, going, By::Itself, did)
        {
            return;
        }
        // More speed than the run's, from a swing or off a wall, goes a little at a
        // time for one who runs on with it.
        let over = now.length() - moves.run_ease * DT;
        // A sprint grows out of a full run, on the ground alone, and what comes after it
        // has its speed as it would any other.
        let on = want.go.dot(now) > 0.7 * now.length();
        let sprint = (now.length() + moves.sprint_gain * DT).min(moves.sprint_speed);
        let own = if want.sprint && on { sprint.max(moves.run_speed) } else { moves.run_speed };
        let most = if on { over.max(own) } else { own };
        let level = toward(now, want.go * most, gain * DT);
        self.vel = level.at_height(0.0);
        self.pos = self.pos + self.vel * DT;
        self.clear(place, true);
        self.carry(level);
        self.stride = wrapped(self.stride + self.vel.ground().length() * DT * 0.26);
        self.face(self.vel.ground(), 0.25);
        let step = RUNNER.body.lift;
        match self.ground(place, self.pos, step, step) {
            Some(z) => {
                self.sunk = (self.sunk + z - self.pos.z).clamp(-step, step);
                self.pos.z = z;
                self.off_ground = 0;
                self.footing = z;
                self.clear(place, true);
            }
            None => {
                self.mode = Mode::Air;
                self.off_ground = 1;
            }
        }
        self.jump(moves, did);
    }

    /// Jumps where a press is kept and the ground is there or only just gone.
    pub(crate) fn jump(&mut self, moves: &Moves, did: &mut Vec<Did>) {
        if self.jump_kept > 0 && self.off_ground <= moves.jump_late {
            self.jump_kept = 0;
            self.vel.z = rise(moves.jump_height, moves.gravity);
            self.mode = Mode::Air;
            self.off_ground = moves.jump_late + 1;
            did.push(Did::Jumped);
        }
    }

    fn fly(&mut self, place: Place<'_>, moves: &Moves, want: Want, did: &mut Vec<Did>) {
        self.off_ground = self.off_ground.saturating_add(1);
        self.jump(moves, did);
        if self.jump_kept > 0
            && self.wall_late > 0
            && let Some(out) = self.ran
        {
            // A little after the wall ended.
            let on = self.vel.ground().dot(-out.perpendicular());
            let side = if on.abs() < 5.0 { 0.0 } else { on.signum() };
            self.kick(moves, want, out, side, did);
        }
        if want.go != Vec2::ZERO {
            // Speed over the run's is kept: only the way changes.
            let now = self.vel.ground();
            let most = now.length().max(moves.run_speed);
            let level = toward(now, want.go * most, moves.air_gain * DT);
            self.vel = level.at_height(self.vel.z);
        }
        self.vel.z = (self.vel.z - moves.gravity * DT).max(-moves.fall_most);
        let before = self.pos.z;
        let falls = self.vel;
        let (came, high) = (falls.ground(), falls.z);
        self.pos = self.pos + self.vel * DT;
        self.clear(place, false);
        self.carry(came);
        let going = self.going(came);
        self.face(self.wall.unwrap_or(want.go), 0.12);
        // One who came down fast enough to be pushed out of the ground goes up by a rounding
        // error, and has landed all the same.
        if self.vel.z <= 0.01 && self.land(place, moves, want, before, falls, did) {
            return;
        }
        if self.under_kept > 0 && self.under(place, moves, want, going, did) {
            return;
        }
        if !want.drop {
            let low = self.vel.z <= moves.catch_rise && self.vault(place, moves, want, going, By::Air, did);
            if !low && (want.jump || !moves.catch_held) {
                self.catch_going(place, moves, want, going, did);
            }
            if self.mode == Mode::Air {
                self.take_wall(place, moves, want, going, high, did);
            }
        }
        // A fall that is stopped by something that is no ground. In a crack a body
        // shakes a little up and down, so a step that falls takes back only half of
        // what one that does not has given.
        let stopped = self.mode == Mode::Air && self.vel.z <= 0.0 && before - self.pos.z < 0.02;
        self.caught_up = if stopped { self.caught_up + 2 } else { self.caught_up.saturating_sub(1) };
        if (self.pos - self.stays_at).length() > SHAKES {
            (self.stays_at, self.stays) = (self.pos, 0);
        }
        self.stays = if self.mode == Mode::Air { self.stays + 1 } else { 0 };
        if self.caught_up >= CAUGHT_UP || self.stays >= STAYS {
            (self.caught_up, self.stays) = (0, 0);
            self.hop_out(place, moves);
        }
        if self.mode != Mode::Air {
            self.hops_out = 0;
        }
    }

    /// Puts feet that came down from `before` at a speed of `came` on what is there, if
    /// anything is.
    pub(crate) fn land(
        &mut self, place: Place<'_>, moves: &Moves, want: Want, before: f32, came: Vec3, did: &mut Vec<Did>,
    ) -> bool {
        let fell = (before - self.pos.z).max(0.0);
        // Feet that come down just short of a top are put on it.
        if let Some(z) = self.ground(place, self.pos, RUNNER.body.lift, 0.0)
            && z <= before.max(self.pos.z + RUNNER.body.lift)
            && let Some((at, vel)) = self.beside(place, z)
        {
            let speed = (-came.z).max(0.0);
            let normal = place.solids.floor(self.pos.ground().at_height(z + 1.0), 2.0).map_or(vec3(0.0, 0.0, 1.0), |hit| hit.normal);
            let into = speed.min(-came.dot(normal)).max(0.0);
            let soft = (place.wet)(at.at_height(z));
            (self.pos, self.vel) = (at.at_height(self.pos.z), vel.at_height(0.0));
            self.sunk = (z - self.pos.z - fell).clamp(0.0, RUNNER.body.lift);
            self.pos.z = z;
            self.vel.z = 0.0;
            self.mode = Mode::Ground;
            self.off_ground = 0;
            self.footing = z;
            (self.caught_up, self.hops_out) = (0, 0);
            did.push(Did::Landed { speed });
            match self.lands(moves, into, soft) {
                Lands::Rolls => self.roll(moves, did),
                Lands::Falls => {
                    if want.drop || moves.catch_held && !want.jump || !self.save_on_sill(place, moves, want, did) {
                        self.go_limp(came, did);
                    }
                }
                // Held on to the ground at a run, the button is a slide.
                Lands::Fine if want.drop => _ = self.slide(moves, did),
                Lands::Fine => {}
            }
            return true;
        }
        false
    }

    /// Where the body stands on a floor at `z` under it, and how it goes on from there: a
    /// little to the side at the foot of a wall that leans, where it would be in the wall.
    fn beside(&self, place: Place<'_>, z: f32) -> Option<(Vec2, Vec2)> {
        let here = self.pos.ground();
        if place.solids.fits(&RUNNER.body, here.at_height(z)) {
            return Some((here, self.vel.ground()));
        }
        let mut there = self.clone();
        there.pos.z = z;
        there.clear(place, true);
        let stands = (there.pos.ground() - here).length() < RUNNER.body.radius
            && (there.pos.z - z).abs() < 0.05
            && there.ground(place, there.pos, 0.1, 0.1).is_some()
            && place.solids.fits(&RUNNER.body, there.pos);
        stands.then_some((there.pos.ground(), there.vel.ground()))
    }

    /// Out of a crack that holds the body and has no floor: a small hop to the
    /// nearest place it stands in, or else a jump is there to be pressed.
    fn hop_out(&mut self, place: Place<'_>, moves: &Moves) {
        self.off_ground = 0;
        self.hops_out += 1;
        // The last three are for one no hop gets out, in a cave say.
        let far = if self.hops_out > HOPS_OUT { 9 } else { 6 };
        for away in [1.5, 3.0, 4.5, 6.0, 8.0, 10.0, 14.0, 20.0, 28.0].into_iter().take(far) {
            for k in 0..12 {
                let aside = Vec2::from_angle(std::f32::consts::TAU * k as f32 / 12.0) * away;
                let beside = self.pos.ground() + aside;
                let over = beside.at_height(self.pos.z + RUNNER.reach);
                // On a floor near this height, or in the air beside, to fall on.
                let floor = place.solids.floor(over, RUNNER.reach * 2.0).map_or(beside.at_height(self.pos.z), |hit| hit.at);
                if !place.solids.fits(&RUNNER.body, floor) {
                    continue;
                }
                if self.hops_out > HOPS_OUT {
                    // Something is over it that no hop gets past. It is a step away.
                    self.pos = floor;
                    self.vel = Vec3::ZERO;
                    return;
                }
                let high = (floor.z - self.pos.z).max(0.0) + 1.5;
                let up = rise(high, moves.gravity);
                // There as it comes down again.
                let steps = 2.0 * up / moves.gravity;
                self.vel = (aside * (1.0 / steps.max(0.15))).at_height(up);
                return;
            }
        }
    }

    /// Takes the best ledge in reach, if there is one.
    pub(crate) fn catch(&mut self, place: Place<'_>, moves: &Moves, want: Want, did: &mut Vec<Did>) {
        self.catch_going(place, moves, want, self.vel.ground(), did);
    }

    fn catch_going(&mut self, place: Place<'_>, moves: &Moves, want: Want, going: Vec2, did: &mut Vec<Did>) {
        // On the way up hands wait: the ledge comes nearer, and a jump that
        // clears it lands on top with its speed.
        let rising = self.vel.z > moves.catch_rise;
        let highest = self.pos.z + self.vel.z.max(0.0) * self.vel.z / (2.0 * moves.gravity);
        let leaning = want.go.length() >= LEANS;
        let way = if leaning { want.go.normalized() } else { Vec2::from_angle(self.heading) };
        let mut best: Option<(f32, u32, f32)> = None;
        for id in place.ledges.near(self.pos.ground(), moves.catch_out + moves.catch_side) {
            let ledge = place.ledges.get(id).expect("near gives ledges");
            // A bar has no wall to stop at, so hands wait only for one feet would get
            // over, and it is caught from right under it too.
            let bar = ledge.bar.and_then(|bar| place.ledges.bar(bar));
            if rising && (bar.is_none() || highest + RUNNER.body.lift >= ledge.a.z.min(ledge.b.z)) {
                continue;
            }
            if self.kicked > 0 && self.ran.is_some_and(|ran| ran.dot(ledge.out) > 0.7) {
                continue;
            }
            // The way the runner means, or faces, is at the wall.
            let mut facing = -way.dot(ledge.out);
            if let Some(wall) = self.wall
                && facing > -0.3
            {
                facing = facing.max(-wall.dot(ledge.out));
            }
            if facing < moves.catch_facing {
                continue;
            }
            let along = within(ledge, ledge.nearest(self.pos.ground()));
            let p = ledge.at(along);
            if self.below.is_some_and(|below| p.z > below) {
                continue;
            }
            let over = p.z - self.pos.z;
            if over < moves.catch_low || over > RUNNER.reach + moves.catch_over {
                continue;
            }
            let gap = self.pos.ground() - p.ground();
            let (front, side) = (gap.dot(ledge.out), gap.dot(ledge.along()).abs());
            let under = bar.map_or(0.0, |bar| bar.wide);
            if front < -under || front > moves.catch_out || side > moves.catch_side {
                continue;
            }
            let score = (over - RUNNER.reach).abs() + side * 2.0 + (front - RUNNER.out).abs() + (1.0 - facing) * 8.0;
            if best.is_some_and(|(least, _, _)| score >= least) || !(front < 1.0 && bar.is_some() || self.sees(place, p, ledge.out)) {
                continue;
            }
            best = Some((score, id, along));
        }
        // The best that can be used. Asked last, since it is the dearest.
        let Some((_, id, along)) = best else {
            return;
        };
        let ledge = place.ledges.get(id).expect("it was near");
        let p = ledge.at(along);
        // At a run a bar is swung on from lower than one would climb up on it.
        let runs = ledge.bar.is_some() && -going.dot(ledge.out) >= moves.vault_speed;
        let low = p.z - self.pos.z <= if runs { BAR_LOW } else { moves.clamber_height };
        if (low && leaning || !ledge.hang) && self.climb(place, moves, id, along) {
            did.push(Did::Climbed { ledge: id });
            return;
        }
        if !low && self.take_bar(place, moves, id, going) {
            did.push(Did::Swung { bar: ledge.bar.expect("one was taken") });
            return;
        }
        if self.hang_from(place, moves, id, along) {
            did.push(Did::Caught { ledge: id });
        }
    }

    /// Goes to hang from a ledge, a little to a side where the body has no room.
    pub(crate) fn hang_from(&mut self, place: Place<'_>, moves: &Moves, id: u32, along: f32) -> bool {
        let Some(ledge) = place.ledges.get(id) else {
            return false;
        };
        for aside in [0.0, 1.5, -1.5, 3.0, -3.0] {
            let along = within(ledge, along + aside);
            let feet = RUNNER.feet(ledge.at(along), ledge.out);
            if place.solids.fits(&RUNNER.body, feet) {
                self.go(self.pos, lerp(self.pos, feet, 0.5), feet, moves.catch_steps, WayEnd::Hang { ledge: id, along });
                return true;
            }
        }
        false
    }

    /// Whether nothing is between the body and the edge at `p`.
    fn sees(&self, place: Place<'_>, p: Vec3, out: Vec2) -> bool {
        let hands = (p.ground() + out * 0.3).at_height(p.z + 0.4);
        let chest = self.pos + vec3(0.0, 0.0, RUNNER.body.height * 0.7);
        // Up in front of the wall and then in, as arms go.
        let front = (p.ground() + out * RUNNER.out).at_height(hands.z);
        place.solids.ray(chest, front).is_none() && place.solids.ray(front, hands).is_none()
    }

    fn go(&mut self, from: Vec3, via: Vec3, to: Vec3, steps: u32, end: WayEnd) {
        self.mode = Mode::Way { from, via, to, step: 0, steps: steps.max(1), end };
        self.hold_on();
        self.footing = to.z;
    }

    /// Starts up over the ledge, if there is room to stand.
    pub(crate) fn climb(&mut self, place: Place<'_>, moves: &Moves, id: u32, along: f32) -> bool {
        let Some(ledge) = place.ledges.get(id) else {
            return false;
        };
        if !ledge.stand {
            return false;
        }
        for aside in [0.0, 1.5, -1.5, 3.0, -3.0] {
            let along = within(ledge, along + aside);
            let p = ledge.at(along);
            let Some(top) = stand_spot(place.solids, &RUNNER.body, p, ledge.out) else {
                continue;
            };
            // Over the edge on the way, still out from it.
            let over = (p.ground() + ledge.out * RUNNER.out).at_height(top.z.max(p.z));
            if !place.solids.fits(&RUNNER.body, over) {
                continue;
            }
            // Less is left to climb for one who caught it low.
            let share = ((over.z - self.pos.z) / RUNNER.reach).clamp(0.4, 1.0);
            let steps = (moves.climb_steps as f32 * share).round() as u32;
            self.go(self.pos, over, top, steps, WayEnd::Stand { ledge: id });
            return true;
        }
        false
    }

    /// From the edge of a top, turns and goes down to hang from it.
    fn way_down(&mut self, place: Place<'_>, moves: &Moves) -> bool {
        let mut best: Option<(f32, u32, f32)> = None;
        let now = self.vel.ground();
        let runs = now.length() >= moves.slide_speed;
        for id in place.ledges.near(self.pos.ground(), 6.0) {
            let ledge = place.ledges.get(id).expect("near gives ledges");
            // Along an edge at a run no one means it.
            if !ledge.hang || runs && now.dot(ledge.out) < moves.catch_facing * now.length() {
                continue;
            }
            let along = within(ledge, ledge.nearest(self.pos.ground()));
            let p = ledge.at(along);
            let apart = (p.ground() - self.pos.ground()).length();
            let feet = RUNNER.feet(p, ledge.out);
            if (p.z - self.pos.z).abs() > 2.0 || apart > 6.0 || best.is_some_and(|(least, _, _)| apart >= least)
                || !place.solids.fits(&RUNNER.body, feet)
            {
                continue;
            }
            best = Some((apart, id, along));
        }
        let Some((_, id, along)) = best else {
            return false;
        };
        let ledge = place.ledges.get(id).expect("it was near");
        let p = ledge.at(along);
        let over = (p.ground() + ledge.out * RUNNER.out).at_height(p.z.max(self.pos.z));
        if !place.solids.fits(&RUNNER.body, over) {
            return false;
        }
        self.go(self.pos, over, RUNNER.feet(p, ledge.out), moves.climb_steps, WayEnd::Hang { ledge: id, along });
        true
    }

    fn on_way(&mut self, place: Place<'_>, moves: &Moves, want: Want) {
        let Mode::Way { from, via, to, step, steps, end } = self.mode else {
            return;
        };
        let step = step + 1;
        // Each part of the way takes its share of the steps, by its length.
        let (first, second) = ((via - from).length(), (to - via).length());
        let whole = first + second;
        let gone = whole * step as f32 / steps as f32;
        self.pos = if step >= steps || whole <= 0.0 {
            to
        } else if gone < first {
            lerp(from, via, gone / first)
        } else {
            lerp(via, to, (gone - first) / second.max(1e-3))
        };
        let out = match end {
            WayEnd::Hang { ledge, .. } | WayEnd::Stand { ledge } => place.ledges.get(ledge).map(|ledge| ledge.out),
        };
        if let Some(out) = out {
            self.face(-out, 0.3);
        }
        if step < steps {
            self.mode = Mode::Way { from, via, to, step, steps, end };
            return;
        }
        match end {
            WayEnd::Hang { ledge, along } => {
                self.mode = Mode::Hang { ledge, along, round: 0.0 };
                // Down from the top of a bar to under it.
                self.take_bar(place, moves, ledge, Vec2::ZERO);
            }
            WayEnd::Stand { .. } => {
                // On up and running, for one who holds on.
                self.vel = (want.go * (moves.run_speed * moves.climb_speed)).at_height(0.0);
                self.mode = Mode::Ground;
                self.off_ground = 0;
            }
        }
    }

    fn hang(&mut self, place: Place<'_>, moves: &Moves, want: Want, pressed_drop: bool, did: &mut Vec<Did>) {
        let Mode::Hang { ledge, along, round } = self.mode else {
            return;
        };
        let Some((p, out)) = hold(place.ledges, ledge, along, round) else {
            // A ledge of another city, from an old save say.
            self.mode = Mode::Air;
            return;
        };
        let right = -out.perpendicular();
        let (into, side) = (-want.go.dot(out), want.go.dot(right));
        self.face(-out, 0.3);
        if pressed_drop {
            self.let_go(moves);
            self.below = Some(p.z - 1.0);
            did.push(Did::Dropped);
            return;
        }
        self.pushed = if into > 0.7 { self.pushed + 1 } else { 0 };
        if self.jump_kept > 0 {
            self.jump_kept = 0;
            if into < -LEANS {
                self.let_go(moves);
                self.vel = (out * moves.leap_back).at_height(rise(moves.leap_height, moves.gravity));
                self.heading = out.angle();
                did.push(Did::Leapt);
            } else if side.abs() > 0.7 {
                self.let_go(moves);
                self.vel = (right * (moves.leap_side * side.signum())).at_height(rise(moves.leap_height, moves.gravity));
                self.wall = Some(-out);
                did.push(Did::Leapt);
            } else if round == 0.0 && self.climb(place, moves, ledge, along) {
                did.push(Did::Climbed { ledge });
            } else {
                self.let_go(moves);
                self.vel = vec3(0.0, 0.0, rise(moves.hop_height, moves.gravity));
                self.wall = Some(-out);
                did.push(Did::Hopped);
            }
            return;
        }
        if moves.push_steps > 0 && self.pushed >= moves.push_steps && round == 0.0 {
            self.pushed = 0;
            if self.climb(place, moves, ledge, along) {
                did.push(Did::Climbed { ledge });
                return;
            }
        }
        if side.abs() > LEANS {
            let by = moves.along_speed * DT * side.clamp(-1.0, 1.0);
            let next = shift(place.ledges, ledge, along, round, by);
            if let Some((p, out)) = hold(place.ledges, next.0, next.1, next.2) {
                let feet = RUNNER.feet(p, out);
                if place.solids.fits(&RUNNER.body, feet) {
                    self.mode = Mode::Hang { ledge: next.0, along: next.1, round: next.2 };
                    self.stride = wrapped(self.stride + by.abs() * 0.8);
                    self.pos = feet;
                }
            }
        }
    }

    pub(crate) fn let_go(&mut self, moves: &Moves) {
        self.mode = Mode::Air;
        self.vel = Vec3::ZERO;
        self.pushed = 0;
        self.off_ground = moves.jump_late + 1;
    }
}

/// `along` kept where two hands have a hold: off an end that goes on to nothing.
fn within(ledge: &Ledge, along: f32) -> f32 {
    let (low, high) = limits(ledge);
    if low > high { ledge.length * 0.5 } else { along.clamp(low, high) }
}

fn limits(ledge: &Ledge) -> (f32, f32) {
    let margin = |end: End| ledge.link(end).map_or(HAND, |link| link.trim);
    (margin(End::A), ledge.length - margin(End::B))
}

/// Where hands are after going `by` units to the right, or to the left for less
/// than 0, over as many ledges and corners as that takes.
pub fn shift(ledges: &Ledges, ledge: u32, along: f32, round: f32, by: f32) -> (u32, f32, f32) {
    let (mut id, mut along, mut round, mut left) = (ledge, along, round, by);
    for _ in 0..16 {
        let Some(one) = ledges.get(id) else {
            break;
        };
        if round != 0.0 {
            // On a corner: the body goes round it at the same speed.
            let end = if round > 0.0 { End::B } else { End::A };
            let Some((link, two)) = one.link(end).and_then(|link| Some((link, ledges.get(link.to)?))) else {
                break;
            };
            let to = if end == End::B { two.a } else { two.b };
            let length = ((one.end(end) - to).length() + RUNNER.out * (one.out - two.out).length()).max(0.01);
            let goes = round.signum();
            let next = round.abs() + left * goes / length;
            if next >= 1.0 {
                left = (next - 1.0) * length * goes;
                (id, round) = (link.to, 0.0);
                along = if end == End::B { 0.0 } else { two.length };
                // The very end is the corner's again for the other way only.
            } else if next <= 0.0 {
                left = next * length * goes;
                round = 0.0;
                along = if end == End::B { one.length } else { 0.0 };
            } else {
                round = next * goes;
                left = 0.0;
            }
            if left == 0.0 {
                break;
            }
            continue;
        }
        let (low, high) = limits(one);
        let next = along + left;
        let (end, limit) = if left > 0.0 { (End::B, high) } else { (End::A, low) };
        let over = if left > 0.0 { next - limit } else { limit - next };
        if over <= 0.0 {
            along = next;
            break;
        }
        let Some((link, two)) = one.link(end).and_then(|link| Some((link, ledges.get(link.to)?))) else {
            // The end of it, unless the hands were past there already.
            along = if left > 0.0 { along.max(limit) } else { along.min(limit) };
            break;
        };
        left = over * left.signum();
        if link.kind == LinkKind::Inner {
            // The body is in the same place on both: only the wall it faces is
            // another.
            along = if end == End::B { link.trim } else { two.length - link.trim };
            id = link.to;
        } else {
            along = limit;
            round = left.signum() * 1e-6;
        }
    }
    (id, along, round)
}
