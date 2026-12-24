//! The training places, a function each, in the order of the computer's list: what stands
//! in them, the stages, and how the one who shows each goes about it.
//!
//! They are off in the sky, white floors with nothing under them, so a fall is over at
//! once. All go along x. What is gold is what the move is done on. What a gap or a height
//! has to be for each move is in the table of `src/areas/mod.rs` and in `docs/moves.md`, and
//! `tests/drills.rs` holds each stage to being done by its ghost, by one who is early or
//! late, and by no run and jump alone.

use engine::prelude::*;

use crate::build::Span;
use crate::drill::{COUNT, Setter, did};
use crate::runner::{Mode, Runner, Want};
use crate::town::paint;

pub const BUILD: [fn(&mut Setter); COUNT] =
    [run_and_jump, ledges, climbing, sprint, vaults, slides, wall_runs, swings, falls, dives, underbars, all_of_it];

/// How far a floor goes to each side.
const SIDE: f32 = 18.0;
const ALL: Span = (-SIDE, SIDE);

impl Setter<'_> {
    /// A floor from `x.0` to `x.1`, its top at `z`.
    fn floor(&mut self, x: Span, z: f32) {
        self.slab(x, ALL, z);
    }

    fn slab(&mut self, x: Span, y: Span, z: f32) {
        self.make.block(x, y, (z - 7.0, z), paint::WHITE);
        // A band round it under its edge, which is only seen.
        self.make.seen((x.0 - 0.3, x.1 + 0.3), (y.0 - 0.3, y.1 + 0.3), (z - 5.4, z - 2.6), paint::TEAL);
        self.make.seen((x.0 + 3.0, x.1 - 3.0), (y.0 + 3.0, y.1 - 3.0), (z - 12.0, z - 7.0), paint::SLATE);
    }

    /// Something across the whole way.
    fn across(&mut self, x: Span, z: Span, paint: Color) {
        self.make.block(x, ALL, z, paint);
    }

    /// A gate to slide under.
    fn gate(&mut self, x: Span, z: f32) {
        self.across(x, (z + 9.6, z + 13.6), paint::GOLD);
        self.across(x, (z + 13.6, z + 60.0), paint::BLUE);
        for side in [-1.0, 1.0] {
            self.make.block(x, both(side, SIDE, SIDE + 3.0), (z - 7.0, z + 60.0), paint::SLATE);
        }
    }

    /// A bar over the way at `x`, on posts that go down out of sight.
    fn bar(&mut self, x: f32, z: f32) {
        self.make.block((x - 0.7, x + 0.7), (-SIDE - 1.0, SIDE + 1.0), (z - 1.4, z), paint::GOLD);
        for side in [-1.0, 1.0] {
            self.make.block((x - 1.2, x + 1.2), both(side, SIDE + 1.0, SIDE + 3.4), (z - 70.0, z + 2.0), paint::SLATE);
        }
    }

    /// A wall over the whole way with a slot in it.
    fn slot(&mut self, x: f32, z: f32) {
        let (wide, x) = (13.0, (x - 1.5, x + 1.5));
        let (low, high) = (z + 10.0, z + 18.0);
        self.across(x, (z, low), paint::BLUE);
        self.across(x, (high, z + 60.0), paint::BLUE);
        for side in [-1.0, 1.0] {
            self.make.block(x, both(side, wide, SIDE), (low, high), paint::BLUE);
            self.make.seen((x.0 - 0.4, x.1 + 0.4), both(side, wide - 0.2, wide + 1.2), (low - 1.2, high + 1.2), paint::GOLD);
        }
        for z in [low - 1.2, high] {
            self.make.seen((x.0 - 0.4, x.1 + 0.4), (-wide, wide), (z + 0.1, z + 1.1), paint::GOLD);
        }
    }

    /// A bar over a low wall, to go under feet first, with no way over it.
    fn frame(&mut self, x: f32, z: f32) {
        self.across((x - 1.0, x + 1.0), (z, z + 7.0), paint::SLATE);
        self.across((x - 0.7, x + 0.7), (z + 14.6, z + 16.0), paint::GOLD);
        self.across((x - 1.0, x + 1.0), (z + 20.2, z + 60.0), paint::BLUE);
        for side in [-1.0, 1.0] {
            self.make.block((x - 1.2, x + 1.2), both(side, SIDE, SIDE + 2.4), (z - 7.0, z + 60.0), paint::SLATE);
        }
    }
}

