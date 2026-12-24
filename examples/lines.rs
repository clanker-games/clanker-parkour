//! How often each line is made, at a full run, at an easy one and at a sprint:
//! `cargo run -q --release --example lines`, with how far a jump, a wall, a bar and a
//! vault get one, or `-- named [AREA ...]` for what the areas name alone.

use engine::prelude::*;
use parkour::Tuning;
use parkour::areas::{Area, By, HARD, Level, Trick};
use parkour::runner::Moves;
use parkour::town::{Form, Part, Town, paint, town};

#[path = "../tests/explore/mod.rs"]
#[allow(dead_code)]
mod explore;

fn main() {
    let named = std::env::args().any(|arg| arg == "named");
    // Those who explore hold sprint, so one who is only to run has a sprint no faster.
    let sprint = Tuning::default().moves;
    let run = |part: f32| {
        let speed = sprint.run_speed * part;
        Moves { run_speed: speed, sprint_speed: speed, ..sprint.clone() }
    };
    let (moves, most, slow) = (run(1.0), run(parkour::areas::HARD), run(parkour::areas::EASY));
    // How far a run goes at all, from box to box, by how much higher the far one is.
    for up in [-24.0, -12.0, 0.0, 8.0, 14.0].into_iter().filter(|_| !named) {
        let far = |moves: &Moves| {
            let mut far = 0.0;
            for wide in 10..100 {
                let gap = wide as f32;
                let block = |x: f32, top: f32| {
                    Part::new(Form::Block { size: vec3(80.0, 80.0, top) }, vec3(x, 0.0, top / 2.0), 0.0, paint::STONE, ("box", 0))
                };
                let town = Town::from_parts(vec![block(-40.0, 60.0), block(gap + 40.0, 60.0 + up)], Vec::new());
                if explore::share(&town, moves, vec3(if moves.sprint_speed > moves.run_speed { -40.0 } else { -14.0 }, 0.0, 60.0), vec3(gap + 14.0, 0.0, 60.0 + up), false) > 0.3 {
                    far = gap;
                }
            }
            far
        };
        println!("{up} up: a gap of {}, slowly {}, and at a sprint {}", far(&moves), far(&slow), far(&sprint));
    }
    // How far a run along a wall and a bar half way get one, from top to top.
    let block = |at: Vec3, size: Vec3| Part::new(Form::Block { size }, at, 0.0, paint::STONE, ("box", 0));
    for by in [By::Along, By::Swing, By::Off].into_iter().filter(|_| !named) {
        for up in [-10.0, 0.0, 8.0] {
            let far = |moves: &Moves| {
                let mut far = 0.0;
                for wide in 20..90 {
                    let gap = 2.0 * wide as f32;
                    let mut parts = vec![
                        block(vec3(-40.0, 0.0, 30.0), vec3(80.0, 60.0, 60.0)),
                        block(vec3(gap + 40.0, 0.0, 30.0 + up / 2.0), vec3(80.0, 60.0, 60.0 + up)),
                    ];
                    match by {
                        By::Along => parts.push(block(vec3(gap / 2.0, 30.0, 60.0), vec3(gap + 40.0, 40.0, 120.0))),
                        By::Swing => parts.push(block(vec3(gap / 2.0, 0.0, 81.3), vec3(1.4, 40.0, 1.4))),
                        _ => parts.push(block(vec3(-1.2, 0.0, 64.0), vec3(2.4, 60.0, 8.0))),
                    }
                    let town = Town::from_parts(parts, Vec::new());
                    let trick = Trick {
                        area: Area::Park, name: "", by, level: Level::Easy,
                        from: vec3(if moves.sprint_speed > moves.run_speed { -48.0 } else { -26.0 }, 4.0, 60.0), to: vec3(gap + 10.0, 4.0, 60.0 + up),
                    };
                    if explore::does(&town, moves, &trick) > 0.5 {
                        far = gap;
                    }
                }
                far
            };
            println!("{by:?}, {up} up: a gap of {}, a little slower {}, slowly {}, and at a sprint {}", far(&moves), far(&most), far(&slow), far(&sprint));
        }
    }
    // Each by itself, on as many cores as there are.
    let only: Vec<String> = std::env::args().skip(1).map(|arg| arg.to_lowercase()).filter(|arg| arg != "named").collect();
    let in_it = |area: Area| only.is_empty() || only.contains(&format!("{area:?}").to_lowercase());
    let at = |at: Vec3| format!("{:.0},{:.0},{:.0}", at.x, at.y, at.z);
    let least = most_of(&sprint, HARD);
    let (run, slow, sprint, least) = (&moves, &slow, &sprint, &least);
    let mut jobs: Vec<Box<dyn Fn() -> String + Sync>> = Vec::new();
    for line in town().lines.iter().filter(|line| in_it(line.area)) {
        jobs.push(Box::new(move || {
            let of = |moves| explore::share(town(), moves, line.from, line.to, false) * 100.0;
            let press = |moves, holds| explore::window(town(), moves, line.from, line.to, holds);
            format!(
                "{:?} {:?}, {}, {} to {}: slowly {:.0} of 100, at a run {:.0}, at most of a sprint {:.0}, at a sprint {:.0}. Steps to press in, slowly {}, at a run {}, at a sprint {}, and with jump held {} and {}",
                line.area, line.level, line.name, at(line.from), at(line.to), of(slow), of(run), of(least), of(sprint),
                press(slow, false), press(run, false), press(sprint, false), press(run, true), press(sprint, true),
            )
        }));
    }
    for trick in town().tricks.iter().filter(|trick| in_it(trick.area)) {
        jobs.push(Box::new(move || {
            let of = |moves| explore::does(town(), moves, trick) * 100.0;
            let jump = |moves| explore::window(town(), moves, trick.from, trick.to, false);
            format!(
                "{:?} {:?} {:?}, {}, {} to {}: slowly {:.0} of 100, at a run {:.0}, at most of a sprint {:.0}, at a sprint {:.0}. By a jump alone, steps to press in, at a run {}, at a sprint {}",
                trick.area, trick.level, trick.by, trick.name, at(trick.from), at(trick.to), of(slow), of(run), of(least), of(sprint), jump(run), jump(sprint),
            )
        }));
    }
    for flow in town().flows.iter().filter(|flow| in_it(flow.area)) {
        jobs.push(Box::new(move || {
            let of = |moves| {
                let flown = explore::flows::fly(town(), moves, flow);
                let presses: Vec<String> = (flown.windows.iter().zip(&flow.legs)).map(|(steps, (by, _))| format!("{by:?} {}", steps.map_or("-".into(), |steps| steps.to_string()))).collect();
                let end = flown.ended.map_or(format!("{:.1} s", flown.steps as f32 / 60.0), |(leg, from)| format!("ends at leg {leg}, {:?} from {}", flow.legs[leg].0, at(from)));
                format!("{end}, {} climbs, [{}]", flown.climbs, presses.join(", "))
            };
            format!("{:?} {:?}, flow, {}:\n    at a run {}\n    at a sprint {}", flow.area, flow.level, flow.name, of(run), of(sprint))
        }));
    }
    let next = std::sync::atomic::AtomicUsize::new(0);
    let said = std::sync::Mutex::new(vec![String::new(); jobs.len()]);
    std::thread::scope(|scope| {
        for _ in 0..std::thread::available_parallelism().map_or(1, |count| count.get()) {
            scope.spawn(|| {
                loop {
                    let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some(job) = jobs.get(k) else { return };
                    let text = job();
                    said.lock().expect("no one failed")[k] = text;
                }
            });
        }
    });
    for text in said.into_inner().expect("no one failed") {
        println!("{text}");
    }
}

/// The moves with a sprint of `part` of its full speed.
fn most_of(moves: &Moves, part: f32) -> Moves {
    let sprint_speed = moves.sprint_speed * part;
    Moves { sprint_speed, run_speed: moves.run_speed.min(sprint_speed), ..moves.clone() }
}
