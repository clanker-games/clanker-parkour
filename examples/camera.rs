//! How smoothly the view goes through a move, in numbers: `cargo run -q --release --example
//! camera` runs each move in a yard twice, with the eye fixed to the head as it was until
//! 2026-12-26 and by the camera numbers of `tuning.toml`, and says of each how far the eye goes
//! up and down, the most its speed changes in one step, which is what a jolt is, and how far it
//! is from the head. `-- NAME` writes the eye's height step by step.

use engine::prelude::*;
use parkour::Tuning;
use parkour::camera::{Eye, head};
use parkour::figure::Joints;
use parkour::gait::Gait;
use parkour::runner::{Mode, Place, Runner, Want};

#[path = "../tests/yard/mod.rs"]
mod yard;
use yard::Yard;

/// What is held from a place along the way, or from a step after the move began.
struct Go {
    name: &'static str,
    yard: Yard,
    from: Vec3,
    sprint: bool,
    /// Where jump is pressed, if it is, and for how long.
    jump: Option<(f32, u32)>,
    /// Steps on a bar before letting go.
    swings: Option<u32>,
    steps: u32,
}

fn all() -> Vec<Go> {
    let wall = |deep: f32, high: f32| Yard::of(&[(vec2(deep / 2.0, 0.0), vec3(deep, 200.0, high))]);
    let at = |name, yard| Go { name, yard, from: vec3(-60.0, 0.0, 0.0), sprint: false, jump: None, swings: None, steps: 130 };
    let mut list = vec![
        at("rail 5", wall(1.4, 5.0)),
        at("wall 7", wall(2.4, 7.0)),
        at("wall 9", wall(2.4, 9.0)),
        at("box 7", wall(10.0, 7.0)),
        Go { sprint: true, ..at("sprint, rail 5", wall(1.4, 5.0)) },
        Go { sprint: true, ..at("sprint, wall 9", wall(2.4, 9.0)) },
        Go { jump: Some((-10.0, 3)), ..at("pressed, wall 12", wall(2.4, 12.0)) },
        Go { sprint: true, jump: Some((-10.0, 3)), ..at("sprint, pressed, 12", wall(2.4, 12.0)) },
        Go { jump: Some((-1.0, 3)), ..at("jump off a wall 7", wall(2.4, 7.0)) },
        at("up on 6", wall(200.0, 6.0)),
        at("up on 9", wall(200.0, 9.0)),
        at("kerb 2", wall(200.0, 2.0)),
        Go { jump: Some((-20.0, 3)), ..at("jump", Yard::of(&[])) },
        Go { from: vec3(-60.0, 0.0, 24.0), ..at("drop of 24", Yard::of(&[(vec2(-50.0, 0.0), vec3(100.0, 200.0, 24.0))])) },
        Go { from: vec3(-60.0, 0.0, 48.0), ..at("drop of 48", Yard::of(&[(vec2(-50.0, 0.0), vec3(100.0, 200.0, 48.0))])) },
        Go { jump: Some((-14.0, 60)), ..at("wall up and climb", wall(200.0, 30.0)) },
    ];
    let bar = || {
        let mut solids = parkour::geom::Solids::new();
        solids.add_block(vec3(0.0, 0.0, -5.0), vec3(900.0, 900.0, 10.0), 0.0);
        solids.add_block(vec3(0.0, 0.0, 23.3), vec3(1.4, 60.0, 1.4), 0.0);
        Yard::with(solids)
    };
    list.push(Go { jump: Some((-24.0, 3)), swings: Some(400), steps: 260, ..at("bar, swinging on", bar()) });
    list.push(Go { jump: Some((-24.0, 3)), swings: Some(22), steps: 200, ..at("bar, let go", bar()) });
    list.push(Go { sprint: true, jump: Some((-24.0, 3)), swings: Some(20), steps: 200, ..at("sprint, bar, let go", bar()) });
    list
}