/// From `a` to `b` off the middle, to one side.
fn both(side: f32, a: f32, b: f32) -> Span {
    if side > 0.0 { (a, b) } else { (-b, -a) }
}

const ON: Vec2 = vec2(1.0, 0.0);

fn on() -> Want {
    Want { go: ON, ..Want::default() }
}

fn sprints() -> Want {
    Want { sprint: true, ..on() }
}

/// On, with jump pressed for a few steps from `x` on.
fn jumps_at(runner: &Runner, x: f32) -> Want {
    Want { jump: (x..x + 8.0).contains(&runner.pos.x) && runner.mode == Mode::Ground, ..on() }
}

/// Drop, for one who falls and is `far` or less over the ground at `z`.
fn rolls(runner: &Runner, z: f32) -> bool {
    runner.vel.z < 0.0 && runner.pos.z - z < -runner.vel.z * 0.16
}

fn on_ground(runner: &Runner) -> bool {
    runner.mode == Mode::Ground
}

fn run_and_jump(s: &mut Setter) {
    s.floor((-34.0, 64.0), 0.0);
    s.stage(vec3(-14.0, 0.0, 0.0), ((38.0, 60.0), (-11.0, 11.0), 0.0), 0, |_, _| on());
    s.make.block((64.0, 126.0), (-3.0, 3.0), (-4.0, 0.0), paint::GOLD);
    s.floor((126.0, 166.0), 0.0);
    s.stage(vec3(46.0, 0.0, 0.0), ((130.0, 152.0), (-11.0, 11.0), 0.0), 0, |runner, _| Want { go: vec2(1.0, (runner.pos.y * -0.2).clamp(-1.0, 1.0)).normalized(), ..on() });
    s.floor((190.0, 260.0), 0.0);
    s.stage(vec3(140.0, 0.0, 0.0), ((194.0, 216.0), (-11.0, 11.0), 0.0), did::JUMP, |runner, _| jumps_at(runner, 160.0));
    s.floor((302.0, 420.0), 0.0);
    s.stage(vec3(204.0, 0.0, 0.0), ((306.0, 330.0), (-11.0, 11.0), 0.0), did::JUMP, |runner, _| jumps_at(runner, 255.0));
    for (k, x) in [350.0, 374.0, 398.0].into_iter().enumerate() {
        let high = 10.0 * (k + 1) as f32;
        s.across((x, x + if k == 2 { 40.0 } else { 24.0 }), (0.0, high), [paint::ORANGE, paint::GOLD, paint::ORANGE][k]);
    }
    s.stage(vec3(318.0, 0.0, 0.0), ((402.0, 434.0), (-11.0, 11.0), 30.0), 0, |runner, _| {
        let x = runner.pos.x;
        Want { jump: on_ground(runner) && [338.0, 365.0, 389.0].iter().any(|at| (*at..at + 7.0).contains(&x)), ..on() }
    });
}

fn ledges(s: &mut Setter) {
    s.floor((-34.0, 60.0), 0.0);
    s.across((60.0, 118.0), (-7.0, 22.0), paint::ORANGE);
    s.make.seen((59.6, 62.0), ALL, (20.4, 22.1), paint::GOLD);
    s.stage(vec3(4.0, 0.0, 0.0), ((70.0, 96.0), (-11.0, 11.0), 22.0), did::JUMP | did::LEDGE, |runner, step| match runner.mode {
        Mode::Hang { .. } => Want { jump: step % 40 == 0, ..on() },
        _ => jumps_at(runner, 48.0),
    });
    // Level with a jump's hands at the end of its way, and not with its feet.
    s.across((150.0, 236.0), (-7.0, 38.0), paint::ORANGE);
    s.make.seen((149.6, 152.0), ALL, (36.4, 38.1), paint::GOLD);
    s.stage(vec3(80.0, 0.0, 22.0), ((172.0, 202.0), (-11.0, 11.0), 38.0), did::JUMP, |runner, step| match runner.mode {
        Mode::Hang { .. } => Want { jump: step % 40 == 0, ..on() },
        _ => jumps_at(runner, 113.0),
    });
    s.floor((236.0, 300.0), 0.0);
    s.make.seen((234.0, 236.4), ALL, (36.4, 38.1), paint::GOLD);
    s.stage(vec3(190.0, 0.0, 38.0), ((242.0, 268.0), (-11.0, 11.0), 0.0), did::DROP, |runner, step| match runner.mode {
        // Down over the edge, and let go after a look.
        Mode::Hang { .. } => Want { drop: step % 90 == 0, ..Want::default() },
        Mode::Ground => Want { drop: runner.pos.z > 2.0 && runner.pos.x > 233.0, ..on() },
        _ => Want::default(),
    });
}

