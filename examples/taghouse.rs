//! Rounds of tag in the tag house by players who know the way: `cargo run -q --release --example
//! taghouse`, each begun on one of its floors, with two, four and eight. The one who is it goes the
//! shortest way there is to the nearest, by stairs, by hands or down the shaft, and the others go
//! where they are before the one who is it by the most, and change their mind each second. It says
//! how often it changes hands, for how long one was it, on which floors they were, how often the
//! view was brought in by something behind them, and whether anyone was held anywhere.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};

use engine::prelude::*;
use engine::{assets::Assets, rasterize_at};
use parkour::areas::taghouse::{self, FLOORS, floor_of, level};
use parkour::net::{is_at, toward};
use parkour::runner::{Mode, Runner};
use parkour::tag::FREE;
use parkour::town::town;
use parkour::way::{By, Turn, net};
use parkour::{DROP, Event, LEDGES, PHONE, SEATS, SPRINT, Start, Tuning, Welcome, World};

/// The spots of the house, and what it costs from each to the next.
struct House {
    at: Vec<Vec3>,
    next: Vec<Vec<(usize, f32)>>,
}

impl House {
    fn new() -> House {
        let all = net().spots(taghouse::inside);
        let own: BTreeMap<u32, usize> = all.iter().enumerate().map(|(k, (number, _))| (*number, k)).collect();
        let next = all.iter().map(|(number, _)| net().next(*number).filter_map(|(to, _, cost)| Some((*own.get(&to)?, cost))).collect()).collect();
        House { at: all.iter().map(|(_, at)| *at).collect(), next }
    }

    fn nearest(&self, at: Vec3) -> usize {
        let far = |k: usize| (self.at[k] - at).ground().length() + (self.at[k].z - at.z).abs() * 3.0;
        (0..self.at.len()).min_by(|a, b| far(*a).total_cmp(&far(*b))).expect("spots")
    }

    /// What it costs to get everywhere from `at`.
    fn costs(&self, at: Vec3) -> Vec<f32> {
        let mut costs = vec![f32::INFINITY; self.at.len()];
        let from = self.nearest(at);
        costs[from] = 0.0;
        let mut open = BinaryHeap::from([(Reverse(0_u32), from)]);
        while let Some((Reverse(so_far), k)) = open.pop() {
            if so_far as f32 > costs[k] * 8.0 + 1.0 {
                continue;
            }
            for &(to, more) in &self.next[k] {
                let cost = costs[k] + more;
                if cost < costs[to] {
                    costs[to] = cost;
                    open.push((Reverse((cost * 8.0) as u32), to));
                }
            }
        }
        costs
    }
}

/// What one has in mind: the way they go, how far along it they are, and for how long.
#[derive(Clone, Default)]
struct Mind {
    way: Vec<Turn>,
    at: usize,
    on: u32,
    plan: u32,
    stands: u32,
    was: Vec3,
}

impl Mind {
    fn goes(&mut self, from: Vec3, to: Vec3) {
        (self.way, self.at, self.on, self.plan) = (net().straight(from, to).unwrap_or_default(), 0, 0, 0);
    }

    /// The way they look and what they hold.
    fn holds(&mut self, runner: &Runner) -> (Option<f32>, Input) {
        while self.at + 1 < self.way.len() && is_at(runner, self.way[self.at].at, self.way[self.at + 1], if self.way[self.at + 1].by == By::Walk { 7.0 } else { 4.0 }) {
            (self.at, self.on) = (self.at + 1, 0);
        }
        self.on = self.on.wrapping_add(1);
        let Some(to) = self.way.get(self.at + 1) else {
            // Nothing in mind and hands on something: let go.
            let holds = matches!(runner.mode, Mode::Hang { .. } | Mode::Swing { .. }) && self.on.is_multiple_of(10);
            return (None, Input { actions: if holds { DROP.bit() } else { 0 }, ..Input::NONE });
        };
        let mut want = toward(town(), runner, self.way[self.at].at, *to, self.on);
        want.drop |= to.by == By::Drop && matches!(runner.mode, Mode::Hang { .. } | Mode::Swing { .. }) && self.on.is_multiple_of(10);
        let go = want.go.length() > 0.1;
        let mut actions = if want.drop { DROP.bit() } else { 0 };
        if to.by == By::Walk {
            actions |= SPRINT.bit();
        }
        (go.then(|| want.go.angle()), Input { up: go, a: want.jump, actions, ..Input::NONE })
    }
}

#[derive(Default, Clone)]
struct Went {
    touches: u32,
    longest: u32,
    /// Steps on each floor, the roof last, and those with the view brought in to less than a half.
    floors: [u32; FLOORS + 1],
    close: u32,
    steps: u32,
    /// Where one who wanted to go on did not for two seconds, and what was broken.
    held: Vec<Vec3>,
    broken: Vec<String>,
    /// Where the one who was it for longest was at the end of that, and the one they were after.
    why: String,
}

