//! What is seen of tag: `cargo run -q --release --example tag` to out/tag/. The phone's page
//! alone, with friends, in a round and after it, the head start, the picture of the one who is
//! it and of the others, near and far, and the table at the end. With `-- often` it draws none of
//! it and says how often a touch passes it on in rounds of 3 minutes, in a few places and with
//! two, four and eight who play by a simple rule each: no one climbs with a plan or hides.

use engine::prelude::*;
use engine::{assets::Assets, rasterize_at};
use parkour::runner::Runner;
use parkour::tag::{FREE, HELD};

use parkour::town::town;
use parkour::{Event, LEDGES, PHONE, SEATS, SPRINT, Start, Tuning, Welcome, World};

const UP: Input = Input { up: true, ..Input::NONE };

/// So many steps with `input` held by one, the first `players` in and the rest away.
fn holds(world: &mut World, players: usize, index: usize, input: Input, steps: usize) {
    for _ in 0..steps {
        let mut inputs = [Input::AWAY; SEATS];
        inputs[..players].fill(Input::NONE);
        inputs[index] = input;
        world.step_players(&inputs, &mut Vec::new());
    }
    world.check_invariants().expect("a sound world");
}

fn press(world: &mut World, players: usize, index: usize, input: Input) {
    holds(world, players, index, input, 1);
    holds(world, players, index, Input::NONE, 1);
}

fn act(act: Act) -> Input {
    Input { actions: act.bit(), ..Input::NONE }
}

fn is_in(start: Start, players: usize) -> World {
    let mut world = World::new(3, Tuning { start, welcome: Welcome::Never, ..Tuning::default() });
    for index in 0..players {
        holds(&mut world, players, index, UP, 2);
    }
    holds(&mut world, players, 0, Input::NONE, 20);
    world
}

/// The page of tag, all the way up.
fn page(world: &mut World, players: usize, index: usize) {
    press(world, players, index, act(PHONE));
    while world.seat(index).and_then(|own| own.phone.as_ref()).is_some_and(|phone| phone.page != parkour::phone::Page::Tag) {
        press(world, players, index, act(LEDGES));
    }
    holds(world, players, index, Input::NONE, 20);
}

/// Puts one on the ground at `at`, who looks toward `to`.
fn put(world: &mut World, index: usize, at: Vec2, to: Vec2) {
    let floor = town().solids.floor(at.at_height(60.0), 120.0).expect("ground").at;
    let own = world.seats[index].as_mut().expect("in");
    let heading = (to - at).angle();
    (own.runner, own.heading) = (Runner::new(floor, heading), heading);
}

/// The way one goes who chases or flees: of sixteen, the one that is open for longest and most
/// toward the one they are after, or away from who is it.
fn way(world: &World, index: usize, it: bool, was: f32) -> f32 {
    let round = world.tag.as_ref().expect("a round");
    let own = &world.seat(index).expect("in").runner;
    let toward = round.toward(index, &world.seats).unwrap_or(Vec2::from_angle(was));
    let wanted = toward.normalized() * if it { 1.0 } else { -1.0 };
    let solids = &town().solids;
    let worth = |angle: f32| {
        let go = Vec2::from_angle(angle);
        let from = own.pos + vec3(0.0, 0.0, 9.0);
        let open = |far: f32| solids.ray(from, from + (go * far).at_height(0.0)).map_or(1.0, |hit| hit.share);
        // Ground ahead, not far down.
        let ground = solids.floor(from + (go * 18.0).at_height(0.0), 60.0).is_some();
        // One who chases goes by the wall between them, one who flees by what is open ahead.
        let clear = if it { open(toward.length().min(60.0)) } else { open(100.0) };
        clear * 2.0 + go.dot(wanted) + Vec2::from_angle(was).dot(go) * 0.4 + if ground { 0.0 } else { -3.0 }
    };
    let angles = (0..16).map(|k| k as f32 * std::f32::consts::TAU / 16.0).chain(it.then_some(wanted.angle()));
    angles.max_by(|one, other| worth(*one).total_cmp(&worth(*other))).unwrap_or(was)
}