fn climbing(s: &mut Setter) {
    s.floor((-34.0, 60.0), 0.0);
    s.across((60.0, 112.0), (-7.0, 68.0), paint::BLUE);
    for z in [22.0, 33.0, 44.0, 55.0] {
        s.across((58.0, 60.0), (z - 1.6, z), paint::GOLD);
    }
    s.across((58.0, 60.0), (66.4, 68.0), paint::GOLD);
    s.stage(vec3(10.0, 0.0, 0.0), ((68.0, 90.0), (-11.0, 11.0), 68.0), did::HOP, |runner, step| match runner.mode {
        Mode::Hang { .. } => Want { jump: step % 24 == 0, ..on() },
        _ => jumps_at(runner, 47.0),
    });
    // A wall beside the gap, with an edge along it.
    let wall = (-SIDE - 14.0, -SIDE);
    s.make.block((74.0, 230.0), wall, (0.0, 124.0), paint::BLUE);
    s.make.block((84.0, 218.0), (-SIDE, -SIDE + 2.0), (86.4, 88.0), paint::GOLD);
    s.floor((186.0, 240.0), 68.0);
    s.stage(vec3(90.0, -4.0, 68.0), ((192.0, 218.0), (-11.0, 11.0), 68.0), did::LEDGE, |runner, step| match runner.mode {
        Mode::Hang { .. } if runner.pos.x < 194.0 => on(),
        Mode::Hang { .. } => Want { drop: step % 20 == 0, ..Want::default() },
        Mode::Ground if runner.pos.x > 180.0 => Want { go: vec2(0.6, 0.8), ..Want::default() },
        _ if runner.pos.x < 88.0 => on(),
        _ => Want { go: vec2(0.0, -1.0), jump: runner.pos.y < -9.0 && step % 20 < 4, ..Want::default() },
    });
    // A pillar with an edge round it.
    s.make.block((250.0, 280.0), (-13.0, 13.0), (0.0, 124.0), paint::BLUE);
    s.make.block((248.0, 282.0), (-15.0, 15.0), (86.4, 88.0), paint::GOLD);
    s.floor((280.0, 340.0), 68.0);
    s.stage(vec3(206.0, 0.0, 68.0), ((290.0, 320.0), (-11.0, 11.0), 68.0), did::LEDGE, |runner, step| match runner.mode {
        // To the right, whichever side of it one hangs from, and off once behind it.
        Mode::Hang { .. } => {
            let at = runner.pos;
            let go = if at.x < 246.0 && at.y < 17.0 {
                vec2(0.0, 1.0)
            } else if at.y > 16.0 && at.x < 284.0 {
                ON
            } else {
                vec2(0.0, -1.0)
            };
            Want { go, drop: at.x > 283.0 && at.y < 6.0 && step % 20 == 0, ..Want::default() }
        }
        _ if runner.pos.x > 281.0 => on(),
        _ => jumps_at(runner, 236.0),
    });
}

