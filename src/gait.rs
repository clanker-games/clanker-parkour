//! How a runner's body gets from one pose to the next: steps that go as far as the
//! ground does, feet that stay where they are put down, weight that gives in a landing,
//! and every change of move taken over a few steps. It is what is seen and nothing else:
//! no move reads it, so it is beside the [`Runner`] in the state and not in it.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::geom::{cross, unit};
use crate::pose::{self, FOOT, Frame, Pose, Style, ease};
use crate::runner::{Mode, Place, RUNNER, Runner, wrapped};

/// How far a body turns in a step to face where the runner does, in radians.
const TURN: f32 = 0.35;
/// How quickly what a foot is off its place goes, a step.
const SETTLE: f32 = 0.8;
/// How far off its place a foot of one who stands is before it takes a step there.
const LOOSE: f32 = 1.3;
/// And how far a foot that is down is let get from where its step would have it.
const TORN: f32 = 4.0;
/// How far ahead and behind the ground is felt for, to know stairs and slopes: as long as a step
/// of the stairs is, so that they are as steep from anywhere on them.
const FEELS: f32 = 4.6;
/// How quickly a body takes to stairs, a step.
const TAKES: f32 = 0.25;

/// Which move it is, as far as a change of it goes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Kind {
    #[default]
    Ground,
    Air,
    Hang,
    Way,
    Vault,
    Wall,
    Swing,
    Slide,
    Roll,
    Down,
    Rise,
    Dive,
    Crawl,
    Under,
    /// In the air, and past saving.
    Lost,
}

impl Kind {
    fn of(runner: &Runner) -> Kind {
        match runner.mode {
            _ if runner.lost => Kind::Lost,
            Mode::Ground => Kind::Ground,
            Mode::Air => Kind::Air,
            Mode::Hang { .. } => Kind::Hang,
            Mode::Way { .. } => Kind::Way,
            Mode::Vault { .. } => Kind::Vault,
            Mode::Wall { .. } => Kind::Wall,
            Mode::Swing { .. } => Kind::Swing,
            Mode::Slide { .. } => Kind::Slide,
            Mode::Roll { .. } => Kind::Roll,
            Mode::Down { .. } => Kind::Down,
            Mode::Rise { .. } => Kind::Rise,
            Mode::Dive { .. } => Kind::Dive,
            Mode::Crawl { .. } => Kind::Crawl,
            Mode::Under { .. } => Kind::Under,
        }
    }

    /// The steps a body takes to come into it `from` another.
    fn blend(self, from: Kind) -> f32 {
        match self {
            // Laid out flat, there is the furthest to go.
            Kind::Roll if from == Kind::Dive => 9.0,
            // Flat as it comes down, and flat a while as it lies there.
            Kind::Down if from == Kind::Lost => 12.0,
            // There is little left of such a fall to show it in.
            Kind::Lost => 5.0,
            Kind::Vault | Kind::Hang | Kind::Roll | Kind::Down => 5.0,
            Kind::Way | Kind::Wall | Kind::Under => 6.0,
            Kind::Ground | Kind::Air | Kind::Slide | Kind::Dive | Kind::Crawl => 8.0,
            Kind::Swing => 9.0,
            Kind::Rise => 10.0,
        }
    }
}

/// How a body is held now, and what it takes to go on from there.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Gait {
    /// How it runs, which whoever has it sets before a step.
    #[serde(default)]
    pub style: Style,
    /// The way the body faces: the runner's own, or on its way there.
    pub facing: f32,
    /// How fast it goes over the ground, a little smoothed, and how far through a cycle
    /// of two steps it is, from 0 to 1: the left foot comes down at 0.
    pub speed: f32,
    pub phase: f32,
    /// The lean of one who gathers speed or stops, and of one who turns, in radians.
    pub drive: f32,
    pub bank: f32,
    /// Seconds, for breath.
    pub time: f32,
    /// Steps since the move began.
    pub since: u32,
    kind: Kind,
    /// Where it was drawn from.
    at: Vec3,
    /// How it is held, in the level frame of `facing`.
    pub shown: Pose,
    /// What is left of the pose it came from, and how much, from 1 to 0.
    from: Option<Pose>,
    left: f32,
    /// The steps that takes.
    over: f32,
    /// How deep the hips are for a landing, and how fast they go down.
    dip: f32,
    dipping: f32,
    /// The speed down of the last step in the air.
    fell: f32,
    /// Where the ball of each foot is on the ground, in the scene, while it is down.
    down: [Option<Vec3>; 2],
    /// How far off its place each foot is that is not, and how far that was at first.
    off: [Vec3; 2],
    off_first: [f32; 2],
    /// Whether it is on its way to the ground.
    coming: [bool; 2],
    /// How steeply what it runs on goes up ahead, less than 0 for down, and how far over where the
    /// runner is shown that has the body.
    #[serde(default)]
    climb: f32,
    #[serde(default)]
    up: f32,
}

