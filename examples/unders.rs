//! How exact a press has to be for the way under a bar, `cargo run -q --release --example unders`:
//! at each bar with a place of its own in an area, from every jump that gets there, straight on and
//! at a slant, with the button tapped and held. With a part of a name, `-- bricks`, a row for each
//! jump as well: every letter is one step the press may come at, the first 12 before the jump, U
//! under the bar, W stopped by what is under it, H hands on it, O over it, . short of it.

use engine::prelude::*;
use parkour::Tuning;
use parkour::areas::{By, Trick};
use parkour::runner::{Did, Mode, RUNNER, Runner, Want};
use parkour::town::town;

/// The first press there is, counted from the jump, and the one after the last.
const PRESSES: std::ops::Range<i32> = -12..42;

struct Go {
    slant: f32,
    stick: f32,
    sprint: bool,
    /// How far from the bar the jump is.
    jump: f32,
    press: i32,
    long: i32,
}

/// What becomes of one who comes at the bar that is `far` on from `from`.
fn goes(from: Vec3, line: Vec2, far: f32, by: &Go) -> char {
    let (town, moves) = (town(), Tuning::default().moves);
    let way = Vec2::from_angle(line.angle() + by.slant);
    let start = from.ground() + line * far - way * far;
    let Some(floor) = town.solids.floor(start.at_height(from.z + 12.0), 30.0) else {
        return '?';
    };
    if !town.solids.fits(&RUNNER.body, floor.at) {
        return '?';
    }
    let mut runner = Runner::new(floor.at, way.angle());
    let (mut left, mut slow, mut stopped) = (None, 0, false);
    for step in 0..300_i32 {
        let gap = |runner: &Runner| far - (runner.pos.ground() - start).dot(way);
        // How long it is since the jump, less than none before it.
        let since = match left {
            Some(at) => step - at,
            None => -((gap(&runner) - by.jump) / (runner.vel.ground().length().max(20.0) * DT)).ceil() as i32,
        };
        if left.is_none() && since >= 0 {
            left = Some(step - since);
        }
        let want = Want {
            go: way * by.stick,
            jump: (0..4).contains(&since),
            drop: (by.press..by.press + by.long).contains(&since),
            sprint: by.sprint,
        };
        let mut did = Vec::new();
        runner.step(town.place(), &moves, want, &mut did);
        for did in &did {
            match did {
                Did::WentUnder => return 'U',
                Did::Caught { .. } | Did::Swung { .. } | Did::Climbed { .. } => return if stopped { 'W' } else { 'H' },
                Did::Vaulted => return 'O',
                _ => {}
            }
        }
        let gap = gap(&runner);
        if gap < -8.0 {
            return if stopped { 'W' } else { 'O' };
        }
        if since > 3 {
            slow = if runner.vel.ground().dot(way) < 18.0 { slow + 1 } else { 0 };
            stopped |= slow > 3 && gap < 9.0;
        }
        if since > 55 || since > 5 && runner.mode == Mode::Ground {
            return if stopped || gap < 6.0 { 'W' } else { '.' };
        }
    }
    '.'
}

/// How far on the bar of a trick is, asked of the first who gets under it.
fn far(trick: &Trick, line: Vec2) -> Option<f32> {
    let town = town();
    town.ledges
        .iter()
        .filter_map(|(_, ledge)| {
            let facing = -line.dot(ledge.out);
            let edge = (trick.from.ground() - ledge.a.ground()).dot(ledge.out) / facing;
            let along = (trick.from.ground() + line * edge - ledge.a.ground()).dot(ledge.along());
            if facing < 0.6 || !(20.0..220.0).contains(&edge) || !(0.0..ledge.length).contains(&along) {
                return None;
            }
            let p = ledge.at(along);
            let inside = p.ground() + line * 0.4;
            let thin = town.solids.ray(inside.at_height(p.z - 4.7), inside.at_height(p.z)).is_some();
            let below = town.solids.floor((p.ground() + line * 0.7).at_height(p.z - 4.0), 60.0)?.at.z;
            (thin && (11.0..28.0).contains(&(p.z - trick.from.z)) && p.z - below > 7.0).then_some(edge)
        })
        .reduce(f32::min)
}

fn main() {
    let name = std::env::args().nth(1);
    let tricks: Vec<&Trick> = town().tricks.iter().filter(|trick| trick.by == By::Bar).collect();
    let said: Vec<String> = std::thread::scope(|scope| {
        let all: Vec<_> = tricks.iter().map(|&trick| scope.spawn(|| said(trick, name.as_deref()))).collect();
        all.into_iter().map(|one| one.join().expect("it ends")).collect()
    });
    println!("steps a press may come in, over all jumps that get there\n{}", said.concat());
}

fn said(trick: &Trick, name: Option<&str>) -> String {
    let line = (trick.to - trick.from).ground().normalized();
    let Some(far) = far(trick, line) else {
        return format!("{}: no bar\n", trick.name);
    };
    let mut said = format!("{:32}", trick.name);
    let mut rows = String::new();
    for (pace, stick, sprint) in [("slow", 0.6, false), ("run", 1.0, false), ("sprint", 1.0, true)] {
        for (press, long) in [("tapped", 5), ("held", 45)] {
            let (mut made, mut jumps) = (0, 0);
            for slant in [-0.35, -0.17, 0.0, 0.17, 0.35] {
                for jump in (6..32).step_by(2) {
                    let jump = jump as f32;
                    let row: String = PRESSES.map(|press| goes(trick.from, line, far, &Go { slant, stick, sprint, jump, press, long })).collect();
                    let under = row.matches('U').count();
                    (made, jumps) = (made + under, jumps + usize::from(under > 0));
                    if name.is_some_and(|name| trick.name.contains(name)) {
                        rows += &format!("{pace} {press} slant {slant:5} jump {jump:2} off  {row}\n");
                    }
                }
            }
            said += &format!("  {pace} {press} {:4.1}", made as f32 / jumps.max(1) as f32);
        }
    }
    said + "\n" + &rows
}