fn sprint(s: &mut Setter) {
    s.floor((-34.0, 236.0), 0.0);
    for x in [40.0, 70.0, 100.0] {
        s.make.seen((x, x + 12.0), (-3.0, 3.0), (-0.2, 0.2), paint::GOLD);
    }
    s.stage(vec3(-14.0, 0.0, 0.0), ((130.0, 160.0), (-11.0, 11.0), 0.0), did::SPRINT, |_, _| sprints());
    s.floor((300.0, 380.0), 0.0);
    s.stage(vec3(144.0, 0.0, 0.0), ((306.0, 334.0), (-11.0, 11.0), 0.0), did::SPRINT | did::JUMP, |runner, _| Want { jump: (231.0..240.0).contains(&runner.pos.x) && on_ground(runner), ..sprints() });
    s.floor((442.0, 490.0), 0.0);
    s.floor((550.0, 610.0), 0.0);
    s.stage(vec3(320.0, 0.0, 0.0), ((556.0, 590.0), (-11.0, 11.0), 0.0), did::SPRINT | did::JUMP, |runner, _| {
        let x = runner.pos.x;
        Want { jump: on_ground(runner) && ((375.0..384.0).contains(&x) || (485.0..494.0).contains(&x)), ..sprints() }
    });
}

fn vaults(s: &mut Setter) {
    s.floor((-34.0, 340.0), 0.0);
    for x in [40.0, 82.0, 124.0] {
        s.across((x, x + 3.0), (0.0, 8.0), paint::GOLD);
    }
    s.stage(vec3(-14.0, 0.0, 0.0), ((146.0, 172.0), (-11.0, 11.0), 0.0), did::VAULT, |_, _| on());
    s.across((206.0, 209.0), (0.0, 12.0), paint::GOLD);
    s.stage(vec3(158.0, 0.0, 0.0), ((232.0, 260.0), (-11.0, 11.0), 0.0), did::VAULT, |runner, _| Want { jump: (194.0..204.0).contains(&runner.pos.x), ..on() });
    s.across((334.0, 337.0), (0.0, 12.0), paint::GOLD);
    s.floor((388.0, 450.0), 0.0);
    s.stage(vec3(246.0, 0.0, 0.0), ((394.0, 424.0), (-11.0, 11.0), 0.0), did::VAULT | did::JUMP, |runner, _| {
        let late = matches!(runner.mode, Mode::Vault { .. }) && runner.pos.x > 334.0;
        Want { jump: late || on_ground(runner) && (322.0..330.0).contains(&runner.pos.x), ..on() }
    });
}

fn slides(s: &mut Setter) {
    s.floor((-34.0, 330.0), 0.0);
    s.gate((60.0, 68.0), 0.0);
    s.stage(vec3(-14.0, 0.0, 0.0), ((92.0, 118.0), (-11.0, 11.0), 0.0), did::SLIDE, |runner, _| Want { drop: (44.0..70.0).contains(&runner.pos.x), ..on() });
    s.gate((158.0, 164.0), 0.0);
    s.gate((180.0, 186.0), 0.0);
    s.stage(vec3(104.0, 0.0, 0.0), ((206.0, 232.0), (-11.0, 11.0), 0.0), did::SLIDE, |runner, _| Want { drop: (146.0..188.0).contains(&runner.pos.x), ..on() });
    s.gate((304.0, 312.0), 0.0);
    s.floor((368.0, 430.0), 0.0);
    s.stage(vec3(220.0, 0.0, 0.0), ((374.0, 404.0), (-11.0, 11.0), 0.0), did::SLIDE | did::JUMP, |runner, _| {
        let x = runner.pos.x;
        Want { drop: (292.0..324.0).contains(&x) && !matches!(runner.mode, Mode::Air), jump: (324.0..332.0).contains(&x), ..on() }
    });
}

