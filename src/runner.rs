//! A runner: runs, jumps, catches a ledge, hangs, goes along it and round its
//! corners, climbs up, hops to the next one, and drops or leaps off.
//!
//! It is moved by a [`Want`], a way to go on the ground and two buttons, and knows
//! nothing of a camera, a mouse or a view, so it is the same seen from behind or
//! through its eyes. Runners do not know of one another: any number hang from one
//! ledge and none is in another's way.
//!
//! Nothing here is drawn from chance, and the same press in the same place does
//! the same thing. A choice between ledges goes to the least [`Moves`] score,
//! then to the lower number.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::geom::{Body, Solids, lerp};
use crate::ledge::{End, Hanger, Ledge, Ledges, LinkKind, stand_spot};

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
/// How many hops it tries before it is set down beside the crack.
const HOPS_OUT: u32 = 2;
/// How far from the end of a ledge that goes on to nothing the hands stop.
const HAND: f32 = 1.4;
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
    pub clamber_height: f32,
    pub climb_steps: u32,
    pub climb_speed: f32,
    pub push_steps: u32,
    pub along_speed: f32,
    pub hop_height: f32,
    pub leap_side: f32,
    pub leap_back: f32,
    pub leap_height: f32,
}

/// What a player wants of their runner in a step.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Want {
    /// The way to go, seen from above in the world, at most 1 long.
    pub go: Vec2,
    pub jump: bool,
    pub drop: bool,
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
    /// How many hops out of a crack it has made since it last stood or held on.
    #[serde(default)]
    pub hops_out: u32,
    /// How far through its strides it is, in radians, for the figure's limbs.
    pub stride: f32,
    pub held_jump: bool,
    pub held_drop: bool,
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
}

/// What stands still, and the ledges found on it.
#[derive(Clone, Copy)]
pub struct Place<'a> {
    pub solids: &'a Solids,
    pub ledges: &'a Ledges,
}