/// The runner, where the eye is and where the head of the figure is, step by step.
fn film(go: &Go, tuning: &Tuning) -> Vec<(Runner, Vec3, Vec3)> {
    let place = Place { solids: &go.yard.solids, ledges: &go.yard.ledges, wet: |_| false };
    let mut runner = Runner::new(go.from, 0.0);
    let mut gait = Gait::new(&runner, place);
    let (mut eye, mut pressed, mut on) = (None, 0, 0);
    let mut seen = Vec::new();
    for _ in 0..go.steps {
        let mut want = Want { go: yard::EAST, sprint: go.sprint, ..Want::default() };
        if let Some((from, long)) = go.jump
            && runner.pos.x >= from
            && pressed < long
        {
            (want.jump, pressed) = (true, pressed + 1);
        }
        if matches!(runner.mode, Mode::Swing { .. }) {
            on += 1;
            want.jump = go.swings == Some(on);
        }
        runner.step(place, &go.yard.moves, want, &mut Vec::new());
        gait.step(&runner, place);
        let now = Eye::step(eye, &runner, place, tuning);
        eye = Some(now);
        let joints = Joints::of(&gait.shown, &gait.frame(&runner));
        seen.push((runner.clone(), now.at, joints.neck + joints.crown * 1.6));
    }
    seen
}

fn main() {
    let now = Tuning::default();
    let was = Tuning { camera_vault: 1.0, camera_swing: 1.0, camera_ease: 0.0, ..now.clone() };
    if let Some(name) = std::env::args().nth(1) {
        let go = all().into_iter().find(|go| go.name == name).expect("a move of that name");
        let (was, now) = (film(&go, &was), film(&go, &now));
        println!("step  mode    feet x,z     eye was x,z    eye now x,z   figure's head x,z");
        for (step, ((runner, was, figure), (_, now, _))) in was.iter().zip(&now).enumerate() {
            let mode = format!("{:?}", runner.mode);
            let mode = mode.split([' ', '{']).next().unwrap_or("");
            println!("{step:4} {mode:7} {:6.1} {:5.1}  {:6.1} {:5.1}  {:6.1} {:5.1}  {:6.1} {:5.1}", runner.pos.x, runner.pos.z, was.x, was.z, now.x, now.z, figure.x, figure.z);
        }
        return;
    }
    println!("{:22} {:>13} {:>15} {:>15} {:>9}", "", "up and down", "jolt up/down", "jolt along", "furthest");
    println!("{:22} {:>6} {:>6} {:>7} {:>7} {:>7} {:>7} {:>9}", "units, 8 to a meter", "was", "now", "was", "now", "was", "now", "from head");
    for go in all() {
        // Not the start of the run.
        let of = |tuning: &Tuning| {
            let seen = film(&go, tuning);
            let eyes: Vec<Vec3> = seen.iter().map(|(_, eye, _)| *eye).collect();
            let goes: Vec<Vec3> = eyes.windows(2).map(|two| (two[1] - two[0]) * 60.0).collect();
            let jolts = goes.windows(2).skip(20).map(|two| two[1] - two[0]);
            let (up, along) = jolts.fold((0.0f32, 0.0f32), |(up, along), jolt| (up.max(jolt.z.abs()), along.max(jolt.ground().length())));
            let (low, high) = eyes.iter().fold((f32::MAX, f32::MIN), |(low, high), eye| (low.min(eye.z), high.max(eye.z)));
            let off = seen.iter().map(|(runner, eye, _)| (*eye - head(runner)).length()).fold(0.0, f32::max);
            (high - low, up, along, off)
        };
        let (was, now) = (of(&was), of(&now));
        println!("{:22} {:6.1} {:6.1} {:7.0} {:7.0} {:7.0} {:7.0} {:9.1}", go.name, was.0, now.0, was.1, now.1, was.2, now.2, now.3);
    }
}