/// Keeps a body that goes limp over the ground on its way there: head and hips, and then hands
/// and feet.
fn lies_over(pose: &mut Pose, place: Place<'_>, frame: &Frame) {
    const THICK: f32 = 1.5;
    let short = |p: Vec3| {
        let at = frame.place(p);
        let floor = place.solids.floor(at + vec3(0.0, 0.0, 6.0), 6.0 + THICK);
        floor.map_or(0.0, |floor| (floor.at.z + THICK - at.z).max(0.0))
    };
    pose.hips.z += short(pose.hips);
    pose.neck.z += short(pose.neck).max(short(pose.neck + pose.crown * 2.0));
    crate::pose_dive::stays_over(pose, place, frame, 6.0);
}

/// Where a knee points that pointed `from` and is to point `to`: it goes round the leg, and no
/// further than it can in a step, where half way between two opposite ways is none.
fn round_the_leg(from: Vec3, to: Vec3, leg: Vec3) -> Vec3 {
    const MOST: f32 = 0.55;
    let leg = unit(leg);
    let square = |way: Vec3| way - leg * way.dot(leg);
    let (from, to) = (square(from), square(to));
    if from.length() < 0.05 || to.length() < 0.05 {
        return if to.length() < 0.05 { from } else { to };
    }
    let (from, to) = (unit(from), unit(to));
    let aside = cross(leg, from);
    let turn = vec2(to.dot(from), to.dot(aside)).angle();
    let (sin, cos) = trig::sin_cos(turn.clamp(-MOST, MOST));
    from * cos + aside * sin
}

impl Gait {
    pub fn new(runner: &Runner, place: Place<'_>) -> Gait {
        let shown = pose::standing(0.0);
        let mut gait = Gait {
            style: Style::default(),
            facing: runner.heading,
            speed: 0.0,
            phase: 0.12,
            drive: 0.0,
            bank: 0.0,
            time: 0.0,
            since: 0,
            kind: Kind::of(runner),
            at: runner.shown(),
            shown,
            from: None,
            left: 0.0,
            over: 8.0,
            dip: 0.0,
            dipping: 0.0,
            fell: 0.0,
            down: [None; 2],
            off: [Vec3::ZERO; 2],
            off_first: [0.0; 2],
            coming: [false; 2],
            climb: 0.0,
            up: 0.0,
        };
        gait.shown = pose::target(runner, place, &gait, &gait.frame(runner)).0.fine();
        gait
    }

    /// The level frame a runner is drawn in.
    pub fn frame(&self, runner: &Runner) -> Frame {
        Frame::level(runner.shown(), self.facing)
    }

    /// The leg that goes first in the air: not the one it pushed off with.
    pub fn lead(&self) -> usize {
        usize::from(self.phase < 0.5)
    }

    /// Whether a foot, the left one 0, is on the ground and stays where it is.
    pub fn stands_on(&self, side: usize) -> bool {
        self.down[side].is_some()
    }

    /// Which foot came down last, the left one 0.
    pub fn foot(&self) -> usize {
        usize::from(self.phase >= 0.5)
    }

    /// Whether the feet take steps, fast enough to be heard.
    pub fn runs(&self) -> bool {
        self.speed > 8.0 && matches!(self.kind, Kind::Ground | Kind::Wall)
    }

    /// Goes on by a step, after the runner has.
    pub fn step(&mut self, runner: &Runner, place: Place<'_>) {
        let before = self.frame(runner);
        let was = Frame { at: self.at, ..before };
        self.at = runner.shown();
        let were = [0, 1].map(|side| was.place(self.shown.ankles[side] + self.shown.feet[side] * FOOT));
        let kind = Kind::of(runner);
        let turned = wrapped(runner.heading - self.facing);
        self.facing = wrapped(self.facing + turned.clamp(-TURN, TURN));
        self.time = (self.time + DT) % 3600.0;
        self.moves(runner, turned.clamp(-TURN, TURN));
        let changed = kind != self.kind;
        if changed {
            self.changes(runner, kind);
        } else {
            self.since = self.since.saturating_add(1);
        }

        let frame = self.frame(runner);
        // What was shown, as the body now faces.
        let shown = self.shown.seen_from(&before, &frame);
        let (mut pose, down) = pose::target(runner, place, self, &frame);
        self.dips(&mut pose);
        self.climbs(&mut pose, runner, place);
        let level = |frame: Frame| Frame { at: Vec3::ZERO, ..frame };
        let from = if changed {
            self.left = 1.0;
            Some(shown.with(&pose, |a, b| a - b))
        } else {
            self.from.map(|from| from.seen_from(&level(before), &level(frame)))
        };
        self.left = (self.left - 1.0 / self.over).max(0.0);
        self.from = from.filter(|_| self.left > 0.0).map(|from| from.fine());
        if let Some(from) = &self.from {
            let share = ease(0.0, 1.0, self.left);
            pose = pose.with(from, |a, b| a + b * share);
            if matches!(self.kind, Kind::Down | Kind::Rise) {
                lies_over(&mut pose, place, &frame);
                for side in 0..2 {
                    pose.knees[side] = round_the_leg(shown.knees[side], pose.knees[side], pose.ankles[side] - pose.hips);
                }
            }
        }
        // Where the runner stands, and not where it is shown, which is behind on stairs.
        let ground = if self.kind == Kind::Ground { runner.pos.z } else { frame.at.z };
        self.feet(&mut pose, down, &frame, (place, ground), were);
        self.shown = pose.fine();
    }