fn wall_runs(s: &mut Setter) {
    s.floor((-34.0, 70.0), 0.0);
    s.across((70.0, 160.0), (-7.0, 33.0), paint::ORANGE);
    s.make.seen((69.6, 72.0), ALL, (31.4, 33.1), paint::GOLD);
    s.stage(vec3(6.0, 0.0, 0.0), ((78.0, 104.0), (-11.0, 11.0), 33.0), did::UP | did::LEDGE, |runner, step| match runner.mode {
        Mode::Hang { .. } => Want { jump: step % 30 == 0, ..on() },
        _ => Want { jump: runner.pos.x > 58.0, ..on() },
    });
    // Beside a gap that no run gets over.
    s.make.block((146.0, 240.0), (-SIDE - 8.0, -SIDE + 6.0), (10.0, 90.0), paint::GOLD);
    s.floor((222.0, 320.0), 33.0);
    s.stage(vec3(92.0, 2.0, 33.0), ((236.0, 270.0), (-11.0, 11.0), 33.0), did::ALONG, |runner, _| along_wall(runner, 154.0, 222.0));
    // The next floor is off to the right of where the wall goes.
    s.make.block((306.0, 420.0), (-SIDE - 8.0, -SIDE + 6.0), (10.0, 90.0), paint::GOLD);
    s.slab((366.0, 450.0), (4.0, 46.0), 33.0);
    s.stage(vec3(262.0, 2.0, 33.0), ((384.0, 420.0), (10.0, 40.0), 33.0), did::ALONG | did::KICK, |runner, _| match runner.mode {
        Mode::Wall { step, .. } => Want { jump: !(4..=24).contains(&step), ..on() },
        Mode::Air if runner.ran.is_some() => Want { go: vec2(0.7, 0.7), ..Want::default() },
        _ if runner.pos.x > 362.0 => on(),
        _ => along_wall(runner, 314.0, 400.0),
    });
}

/// Askew to the wall on the left from a little before `from`, jump held till `to`.
fn along_wall(runner: &Runner, from: f32, to: f32) -> Want {
    let x = runner.pos.x;
    let into = (from - 14.0..to).contains(&x);
    Want { go: if into { vec2(0.86, -0.5) } else { ON }, jump: (from..to).contains(&x), ..Want::default() }
}

/// On a bar: the way ahead, and off it as the body is out before it and goes up.
fn swings_on(runner: &Runner, out: f32) -> Want {
    match runner.mode {
        Mode::Swing { angle, speed, .. } => Want { jump: angle > out && speed > 0.0, ..on() },
        _ => on(),
    }
}

fn swings(s: &mut Setter) {
    s.floor((-34.0, 60.0), 0.0);
    s.bar(82.0, 23.0);
    s.floor((122.0, 220.0), 0.0);
    s.stage(vec3(-6.0, 0.0, 0.0), ((136.0, 164.0), (-11.0, 11.0), 0.0), did::SWING, |runner, _| match runner.mode {
        Mode::Ground => jumps_at(runner, 55.0),
        _ => swings_on(runner, 0.5),
    });
    s.bar(242.0, 23.0);
    s.bar(274.0, 23.0);
    s.floor((314.0, 400.0), 0.0);
    s.stage(vec3(150.0, 0.0, 0.0), ((338.0, 368.0), (-11.0, 11.0), 0.0), did::SWING, |runner, _| match runner.mode {
        Mode::Ground => jumps_at(runner, 215.0),
        _ => swings_on(runner, 0.7),
    });
}

fn falls(s: &mut Setter) {
    s.floor((-34.0, 40.0), 128.0);
    s.across((40.0, 130.0), (60.0, 80.0), paint::ORANGE);
    s.stage(vec3(-10.0, 0.0, 128.0), ((54.0, 112.0), (-11.0, 11.0), 80.0), 0, |_, _| on());
    s.across((130.0, 270.0), (-20.0, 0.0), paint::ORANGE);
    s.make.seen((160.0, 200.0), (-8.0, 8.0), (-0.2, 0.25), paint::GOLD);
    s.stage(vec3(76.0, 0.0, 80.0), ((186.0, 240.0), (-11.0, 11.0), 0.0), did::ROLL, |runner, _| Want { drop: rolls(runner, 0.0), ..on() });
    // One who runs off comes to the next with their feet under its top and their hands over it.
    s.across((315.0, 395.0), (-130.0, -36.0), paint::BLUE);
    s.make.seen((314.6, 317.0), ALL, (-37.6, -35.9), paint::GOLD);
    s.stage(vec3(206.0, 0.0, 0.0), ((324.0, 354.0), (-11.0, 11.0), -36.0), 0, |runner, step| match runner.mode {
        Mode::Hang { .. } => Want { jump: step % 40 == 0, ..on() },
        _ => on(),
    });
}