fn acts(act: Act) -> Input {
    Input { actions: act.bit(), ..Input::NONE }
}

/// What is looked at of a round: a picture every so many steps, by the seat whose view it is.
type Shows<'a> = &'a mut dyn FnMut(&World);

fn round(house: &House, floor: usize, players: usize, seed: u64, mut shows: Option<Shows>) -> Went {
    let mut world = World::new(seed, Tuning { start: Start::Taghouse, welcome: Welcome::Never, ..Tuning::default() });
    let mut rng = Rng::new(seed * 77 + floor as u64);
    let step = |world: &mut World, held: &[Input; SEATS]| {
        let mut inputs = [Input::AWAY; SEATS];
        inputs[..players].copy_from_slice(&held[..players]);
        let mut events = Vec::new();
        world.step_players(&inputs, &mut events);
        events
    };
    step(&mut world, &[Input { up: true, ..Input::NONE }; SEATS]);
    // The one who starts it stands somewhere on the floor.
    let on: Vec<Vec3> = house.at.iter().copied().filter(|at| (at.z - level(floor)).abs() < 0.5).collect();
    let at = on[rng.index(on.len())];
    world.seats[0].as_mut().expect("in").put(at + vec3(0.0, 0.0, 0.1), 0.0);
    for input in [acts(PHONE), acts(LEDGES), acts(LEDGES), Input { a: true, ..Input::NONE }] {
        for input in [input, Input::NONE] {
            let mut held = [Input::NONE; SEATS];
            held[0] = input;
            step(&mut world, &held);
        }
    }
    assert!(world.tag.as_ref().is_some_and(|round| round.inside), "a round in the house");
    let mut went = Went::default();
    let mut minds = vec![Mind::default(); players];
    let mut last = 0;
    while world.tag.as_ref().is_some_and(|round| round.on()) {
        let round = world.tag.as_ref().expect("a round").clone();
        let it = usize::from(round.it);
        let at: Vec<Vec3> = (0..players).map(|k| world.seat(k).expect("in").runner.pos).collect();
        let mut held = [Input::NONE; SEATS];
        let mut hunts: Option<Vec<f32>> = None;
        for index in 0..players {
            let runner = world.seat(index).expect("in").runner.clone();
            let mind = &mut minds[index];
            mind.plan += 1;
            let ground = runner.mode == Mode::Ground;
            let done = mind.at + 1 >= mind.way.len();
            let turned = ground && (done || mind.plan > if index == it { 25 } else { 70 } && mind.way.get(mind.at + 1).is_none_or(|to| to.by == By::Walk) || mind.on > 240);
            if turned {
                if index == it {
                    if let Some((_, _, to)) = round.sought(index, &world.seats) {
                        mind.goes(at[index], to);
                    }
                } else {
                    let after = hunts.get_or_insert_with(|| house.costs(at[it]));
                    let own = house.costs(at[index]);
                    // Of many places the one they are at first by the most, and not a long way off.
                    let worth = |k: usize| after[k].min(600.0) - own[k] * 1.2;
                    let best = (0..60).map(|_| rng.index(house.at.len())).max_by(|a, b| worth(*a).total_cmp(&worth(*b))).expect("one");
                    // Down the shaft, now and then, where it is at hand and the other is near.
                    mind.goes(at[index], house.at[best]);
                }
            }
            let (heading, input) = mind.holds(&runner);
            // Close by and in sight: straight at them.
            let near = (index == it).then(|| round.sought(index, &world.seats)).flatten().filter(|(_, off, to)| *off < 40.0 && (to.z - at[index].z).abs() < 6.0);
            let straight = near.map(|(_, _, to)| (to - at[index]).ground().angle()).filter(|_| ground);
            let seat = world.seats[index].as_mut().expect("in");
            seat.heading = straight.or(heading).unwrap_or(seat.heading);
            held[index] = if straight.is_some() { Input { up: true, actions: SPRINT.bit(), a: input.a, ..Input::NONE } } else { input };
            if (at[index] - mind.was).length() > 6.0 || !held[index].up || round.holds(index) {
                (mind.was, mind.stands) = (at[index], 0);
            }
            mind.stands += 1;
            if mind.stands == 180 {
                went.held.push(at[index]);
                mind.way.clear();
            }
            went.floors[floor_of(at[index].z)] += 1;
            went.steps += 1;
            if world.tick.is_multiple_of(6) {
                let seat = world.seat(index).expect("in");
                let back = (seat.camera(&world.tuning).from - at[index]).length();
                went.close += if back < 21.0 { 6 } else { 0 };
            }
        }
        let events = step(&mut world, &held);
        if let Err(what) = world.check_invariants() {
            went.broken.push(what);
        }
        if let Some(shows) = &mut shows {
            shows(&world);
        }
        let since = world.tag.as_ref().map_or(0, |round| round.since);
        if events.iter().any(|event| matches!(event, Event::Tagged { .. })) {
            went.touches += 1;
            last = since;
        }
        let long = since.saturating_sub(last.max(FREE));
        if long > went.longest {
            went.longest = long;
            if long % 600 == 0 {
                let rel = |at: Vec3| at - taghouse::MIDDLE.at_height(0.0);
                let seat = world.seat(it).expect("in");
                let to = round.sought(it, &world.seats).map(|(_, _, at)| rel(at));
                let next = minds[it].way.get(minds[it].at + 1).map(|to| (rel(to.at), to.by));
                went.why += &format!("\n        {} s: {:?} {:?} after {to:?}, on the way to {next:?}", long / 60, rel(seat.runner.pos), seat.runner.mode);
            }
        }
    }
    went
}