    /// Speed, the lean that goes with a change of it, and the way through a step.
    fn moves(&mut self, runner: &Runner, turned: f32) {
        let speed = match runner.mode {
            Mode::Wall { side: 0.0, .. } => runner.vel.z.max(0.0),
            Mode::Wall { .. } => runner.vel.length(),
            _ => runner.vel.ground().length(),
        };
        let was = self.speed;
        // One who runs into a wall is stopped at once, and seen to stop in a few steps.
        self.speed = if runner.mode == Mode::Ground { was + (speed - was).clamp(-7.5, 7.5) } else { speed };
        if runner.mode == Mode::Ground {
            let gains = ((self.speed - was) / DT).clamp(-300.0, 300.0) * 0.0011;
            self.drive += (gains - self.drive) * 0.22;
            let leans = (turned / DT * speed * 0.0011).clamp(-0.3, 0.3);
            self.bank += (leans - self.bank) * 0.15;
            if self.speed < 0.5 {
                // The next run begins off the left foot, with the right on its way.
                self.phase = 0.12;
            }
        } else {
            self.drive *= 0.85;
            self.bank *= 0.85;
        }
        let gone = match runner.mode {
            Mode::Ground => self.speed * DT / pose::stride(self.speed),
            // Shorter steps on a wall.
            Mode::Wall { side, .. } => speed * DT / if side == 0.0 { 9.0 } else { pose::stride(speed) * 0.85 },
            _ => 0.0,
        };
        self.phase = (self.phase + gone).rem_euclid(1.0);
        if runner.mode == Mode::Air {
            self.fell = (-runner.vel.z).max(0.0);
        }
    }

    /// Another move has begun.
    fn changes(&mut self, runner: &Runner, kind: Kind) {
        let landed = kind == Kind::Ground && matches!(self.kind, Kind::Air | Kind::Vault | Kind::Lost);
        if landed {
            if self.speed > 8.0 {
                // The leg that went first comes down first.
                self.phase = if self.lead() == 0 { 0.02 } else { 0.52 };
            }
            if self.kind != Kind::Vault {
                self.dipping += (self.fell * 0.75).min(105.0);
            }
        }
        if kind == Kind::Wall && matches!(runner.mode, Mode::Wall { .. }) {
            self.phase = if self.lead() == 0 { 0.98 } else { 0.48 };
        }
        self.fell = 0.0;
        self.over = kind.blend(self.kind);
        self.kind = kind;
        self.since = 0;
    }

    /// Hips go down in a landing and come up again, and the back and arms with them.
    fn dips(&mut self, pose: &mut Pose) {
        const STIFF: f32 = 15.0;
        self.dipping -= (STIFF * STIFF * self.dip + 1.7 * STIFF * self.dipping) * DT;
        self.dip = (self.dip + self.dipping * DT).clamp(-0.4, 3.4);
        if self.dip.abs() < 0.01 && self.dipping.abs() < 0.1 {
            (self.dip, self.dipping) = (0.0, 0.0);
            return;
        }
        if self.kind != Kind::Ground {
            return;
        }
        let deep = self.dip;
        let bow = vec3(deep * 0.55, 0.0, -deep * 1.12);
        pose.hips = pose.hips + vec3(-deep * 0.35, 0.0, -deep);
        pose.neck = pose.neck + bow;
        for (side, hand) in pose.hands.iter_mut().enumerate() {
            let sign = if side == 0 { -1.0 } else { 1.0 };
            *hand = *hand + vec3(deep * 0.3, sign * deep * 0.35, -deep * 0.8);
        }
    }