/// Rounds of three minutes with players of that kind, and how often it changes hands in them.
fn often() {
    println!("{:<8} {:>7} {:>8} {:>8} {:>12} {:>7}", "place", "players", "touches", "none in", "longest hold", "broken");
    for start in [Start::Street, Start::Park, Start::Medina, Start::Home, Start::Hill] {
        for players in [2, 4, 8] {
            const ROUNDS: u64 = 6;
            let rounds: Vec<(u32, u32, u32)> = std::thread::scope(|scope| {
                let plays = |seed: u64| scope.spawn(move || chased(start, players, seed));
                let all: Vec<_> = (0..ROUNDS).map(plays).collect();
                all.into_iter().map(|one| one.join().expect("a round")).collect()
            });
            let touches: u32 = rounds.iter().map(|one| one.0).sum();
            let (none, longest) = (rounds.iter().filter(|one| one.0 == 0).count(), rounds.iter().map(|one| one.1).max().unwrap_or(0));
            let inside: u32 = rounds.iter().map(|one| one.2).sum();
            println!("{:<8} {players:>7} {:>8.1} {none:>5} of {ROUNDS} {:>10} s {inside:>7}", format!("{start:?}"), touches as f32 / ROUNDS as f32, longest / 60);
        }
    }
}

/// One such round: the touches in it, the most steps one was it for without a break, and the
/// steps after which the state was not whole.
fn chased(start: Start, players: usize, seed: u64) -> (u32, u32, u32) {
    let mut world = World::new(seed, Tuning { start, welcome: Welcome::Never, ..Tuning::default() });
    let mut rng = Rng::new(seed);
    for index in 0..players {
        let mut inputs = [Input::AWAY; SEATS];
        inputs[..=index].fill(UP);
        world.step_players(&inputs, &mut Vec::new());
    }
    let starts = |world: &mut World, input: Input| {
        for input in [input, Input::NONE] {
            let mut inputs = [Input::AWAY; SEATS];
            inputs[..players].fill(Input::NONE);
            inputs[0] = input;
            world.step_players(&inputs, &mut Vec::new());
        }
    };
    for input in [act(PHONE), act(LEDGES), act(LEDGES), Input { a: true, ..Input::NONE }] {
        starts(&mut world, input);
    }
    let (mut touches, mut longest, mut inside, mut last) = (0, 0, 0, 0);
    let mut jumps = [0_u32; SEATS];
    let mut was: [Vec3; SEATS] = [Vec3::ZERO; SEATS];
    while world.tag.as_ref().is_some_and(|round| round.on()) {
        let mut inputs = [Input::AWAY; SEATS];
        for (index, input) in inputs.iter_mut().enumerate().take(players) {
            let it = world.tag.as_ref().is_some_and(|round| round.is_it(index));
            let own = world.seat(index).expect("in");
            let (at, heading) = (own.runner.pos, own.heading);
            if world.tick % 12 == index as u32 {
                let stuck = (at - was[index]).ground().length() < 3.0;
                was[index] = at;
                let way = if stuck && rng.chance(0.5) { rng.range_f32(-3.0, 3.0) } else { way(&world, index, it, heading) };
                world.seats[index].as_mut().expect("in").heading = way;
                if stuck {
                    jumps[index] = 8;
                }
            }
            *input = Input { up: true, a: jumps[index] > 4, actions: SPRINT.bit(), ..Input::NONE };
            jumps[index] = jumps[index].saturating_sub(1);
        }
        let mut events = Vec::new();
        world.step_players(&inputs, &mut events);
        inside += u32::from(world.check_invariants().is_err());
        let since = world.tag.as_ref().map_or(0, |round| round.since);
        if events.iter().any(|event| matches!(event, Event::Tagged { .. })) {
            touches += 1;
            last = since;
        }
        longest = longest.max(since.saturating_sub(last.max(FREE)));
    }
    (touches, longest, inside)
}