/// Pictures of rounds on each floor, to `out/taghouse/`: what those in them see, twelve seconds in
/// and each second after, on sheets.
fn shots(house: &House) {
    let assets = Assets::of::<World>().unwrap_or_else(|errors| panic!("{errors}"));
    std::fs::create_dir_all("out/taghouse").expect("a folder");
    std::thread::scope(|scope| {
        for floor in 0..FLOORS {
            scope.spawn(move || {
                let mut count = 0;
                let mut shows = |world: &World| {
                    let since = world.tag.as_ref().map_or(0, |round| round.since);
                    let k = since.wrapping_sub(420) / 150;
                    if since < 420 || !(since - 420).is_multiple_of(150) || k >= 12 {
                        return;
                    }
                    let mut d = DrawList::new();
                    world.draw_seat(k % 4, &mut d);
                    d.name_marks(&engine::buttons::Names::begin(World::ACTIONS, engine::Device::Keyboard));
                    engine::parts::check_gpu::<World>(&d).expect("what the graphics card can draw");
                    rasterize_at(&d, assets, World::CANVAS_SIZE, Overlay::Off).write_png(format!("out/taghouse/{}-{k:02}.png", floor + 1), 2).expect("a picture");
                    count += 1;
                };
                round(house, floor, 4, 5, Some(&mut shows));
                println!("floor {}: {count} pictures", floor + 1);
            });
        }
    });
}

fn main() {
    let house = House::new();
    if std::env::args().any(|arg| arg == "shots") {
        return shots(&house);
    }
    println!("{:<8} {:>7} {:>8} {:>8} {:>8}   on each floor and the roof      view in  held  broken", "from", "players", "touches", "none in", "longest");
    let mut held = Vec::new();
    for floor in 0..FLOORS {
        for players in [2, 4, 8] {
            const ROUNDS: u64 = 4;
            let house = &house;
            let all: Vec<Went> = std::thread::scope(|scope| {
                let all: Vec<_> = (0..ROUNDS).map(|seed| scope.spawn(move || round(house, floor, players, seed + 1, None))).collect();
                all.into_iter().map(|one| one.join().expect("a round")).collect()
            });
            let sum = |of: fn(&Went) -> u32| all.iter().map(of).sum::<u32>();
            let steps = sum(|one| one.steps) as f32;
            let floors: Vec<String> = (0..=FLOORS).map(|k| format!("{:>3.0}%", all.iter().map(|one| one.floors[k]).sum::<u32>() as f32 / steps * 100.0)).collect();
            println!(
                "{:<8} {players:>7} {:>8.1} {:>4} of {ROUNDS} {:>6} s   {}   {:>5.0}% {:>5} {:>7}",
                format!("floor {}", floor + 1),
                sum(|one| one.touches) as f32 / ROUNDS as f32,
                all.iter().filter(|one| one.touches == 0).count(),
                all.iter().map(|one| one.longest).max().unwrap_or(0) / 60,
                floors.join(" "),
                sum(|one| one.close) as f32 / steps * 100.0,
                sum(|one| one.held.len() as u32),
                sum(|one| one.broken.len() as u32),
            );
            if std::env::var_os("EACH").is_some() {
                all.iter().for_each(|one| println!("    {} touches, one was it for {} s: {}", one.touches, one.longest / 60, one.why));
            }
            held.extend(all.into_iter().flat_map(|one| one.held.into_iter().map(|at| format!("held on floor {} at {:?}", floor_of(at.z) + 1, at - taghouse::MIDDLE.at_height(level(floor_of(at.z))))).chain(one.broken.into_iter().take(2))));
        }
    }
    for one in held.iter().take(30) {
        println!("{one}");
    }
}