    /// On stairs and slopes the body goes up as one line over all the steps, and each foot over the
    /// edge of the next: a runner goes up a whole step at once, and is shown to a little after.
    fn climbs(&mut self, pose: &mut Pose, runner: &Runner, place: Place<'_>) {
        let ahead = Vec2::from_angle(self.facing);
        let most = RUNNER.body.lift;
        let floor = |along: f32| {
            let from = (runner.pos.ground() + ahead * along).at_height(runner.pos.z + most);
            place.solids.floor(from, most * 2.0).map_or(runner.pos.z, |hit| hit.at.z)
        };
        let (mut climb, mut up) = (0.0, 0.0);
        if self.kind == Kind::Ground {
            let moves = ease(3.0, 15.0, self.speed);
            climb = (floor(FEELS) - floor(-FEELS)) / (FEELS * 2.0) * moves;
            if climb != 0.0 {
                // The middle of the steps round it.
                let all: f32 = (-2..=2).map(|k| floor(k as f32 * FEELS / 5.0)).sum();
                up = (all / 5.0 - runner.shown().z) * ease(0.15, 0.4, climb.abs());
            }
        }
        self.climb += (climb - self.climb) * TAKES;
        self.up += (up - self.up) * TAKES;
        if self.climb.abs() < 0.005 && self.up.abs() < 0.01 {
            (self.climb, self.up) = (0.0, 0.0);
            return;
        }
        let steep = self.climb;
        // Into the hill, and a little lower the steeper it is.
        let up = vec3(steep * 1.2, 0.0, self.up - steep.abs() * 0.8);
        pose.hips = pose.hips + up;
        pose.neck = pose.neck + up + vec3(steep.max(0.0) * 1.6, 0.0, -steep.max(0.0) * 0.4);
        for side in 0..2 {
            pose.hands[side] = pose.hands[side] + up + vec3(steep.max(0.0) * 1.2, 0.0, 0.0);
            let along = pose.ankles[side].x + pose.feet[side].x * FOOT;
            // The edge of the next step is what it goes over, and so no higher than that over it.
            let high = (pose.ankles[side].z - 1.0).max(0.0) * steep.abs().min(0.6);
            pose.ankles[side].z += self.up + steep * along + steep.abs() * FEELS * 0.5 - high;
            if steep < 0.0 {
                // Down hill the heel behind comes up to the hips, and past them its knee would turn over:
                // it is as much further on as it is lower, and so clear of the step behind.
                let over = (pose.ankles[side].z - (pose.hips.z - 2.5)).max(0.0);
                pose.ankles[side] = pose.ankles[side] + vec3(over, 0.0, -over);
            }
        }
    }

    /// Keeps the feet that are down where they came down, and lets the others go there.
    /// `were` is where the ball of each was a step ago.
    fn feet(&mut self, pose: &mut Pose, down: [bool; 2], frame: &Frame, (place, ground): (Place<'_>, f32), were: [Vec3; 2]) {
        let stands = down[0] && down[1];
        for side in 0..2 {
            let toe = pose.feet[side] * FOOT;
            let ball = frame.place(pose.ankles[side] + toe);
            if !down[side] {
                if let Some(at) = self.down[side].take() {
                    self.lift(side, at - ball);
                }
                self.off[side] = self.off[side] * SETTLE;
                pose.ankles[side] = pose.ankles[side] + frame.way_in(self.off[side]);
                self.coming[side] = false;
                continue;
            }
            if let Some(at) = self.down[side] {
                let apart = (at - ball).ground().length();
                if !(stands && apart > LOOSE && self.down[1 - side].is_some() || apart > TORN) {
                    pose.ankles[side] = frame.place_in(at) - toe;
                    continue;
                }
                self.down[side] = None;
                self.coming[side] = false;
            }
            // On its way to the ground under where it should be: at once if it is there
            // already, and else in a few steps, up and over.
            let floor = place.solids.floor(ball.ground().at_height(ground + 3.0), 6.0);
            let goal = floor.map_or(ball.ground().at_height(ground), |hit| hit.at);
            if !self.coming[side] {
                self.coming[side] = true;
                self.lift(side, were[side] - goal);
            }
            self.off[side] = self.off[side] * if stands { SETTLE } else { 0.6 };
            let left = self.off[side].length();
            if left < 0.35 {
                self.down[side] = Some(goal + self.off[side].ground().at_height(0.0));
                self.off[side] = Vec3::ZERO;
            }
            let share = (left / self.off_first[side].max(0.1)).min(1.0);
            let high = if stands && self.off_first[side] > 0.8 { 4.0 * share * (1.0 - share) } else { 0.0 };
            let at = self.down[side].unwrap_or(goal + self.off[side] + vec3(0.0, 0.0, high));
            pose.ankles[side] = frame.place_in(at) - toe;
        }
    }

    fn lift(&mut self, side: usize, off: Vec3) {
        self.off[side] = off;
        self.off_first[side] = off.length();
    }
}