/// Jump before the wall at `x`, sprint anew in the air, and a roll out of it.
fn dives_at(runner: &Runner, x: f32) -> Want {
    let air = matches!(runner.mode, Mode::Air);
    Want {
        jump: on_ground(runner) && (x - 26.0..x - 16.0).contains(&runner.pos.x),
        sprint: air && runner.off_ground > 15,
        drop: matches!(runner.mode, Mode::Dive { .. }) && rolls(runner, 0.0),
        ..on()
    }
}

fn dives(s: &mut Setter) {
    s.floor((-34.0, 420.0), 0.0);
    s.slot(70.0, 0.0);
    s.stage(vec3(-10.0, 0.0, 0.0), ((116.0, 146.0), (-11.0, 11.0), 0.0), did::DIVE | did::ROLL, |runner, _| dives_at(runner, 70.0));
    s.slot(206.0, 0.0);
    s.slot(300.0, 0.0);
    s.stage(vec3(132.0, 0.0, 0.0), ((346.0, 380.0), (-11.0, 11.0), 0.0), did::DIVE | did::ROLL, |runner, _| {
        dives_at(runner, if runner.pos.x < 210.0 { 206.0 } else { 300.0 })
    });
}

fn unders_at(runner: &Runner, x: f32) -> Want {
    Want { jump: on_ground(runner) && (x - 17.0..x - 9.0).contains(&runner.pos.x), drop: matches!(runner.mode, Mode::Air) && runner.off_ground > 11, ..on() }
}

fn underbars(s: &mut Setter) {
    s.floor((-34.0, 330.0), 0.0);
    s.frame(60.0, 0.0);
    s.stage(vec3(-10.0, 0.0, 0.0), ((90.0, 118.0), (-11.0, 11.0), 0.0), did::UNDER, |runner, _| unders_at(runner, 60.0));
    s.frame(180.0, 0.0);
    s.frame(236.0, 0.0);
    s.stage(vec3(104.0, 0.0, 0.0), ((266.0, 300.0), (-11.0, 11.0), 0.0), did::UNDER, |runner, _| {
        unders_at(runner, if runner.pos.x < 180.0 { 180.0 } else { 236.0 })
    });
}

fn all_of_it(s: &mut Setter) {
    s.floor((-34.0, 110.0), 80.0);
    s.across((60.0, 63.0), (80.0, 88.0), paint::GOLD);
    s.floor((166.0, 330.0), 80.0);
    s.gate((240.0, 248.0), 80.0);
    s.stage(vec3(-10.0, 0.0, 80.0), ((272.0, 300.0), (-11.0, 11.0), 80.0), did::VAULT | did::JUMP | did::SLIDE, |runner, _| {
        let x = runner.pos.x;
        Want { jump: on_ground(runner) && (105.0..114.0).contains(&x), drop: (222.0..252.0).contains(&x), ..sprints() }
    });
    s.make.block((316.0, 412.0), (-SIDE - 8.0, -SIDE + 6.0), (57.0, 137.0), paint::GOLD);
    s.floor((394.0, 520.0), 80.0);
    s.stage(vec3(286.0, 2.0, 80.0), ((408.0, 440.0), (-11.0, 11.0), 80.0), did::ALONG, |runner, _| along_wall(runner, 324.0, 394.0));
    s.bar(542.0, 103.0);
    s.floor((582.0, 800.0), 80.0);
    s.slot(700.0, 80.0);
    s.stage(vec3(440.0, 0.0, 80.0), ((746.0, 776.0), (-11.0, 11.0), 80.0), did::SWING | did::DIVE | did::ROLL, |runner, _| match runner.mode {
        Mode::Ground if runner.pos.x < 530.0 => jumps_at(runner, 515.0),
        Mode::Swing { .. } => swings_on(runner, 0.5),
        _ if runner.pos.x < 660.0 => on(),
        _ => Want { drop: matches!(runner.mode, Mode::Dive { .. }) && rolls(runner, 80.0), ..dives_at(runner, 700.0) },
    });
    s.floor((800.0, 930.0), 0.0);
    s.make.seen((830.0, 860.0), (-8.0, 8.0), (-0.2, 0.25), paint::GOLD);
    s.stage(vec3(762.0, 0.0, 80.0), ((868.0, 902.0), (-11.0, 11.0), 0.0), did::ROLL, |runner, _| Want { drop: rolls(runner, 0.0), ..on() });
}