/// The speed up that rises `height` against `gravity`.
fn rise(height: f32, gravity: f32) -> f32 {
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
            stride: 0.0,
            held_jump: false,
            held_drop: false,
        }
    }

    /// The ledge it holds or is on its way to or over.
    pub fn ledge(&self) -> Option<u32> {
        match self.mode {
            Mode::Hang { ledge, .. } => Some(ledge),
            Mode::Way { end: WayEnd::Hang { ledge, .. } | WayEnd::Stand { ledge }, .. } => Some(ledge),
            Mode::Ground | Mode::Air => None,
        }
    }

    pub fn step(&mut self, place: Place<'_>, moves: &Moves, want: Want, did: &mut Vec<Did>) {
        let pressed_drop = want.drop && !self.held_drop;
        self.jump_kept = if want.jump && !self.held_jump {
            moves.jump_early.max(1)
        } else {
            self.jump_kept.saturating_sub(1)
        };
        (self.held_jump, self.held_drop) = (want.jump, want.drop);
        self.sunk *= 0.8;
        if self.sunk.abs() < 0.01 {
            self.sunk = 0.0;
        }
        match self.mode {
            Mode::Ground => self.run(place, moves, want, pressed_drop, did),
            Mode::Air => self.fly(place, moves, want, did),
            Mode::Hang { .. } => self.hang(place, moves, want, pressed_drop, did),
            Mode::Way { .. } => self.on_way(place, moves, want),
        }
    }

    fn face(&mut self, way: Vec2, most: f32) {
        if way.length() > 0.01 {
            let turn = wrapped(way.angle() - self.heading);
            self.heading = wrapped(self.heading + turn.clamp(-most, most));
        }
    }

    /// Where the ground is for feet at `feet`: under the body's middle, or else
    /// under a foot beside it.
    fn ground(place: Place<'_>, feet: Vec3, up: f32, down: f32) -> Option<f32> {
        let look = |aside: Vec2| {
            let at = (feet.ground() + aside).at_height(feet.z + up);
            Some(place.solids.floor(at, up + down)?.at.z)
        };
        // A step down beside a slope would put the body into it: stay up on a foot
        // until there is room.
        if let Some(z) = look(Vec2::ZERO)
            && (z >= feet.z - 0.5 || place.solids.fits(&RUNNER.body, feet.ground().at_height(z)))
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
    fn clear(&mut self, place: Place<'_>, level: bool) {
        for _ in 0..5 {
            let Some(push) = place.solids.push(&RUNNER.body, self.pos) else {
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

    fn run(&mut self, place: Place<'_>, moves: &Moves, want: Want, pressed_drop: bool, did: &mut Vec<Did>) {
        (self.below, self.wall) = (None, None);
        if pressed_drop && self.way_down(place, moves) {
            did.push(Did::Dropped);
            return;
        }
        let gain = if want.go == Vec2::ZERO { moves.run_stop } else { moves.run_gain };
        let level = toward(self.vel.ground(), want.go * moves.run_speed, gain * DT);
        self.vel = level.at_height(0.0);
        self.pos = self.pos + self.vel * DT;
        self.clear(place, true);
        self.stride = wrapped(self.stride + self.vel.ground().length() * DT * 0.26);
        self.face(self.vel.ground(), 0.25);
        let step = RUNNER.body.lift;
        match Self::ground(place, self.pos, step, step) {
            Some(z) => {
                self.sunk = (self.sunk + z - self.pos.z).clamp(-step, step);
                self.pos.z = z;
                self.off_ground = 0;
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
    fn jump(&mut self, moves: &Moves, did: &mut Vec<Did>) {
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
        if want.go != Vec2::ZERO {
            // Speed over the run's is kept: only the way changes.
            let now = self.vel.ground();
            let most = now.length().max(moves.run_speed);
            let level = toward(now, want.go * most, moves.air_gain * DT);
            self.vel = level.at_height(self.vel.z);
        }
        self.vel.z = (self.vel.z - moves.gravity * DT).max(-moves.fall_most);
        let before = self.pos.z;
        self.pos = self.pos + self.vel * DT;
        self.clear(place, false);
        self.face(self.wall.unwrap_or(want.go), 0.12);
        if self.vel.z <= 0.0 {
            let fell = (before - self.pos.z).max(0.0);
            // Feet that come down just short of a top are put on it.
            if let Some(z) = Self::ground(place, self.pos, RUNNER.body.lift, 0.0)
                && z <= before.max(self.pos.z + RUNNER.body.lift)
                && place.solids.fits(&RUNNER.body, self.pos.ground().at_height(z))
            {
                let speed = -self.vel.z;
                self.sunk = (z - self.pos.z - fell).clamp(0.0, RUNNER.body.lift);
                self.pos.z = z;
                self.vel.z = 0.0;
                self.mode = Mode::Ground;
                self.off_ground = 0;
                (self.caught_up, self.hops_out) = (0, 0);
                did.push(Did::Landed { speed });
                return;
            }
        }
        if !want.drop {
            self.catch(place, moves, want, did);
        }
        // A fall that is stopped by something that is no ground. In a crack a body
        // shakes a little up and down, so a step that falls takes back only half of
        // what one that does not has given.
        let stopped = self.mode == Mode::Air && self.vel.z <= 0.0 && before - self.pos.z < 0.02;
        self.caught_up = if stopped { self.caught_up + 2 } else { self.caught_up.saturating_sub(1) };
        if self.caught_up >= CAUGHT_UP {
            self.caught_up = 0;
            self.hop_out(place, moves);
        }
        if self.mode != Mode::Air {
            self.hops_out = 0;
        }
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
    fn catch(&mut self, place: Place<'_>, moves: &Moves, want: Want, did: &mut Vec<Did>) {
        // On the way up hands wait: the ledge comes nearer, and a jump that
        // clears it lands on top with its speed.
        if self.vel.z > moves.catch_rise {
            return;
        }
        let leaning = want.go.length() >= LEANS;
        let way = if leaning { want.go.normalized() } else { Vec2::from_angle(self.heading) };
        let mut best: Option<(f32, u32, f32)> = None;
        for id in place.ledges.near(self.pos.ground(), moves.catch_out + moves.catch_side) {
            let ledge = place.ledges.get(id).expect("near gives ledges");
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
            if front < 0.0 || front > moves.catch_out || side > moves.catch_side {
                continue;
            }
            let score = (over - RUNNER.reach).abs() + side * 2.0 + (front - RUNNER.out).abs() + (1.0 - facing) * 8.0;
            if best.is_some_and(|(least, _, _)| score >= least) || !self.sees(place, p, ledge.out) {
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
        let low = p.z - self.pos.z <= moves.clamber_height;
        if (low && leaning || !ledge.hang) && self.climb(place, moves, id, along) {
            did.push(Did::Climbed { ledge: id });
            return;
        }
        // Where the body has no room, a little to a side.
        for aside in [0.0, 1.5, -1.5, 3.0, -3.0] {
            let along = within(ledge, along + aside);
            let feet = RUNNER.feet(ledge.at(along), ledge.out);
            if place.solids.fits(&RUNNER.body, feet) {
                self.go(self.pos, lerp(self.pos, feet, 0.5), feet, moves.catch_steps, WayEnd::Hang { ledge: id, along });
                did.push(Did::Caught { ledge: id });
                return;
            }
        }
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
        self.vel = Vec3::ZERO;
        self.pushed = 0;
        self.wall = None;
    }

    /// Starts up over the ledge, if there is room to stand.
    fn climb(&mut self, place: Place<'_>, moves: &Moves, id: u32, along: f32) -> bool {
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
        for id in place.ledges.near(self.pos.ground(), 6.0) {
            let ledge = place.ledges.get(id).expect("near gives ledges");
            if !ledge.hang {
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
            WayEnd::Hang { ledge, along } => self.mode = Mode::Hang { ledge, along, round: 0.0 },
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

    fn let_go(&mut self, moves: &Moves) {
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
