//! How long a swing on a bar takes and how far letting go of it gets one: `cargo run -q
//! --release --example swings`, for a change to the numbers under "On a bar" in
//! `tuning.toml`.

use engine::prelude::*;
use parkour::geom::Solids;
use parkour::runner::{Did, Mode, Runner, Want};

#[path = "../tests/yard/mod.rs"]
mod yard;
use yard::{NORTH, SOUTH, Yard, go, jump, stands};

/// How high the bar's top is over the ground, and over which it is.
const HIGH: f32 = 24.0;

fn main() {
    let mut solids = Solids::new();
    solids.add_block(vec3(0.0, 0.0, -5.0), vec3(900.0, 900.0, 10.0), 0.0);
    solids.add_block(vec3(0.0, 0.0, HIGH - 0.7), vec3(60.0, 1.4, 1.4), 0.0);
    let yard = Yard::with(solids);
    let seconds = |steps: u32| steps as f32 / 60.0;

    // There and back, with the stick held the way it goes, and how soon it is as high as it gets.
    let mut runner = stands(Vec3::ZERO, NORTH);
    yard.hold(&mut runner, jump(Vec2::ZERO), 2);
    yard.hold(&mut runner, Want::default(), 400);
    let (mut most, mut built, mut passed, mut there) = (0.0f32, None, Vec::new(), 0.0f32);
    for step in 0..1800 {
        let (before, speed) = swing(&runner).expect("it hangs on");
        yard.step(&mut runner, go(if speed < 0.0 { SOUTH } else { NORTH }));
        let (angle, speed) = swing(&runner).expect("it hangs on");
        most = most.max(angle.abs());
        if most > 1.1 {
            built = built.or(Some(step));
        }
        if before < 0.0 && angle >= 0.0 {
            passed.push(step);
            there = there.max(speed);
        }
    }
    let last = passed.windows(2).last().map_or(0, |two| two[1] - two[0]);
    println!("there and back {:.2} s at its highest, {most:.2} radians; from hanging still to 1.1 in {:.1} s", seconds(last), built.map_or(f32::NAN, seconds));
    println!("the first pass and the next {:.2} s", passed.windows(2).next().map_or(f32::NAN, |two| seconds(two[1] - two[0])));

    // Caught at a run and at a sprint, and let go of at each angle on the way up.
    for (name, sprint) in [("run", false), ("sprint", true)] {
        let mut said = Vec::new();
        let mut best = 0.0f32;
        for out in [0.1, 0.3, 0.5, 0.7, 0.9, 1.1] {
            let mut far = Vec::new();
            for from in 18..30 {
                far.extend(flies(&yard, from as f32, sprint, out));
            }
            let count = far.len().max(1) as f32;
            let mean = |of: fn(&Flight) -> f32| far.iter().map(of).sum::<f32>() / count;
            best = best.max(mean(|flight| flight.far));
            said.push(format!("{out}: {:.2} s on the bar, {:.0} a second, {:.1} m", mean(|flight| flight.held), mean(|flight| flight.speed), mean(|flight| flight.far) / 8.0));
        }
        println!("at a {name}, from under the bar to where feet land on the level they jumped from, {:.1} m at best\n    {}", best / 8.0, said.join("\n    "));
    }
}

struct Flight {
    /// Seconds on the bar.
    held: f32,
    /// Units a second as it lets go.
    speed: f32,
    /// Units from the bar to where feet come down.
    far: f32,
}

fn swing(runner: &Runner) -> Option<(f32, f32)> {
    match runner.mode {
        Mode::Swing { angle, speed, .. } => Some((angle, speed)),
        _ => None,
    }
}

/// One who jumps at the bar `from` short of it and lets go `out` past it on the way up.
fn flies(yard: &Yard, from: f32, sprint: bool, out: f32) -> Option<Flight> {
    let want = |jump| Want { go: NORTH, jump, drop: false, sprint };
    let mut runner = stands(vec3(0.0, 120.0, 0.0), NORTH);
    while runner.pos.y > from {
        yard.step(&mut runner, want(false));
    }
    yard.step(&mut runner, want(true));
    let (mut held, mut speed) = (0, 0.0);
    for _ in 0..600 {
        let press = swing(&runner).is_some_and(|(angle, speed)| angle > out && speed > 0.0);
        held += u32::from(swing(&runner).is_some());
        if yard.step(&mut runner, want(press)).contains(&Did::Flew) {
            speed = runner.vel.length();
        }
        if runner.mode == Mode::Ground {
            return (speed > 0.0).then_some(Flight { held: held as f32 / 60.0, speed, far: -runner.pos.y });
        }
    }
    None
}