fn main() {
    if std::env::args().any(|arg| arg == "often") {
        return often();
    }
    let assets = Assets::of::<World>().unwrap_or_else(|errors| panic!("{errors}"));
    std::fs::create_dir_all("out/tag").expect("a folder");
    let save = |name: &str, world: &World, index: usize| {
        let mut d = DrawList::new();
        world.draw_seat(index as u32, &mut d);
        d.name_marks(&engine::buttons::Names::begin(World::ACTIONS, engine::Device::Keyboard));
        engine::parts::check_gpu::<World>(&d).expect("what the graphics card can draw");
        let path = format!("out/tag/{name}.png");
        rasterize_at(&d, assets, World::CANVAS_SIZE, Overlay::Off).write_png(&path, 2).expect("a picture");
        println!("{path}");
    };

    let mut alone = is_in(Start::Home, 1);
    page(&mut alone, 1, 0);
    save("phone-alone", &alone, 0);

    // Eight at home, one of whom trains and one is at the mirror.
    let mut home = is_in(Start::Home, 8);
    home.seats[4].as_mut().unwrap().run = Some(parkour::drill::Run { drill: 0, ..Default::default() });
    page(&mut home, 8, 0);
    save("phone-friends", &home, 0);
    press(&mut home, 8, 0, Input { a: true, ..Input::NONE });
    holds(&mut home, 8, 0, Input::NONE, 30);
    save("home-starts", &home, 0);

    let mut street = is_in(Start::Street, 5);
    page(&mut street, 5, 0);
    press(&mut street, 5, 0, Input { a: true, ..Input::NONE });
    // Blue is it.
    let round = street.tag.as_mut().expect("a round");
    round.it = 1;
    holds(&mut street, 5, 0, Input::NONE, 50);
    save("start-other", &street, 0);
    save("start-it", &street, 1);
    holds(&mut street, 5, 0, Input::NONE, HELD as usize - 40);
    save("go-it", &street, 1);
    // Out of each other's reach, down the street.
    let along = |x: f32| vec2(x, 0.0);
    for (index, x) in [(0, -120.0), (1, -200.0), (2, 40.0), (3, 200.0), (4, 300.0)] {
        put(&mut street, index, along(x), along(400.0));
    }
    holds(&mut street, 5, 0, Input::NONE, FREE as usize - HELD as usize + 40);
    save("it-near", &street, 1);
    put(&mut street, 0, along(-120.0), along(-300.0));
    save("other-near", &street, 0);
    save("other-far", &street, 4);
    put(&mut street, 3, along(200.0), along(-300.0));
    save("other-sees-it", &street, 3);
    put(&mut street, 1, along(-200.0), vec2(-200.0, -300.0));
    save("it-behind", &street, 1);
    page(&mut street, 5, 0);
    save("phone-round", &street, 0);
    press(&mut street, 5, 0, act(PHONE));
    put(&mut street, 1, along(-128.0), along(400.0));
    put(&mut street, 0, along(-120.0), along(400.0));
    holds(&mut street, 5, 0, Input::NONE, 20);
    save("tagged-now-it", &street, 0);
    save("tagged-was-it", &street, 1);
    save("tagged-other", &street, 4);
    // Through one's own eyes, who is it near by and a little to the side.
    let mut eyes = street.clone();
    put(&mut eyes, 4, along(300.0), along(400.0));
    put(&mut eyes, 0, vec2(330.0, 14.0), along(400.0));
    eyes.seats[4].as_mut().expect("in").view = parkour::View::Eyes;
    save("eyes-near", &eyes, 4);
    // One who went out as the one who is it, about to come back.
    let mut owes = street.clone();
    page(&mut owes, 5, 0);
    for _ in 0..2 {
        press(&mut owes, 5, 0, Input { a: true, ..Input::NONE });
    }
    page(&mut owes, 5, 0);
    save("phone-owes", &owes, 0);
    // At a flag of a race, with news of it too.
    let mark = street.races.ends(parkour::race::Course::Trial(11)).expect("a race").0;
    street.seats[4].as_mut().unwrap().put(mark.at, mark.heading);
    holds(&mut street, 5, 0, Input::NONE, 5);
    save("at-a-flag", &street, 4);
    // Out by the phone, and what they see and can do then.
    page(&mut street, 5, 3);
    press(&mut street, 5, 3, Input { a: true, ..Input::NONE });
    save("phone-again-to-leave", &street, 3);
    press(&mut street, 5, 3, Input { a: true, ..Input::NONE });
    holds(&mut street, 5, 3, Input::NONE, 30);
    save("left-other", &street, 2);
    page(&mut street, 5, 3);
    save("phone-join", &street, 3);
    press(&mut street, 5, 3, act(PHONE));
    let round = street.tag.as_mut().expect("a round");
    round.since = FREE + round.minutes * 3600 - 30;
    for (player, steps) in round.players.iter_mut().zip([4210, 1804, 0, 2100, 1390]) {
        player.steps = steps;
    }
    holds(&mut street, 5, 0, Input::NONE, 20);
    save("last-seconds", &street, 0);
    let mut settles = street.clone();
    page(&mut settles, 5, 2);
    save("phone-settles", &settles, 2);
    holds(&mut street, 5, 0, Input::NONE, 180);
    save("table", &street, 0);
    save("table-winner", &street, 2);
    page(&mut street, 5, 0);
    save("phone-again", &street, 0);
}
