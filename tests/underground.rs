//! The underground, `src/areas/underground/`: that its tunnels keep clear of one another and of
//! the island, that each line is run from end to end and left again from wherever one falls to,
//! that there is a way down and up by each of the stairs, and that one sees where one goes.

use engine::prelude::*;
use engine::parts::check_gpu;
use parkour::areas::underground::{self, Cut, DEEP, GATES, HALL};
use parkour::areas::{Area, Flow, Go, Level};
use parkour::runner::{Mode, Moves, RUNNER, Runner, Want};
use parkour::town::{Form, Part, paint, town};
use parkour::{SEATS, Start, Tuning, World};

#[allow(dead_code)]
mod explore;
use explore::hands::{by_hand, plans};
use explore::{Found, explore_in};

fn run() -> Moves {
    let mut moves = Tuning::default().moves;
    moves.sprint_speed = moves.run_speed;
    moves
}

fn lines() -> impl Iterator<Item = &'static Flow> {
    town().flows.iter().filter(|flow| flow.area == Area::Underground)
}

fn line(name: &str) -> &'static Flow {
    lines().find(|flow| flow.name == name).unwrap_or_else(|| panic!("no line {name}"))
}

#[test]
fn the_meshes_are_as_the_code_makes_them() {
    // Git on Windows writes it with ends of lines of its own.
    let file = std::fs::read_to_string("assets/tunnels.mesh").expect("it is there").replace("\r\n", "\n");
    assert!(file == underground::text(), "run `cargo run -q --release --example shapes`");
}

#[test]
fn no_tunnel_runs_into_another_or_comes_near_the_day() {
    let cuts = underground::cuts();
    let all: Vec<(usize, usize, Cut)> = (cuts.iter().enumerate()).flat_map(|(line, cuts)| cuts.iter().enumerate().map(move |(k, cut)| (line, k, *cut))).collect();
    // How far along its line each is: who goes round a tight bend is next to where they were.
    let along: Vec<Vec<f32>> = (cuts.iter())
        .map(|cuts| {
            let steps = cuts.windows(2).scan(0.0, |far, two| {
                *far += (two[1].at - two[0].at).length();
                Some(*far)
            });
            std::iter::once(0.0).chain(steps).collect()
        })
        .collect();
    // All of them meet at the hall.
    let hall = |cut: &Cut| (cut.at - HALL).ground().length() < 190.0;
    // And one goes on at the wall another ends at.
    let on = line(FAR_OFF).from;
    let wall = |cut: &Cut| (cut.at - on).ground().length() < 130.0;
    for (line, k, a) in &all {
        // The bed of the sea and what the city stands on go down to 24 under it, and what is seen
        // of a tunnel from the inside is lower.
        assert!(a.at.z + a.high < DEEP + 6.0, "line {line} is under nothing at {:?}", a.at);
        for (other, j, b) in &all {
            if (line, k) >= (other, j) || line == other && (along[*line][*k] - along[*line][*j]).abs() < 200.0 || line != other && (hall(a) && hall(b) || wall(a) && wall(b)) {
                continue;
            }
            let apart = (a.at - b.at).ground().length() > a.half + b.half;
            let over = a.at.z + a.low > b.at.z + b.high || b.at.z + b.low > a.at.z + a.high;
            assert!(apart || over, "line {line} runs into line {other}: at {:?} and {:?}", a.at, b.at);
        }
    }
}

/// How far `at` is from the way a line goes, as seen from above, and more where it is far over
/// or under that: another line may go there.
fn off(flow: &Flow, at: Vec3) -> f32 {
    let places: Vec<Vec3> = std::iter::once(flow.from).chain(flow.legs.iter().map(|leg| leg.1)).collect();
    let to = |from: Vec3, to: Vec3| {
        let (a, b) = (from.ground(), to.ground());
        let share = ((at.ground() - a).dot(b - a) / (b - a).dot(b - a).max(1.0)).clamp(0.0, 1.0);
        let over = at.z - from.z - (to.z - from.z) * share;
        (at.ground() - a - (b - a) * share).length() + if (-84.0..84.0).contains(&over) { 0.0 } else { 200.0 }
    };
    places.windows(2).map(|two| to(two[0], two[1])).fold(f32::INFINITY, f32::min)
}

/// Whether `at` is on the stairs up from the hall or by their foot: the way back from there is
/// through the hall, so it is `no_one_is_held_in_the_hall` that goes over them.
fn on_its_stairs(at: Vec3) -> bool {
    (at - GATES[0].foot()).ground().length() < 90.0 && at.z > HALL.z + 40.0
}

/// Goes over all of a line by presses alone, and no further, and says who is held there.
fn all_of(name: &str, moves: &Moves) {
    let flow = line(name);
    let end = flow.legs.last().expect("it has some").1;
    let within = |at: Vec3| at.z < DEEP && off(flow, at) < 74.0 && ((at - HALL).ground().length() > 124.0 || (at - flow.from).length() < 44.0) && !on_its_stairs(at);
    // What is gone under, dived through or gone under feet first anyone does who knows how, and
    // the runners here do not: they are put behind it, to go on.
    let past: Vec<Vec3> = flow.legs.iter().filter(|leg| matches!(leg.0, Go::Under | Go::Dive | Go::Bar)).map(|leg| leg.1).collect();
    let mut found = explore_in(town(), moves, &[vec![flow.from], past.clone()].concat(), None, within);
    for (k, at) in past.iter().enumerate() {
        // From before each there is a way to it.
        let before = flow.legs[..flow.legs.iter().position(|leg| leg.1 == *at).expect("it is one")].last().map_or(flow.from, |leg| leg.1);
        let from = (0..found.places.len()).filter(|&at| (found.places[at] - before).length() < 14.0).collect::<Vec<_>>();
        assert!(!from.is_empty(), "{name}: no one gets to {before:?}, before what is gone under, of {} places", found.places.len());
        from.into_iter().for_each(|at| found.ways[at].push(k as u32 + 1));
    }
    // One who strays into the tunnel of another line that runs beside it is that line's to look
    // at: of it there is only a part here, and maybe not the way back.
    let others = |at: Vec3| off(flow, at) > 40.0 && lines().any(|other| other.name != name && off(other, at) < off(flow, at));
    let holds = |found: &Found| -> Vec<Vec3> {
        let back = found.lead_to(&[flow.from, end]);
        found.places.iter().zip(back).filter(|(at, back)| !back && within(**at) && !others(**at)).map(|(at, _)| *at).collect()
    };
    assert_eq!(found.stuck, [], "{name}: held by nothing they can let go of");
    assert_eq!(holds(&found), [], "{name}: no way on and none back, of {}", found.places.len());
    // One who misses every move on it gets to its end as well, only not soon.
    assert!(found.reached(end), "{name}: {} places, and not to its end", found.places.len());
}

macro_rules! all {
    ($($runs:ident $sprints:ident $line:literal)*) => {$(
        #[test]
        fn $runs() {
            all_of($line, &run());
        }
        #[test]
        fn $sprints() {
            all_of($line, &Tuning::default().moves);
        }
    )*};
}

all! {
    no_one_who_runs_is_held_on_the_gold_line no_one_who_sprints_is_held_on_the_gold_line "the gold line"
    no_one_who_runs_is_held_on_the_teal_line no_one_who_sprints_is_held_on_the_teal_line "the teal line"
    no_one_who_runs_is_held_on_the_orange_line no_one_who_sprints_is_held_on_the_orange_line "the orange line"
    no_one_who_runs_is_held_on_the_night_line no_one_who_sprints_is_held_on_the_night_line "the night line"
    no_one_who_runs_is_held_on_the_circle_line no_one_who_sprints_is_held_on_the_circle_line "the circle line"
    no_one_who_runs_is_held_on_the_green_line no_one_who_sprints_is_held_on_the_green_line "the green line"
    no_one_who_runs_is_held_on_the_freight_line no_one_who_sprints_is_held_on_the_freight_line "the freight line"
    no_one_who_runs_is_held_on_the_twin_line no_one_who_sprints_is_held_on_the_twin_line "the twin line"
}

#[test]
fn no_one_is_held_in_the_hall() {
    let from = Start::Underground.slot(0).0;
    let gate = GATES[0];
    let within = |at: Vec3| at.z < DEEP && ((at - HALL).ground().length() < 122.0 || on_its_stairs(at));
    for moves in [run(), Tuning::default().moves] {
        let found = explore_in(town(), &moves, &[from], None, within);
        let back = found.lead_to(&[from]);
        let held: Vec<Vec3> = found.places.iter().zip(back).filter(|(at, back)| !back && within(**at)).map(|(at, _)| *at).collect();
        assert_eq!((&found.stuck, held), (&Vec::new(), Vec::new()), "of {}", found.places.len());
        assert!(found.reached(gate.foot()), "no way to the stairs");
        for flow in lines().filter(|flow| flow.name != FAR_OFF) {
            assert!(found.reached(flow.from), "no way to where {} begins", flow.name);
        }
    }
}

/// The one that begins at the end of another, and ends there.
const FAR_OFF: &str = "the freight line";

#[test]
fn from_the_end_of_the_green_line_one_gets_to_the_freight_line_and_back_from_it() {
    let (green, freight) = (line("the green line"), line(FAR_OFF));
    let turn = green.legs[11].1;
    let end = freight.legs.last().expect("it has some").1;
    let within = |at: Vec3| at.z < DEEP && (at - turn).ground().length() < 100.0;
    for moves in [run(), Tuning::default().moves] {
        let found = explore_in(town(), &moves, &[turn], None, within);
        assert!(found.reached(freight.from), "no way to where it begins, of {}", found.places.len());
        let back = explore_in(town(), &moves, &[end], None, within);
        assert!(back.reached(turn), "no way back, of {}", back.places.len());
    }
}

/// Runs from place to place, and says where feet are at the end.
fn goes(from: Vec3, by: &[Vec3]) -> Result<Vec3, Vec3> {
    let mut runner = Runner::new(from, (by[0] - from).ground().angle());
    let moves = Tuning::default().moves;
    for &to in by {
        let mut near = false;
        for _ in 0..900 {
            let gap = (to - runner.pos).ground();
            near = gap.length() < 5.0 && runner.mode == Mode::Ground;
            if near {
                break;
            }
            runner.step(town().place(), &moves, Want { go: gap.normalized(), sprint: true, ..Want::default() }, &mut Vec::new());
        }
        if !near {
            return Err(runner.pos);
        }
    }
    Ok(runner.pos)
}

#[test]
fn each_of_the_stairs_is_run_down_and_up_with_nothing_pressed() {
    for gate in GATES {
        let way = Vec2::from_angle(f32::from(gate.turn) * std::f32::consts::FRAC_PI_2);
        let on = |along: f32, z: f32| (gate.at + way * along).at_height(z);
        let landing = on(gate.long() + 13.0, -gate.deep);
        let (top, foot) = (on(-14.0, 0.0), gate.foot());
        let down = goes(top, &[landing, foot]).unwrap_or_else(|at| panic!("{gate:?}: down, no further than {at:?}"));
        assert!((down.z + gate.deep).abs() < 2.0, "{gate:?}: {down:?}");
        let up = goes(foot, &[landing, top]).unwrap_or_else(|at| panic!("{gate:?}: up, no further than {at:?}"));
        assert!(up.z.abs() < 3.0, "{gate:?}: {up:?}");
    }
}

#[test]
fn all_eight_start_in_the_hall_and_apart() {
    for seat in 0..SEATS {
        let (at, _) = Start::Underground.slot(seat);
        assert!(town().solids.fits(&RUNNER.body, at), "seat {seat}: no room at {at:?}");
        assert_eq!(Area::at_place(at), Some(Area::Underground));
        let apart = (0..seat).map(|other| (Start::Underground.slot(other).0 - at).length()).fold(f32::INFINITY, f32::min);
        assert!(apart > 6.0, "seat {seat}: {apart} from another");
    }
}

#[test]
fn the_island_is_drawn_from_the_stairs_and_nowhere_along_a_line() {
    let sees = |eye: Vec3| underground::seen_from(eye).0;
    for flow in lines() {
        for (_, at) in &flow.legs {
            assert!(!sees(*at + vec3(0.0, 0.0, 14.0)), "{}: the city over {at:?} is drawn for nothing", flow.name);
        }
    }
    for gate in GATES {
        let way = Vec2::from_angle(f32::from(gate.turn) * std::f32::consts::FRAC_PI_2);
        for share in [0.1, 0.5, 0.9] {
            assert!(sees((gate.at + way * (gate.long() * share)).at_height(14.0 - gate.deep * share)), "{gate:?}: no day at {share} of the way down");
        }
    }
}

#[test]
fn a_line_is_lit_all_the_way() {
    // Wherever one is on one there is a lamp near enough to see the next thing by.
    for flow in lines() {
        for (_, at) in &flow.legs {
            let near = underground::lamps().iter().map(|lamp| (lamp.at - *at).length() / lamp.reach).fold(f32::INFINITY, f32::min);
            assert!(near < 1.0, "{}: {near} of its reach to a lamp at {at:?}", flow.name);
        }
    }
}

#[test]
fn a_place_down_there_is_no_place_of_what_is_over_it() {
    assert_eq!(Area::at_place(HALL), Some(Area::Underground));
    assert_ne!(Area::at_place(HALL.ground().at_height(0.0)), Some(Area::Underground));
    // The sea is not wet for who runs under it, and a trench with water in it is.
    let wet = |at: Vec3| (town().place().wet)(at);
    let teal = line("the teal line");
    assert!(teal.legs.iter().all(|leg| !wet(leg.1)), "a leg ends in water");
    let mut pools = 0;
    for two in teal.legs.windows(2) {
        let middle = (two[0].1 + two[1].1) * 0.5;
        if let Some(floor) = town().solids.floor(middle, 40.0) {
            pools += u32::from(wet(floor.at));
        }
    }
    assert!(pools >= 4, "{pools}");
}

#[test]
fn it_is_drawn_from_every_place_on_it() {
    for flow in lines() {
        let mut from = flow.from;
        for &(_, at) in &flow.legs {
            let (eye, ahead) = (from + vec3(0.0, 0.0, 14.0), (at - from).ground().normalized());
            let mut d = DrawList::new();
            let camera = Camera3::look(eye, at + vec3(0.0, 0.0, 10.0));
            underground::light(&mut d, &camera, Color::hex(0xcf_e0_ea), underground::depth(eye), &Tuning::default().light);
            underground::draw(&mut d, eye, ahead);
            town().draw(&mut d, eye, 0);
            d.end_scene();
            check_gpu::<World>(&d).unwrap_or_else(|why| panic!("{} at {from:?}: {why}", flow.name));
            from = at;
        }
    }
}

/// One who sprints sees where the floor ends in time: a strip lies along each edge of a trench, on
/// the floor and only to be seen.
#[test]
fn a_strip_lies_along_the_edge_of_every_trench() {
    let strips: Vec<_> = town().parts.iter().filter(|part| part.at.z < DEEP && !part.hard && part.paint == paint::GOLD).collect();
    let mut edges = 0;
    for cuts in underground::cuts() {
        for two in cuts.windows(2).filter(|two| (two[0].deep > 0.0) != (two[1].deep > 0.0)) {
            edges += 1;
            let lies = |part: &&Part| {
                let Form::Block { size } = part.form else { return false };
                let high = part.at.z + size.z * 0.5 - two[1].at.z;
                (part.at - two[1].at).ground().length() < 3.0 && size.y > two[1].half && (0.1..0.6).contains(&high)
            };
            assert!(strips.iter().any(lies), "none at {:?}", two[1].at);
        }
    }
    assert!(edges > 40, "{edges}");
}

/// Of hands that are two steps early or late, two times in three, nearly none slip on an easy line,
/// and on no move of a hard one or a wild one more than they should.
#[test]
fn no_one_move_trips_a_good_hand_far_more_than_its_line_does() {
    const RUNS: usize = 80;
    let town = town();
    let moves = &Tuning::default().moves;
    let told = |flow: &'static Flow| {
        let (plans, _) = plans(town, moves, flow);
        let mut fell = vec![0; plans.len()];
        let mut rng = Rng::new(3);
        for _ in 0..RUNS {
            by_hand((town, moves, flow), &plans, 2.0, &mut rng, |k, _, _| {
                fell[k] += 1;
                plans.get(k + 1).map_or_else(|| plans[0].from.clone(), |plan| plan.from.clone())
            });
        }
        let most = match flow.level {
            Level::Easy => 2,
            Level::Hard => 20,
            Level::Wild => 50,
        };
        for (k, fell) in fell.iter().enumerate() {
            assert!(fell * 100 <= most * RUNS, "{} leg {k} {:?}: {fell} of {RUNS} fall", flow.name, flow.legs[k].0);
        }
        fell.iter().sum::<usize>()
    };
    let all: Vec<(Level, usize)> = std::thread::scope(|scope| {
        let all: Vec<_> = lines().map(|flow| scope.spawn(move || (flow.level, told(flow)))).collect();
        all.into_iter().map(|one| one.join().expect("a line")).collect()
    });
    let of = |level: Level| all.iter().filter(|one| one.0 == level).map(|one| one.1).sum::<usize>();
    assert!(of(Level::Easy) < 4 && of(Level::Wild) > RUNS, "{all:?}");
}

#[test]
fn a_lamp_hangs_over_heads_and_its_light_comes_up_little_by_little() {
    // A body is 15 high, and one that jumps is 10 up.
    for gate in GATES {
        let way = Vec2::from_angle(f32::from(gate.turn) * std::f32::consts::FRAC_PI_2);
        let over_stairs = |lamp: &&underground::Lamp| {
            let off = lamp.at.ground() - gate.at;
            (0.0..gate.long()).contains(&off.dot(way)) && off.dot(way.perpendicular()).abs() < 2.0 && lamp.at.z > -gate.deep
        };
        let hung: Vec<_> = underground::lamps().iter().filter(over_stairs).collect();
        assert!(!hung.is_empty(), "{gate:?} has none");
        for lamp in hung {
            let floor = town().solids.floor(lamp.at, 120.0).map_or(f32::INFINITY, |hit| lamp.at.z - hit.at.z);
            assert!(floor > 23.0, "a lamp at {:?} is {floor} over the steps", lamp.at);
        }
    }
    let shines = |eye: Vec3, ahead: Vec2| {
        let mut d = DrawList::new();
        d.scene(Camera3::look(eye, eye + ahead.at_height(-0.5)));
        underground::draw(&mut d, eye, ahead);
        d.end_scene();
        d.commands().iter().filter(|command| command.tag.is_some_and(|tag| tag.kind == "lamp")).count()
    };
    for gate in GATES {
        let way = Vec2::from_angle(f32::from(gate.turn) * std::f32::consts::FRAC_PI_2);
        // What is lit is there to see from the first step on, and is there all the way down.
        for along in -30..(gate.long() as i32) {
            let share = (along as f32 / gate.long()).max(0.0);
            assert!(shines((gate.at + way * along as f32).at_height(20.0 - gate.deep * share), way) >= 2, "{gate:?}: no lamp {along} along");
        }
    }
    let light = |z: i32| underground::lamplight(vec3(0.0, 0.0, z as f32));
    assert!(light(10) == 0.0 && light(-60) == 1.0);
    assert!((-60..10).all(|z| (0.0..0.03).contains(&(light(z) - light(z + 1)))));
}

#[test]
fn no_lamp_comes_between_an_eye_and_who_runs_on_the_stairs() {
    for gate in GATES {
        let way = Vec2::from_angle(f32::from(gate.turn) * std::f32::consts::FRAC_PI_2);
        let foot = (gate.at + way * (gate.long() + 12.0)).at_height(0.2 - gate.deep);
        for (from, way) in [(foot, way * -1.0), ((gate.at - way * 12.0).at_height(0.2), way)] {
            for (aside, tilt, held) in [(0.0, 0, "up"), (5.0, -30, "up"), (0.0, -30, "up+sprint"), (-5.0, 30, "up+sprint")] {
                let mut world = World::new(1, Tuning { start: Start::Street, ..Tuning::default() });
                world.seats[0].as_mut().unwrap().put(from + (way.perpendicular() * aside).at_height(0.0), way.angle());
                let script = Script::parse_for::<World>(&format!("~0,{tilt}:2 {held}:120")).unwrap();
                for frame in 0..script.len() {
                    world.step(&script.input_at(frame), &mut Vec::new());
                    let seat = world.seat(0).unwrap();
                    let eye = seat.camera(&world.tuning).from;
                    let head = seat.runner.shown() + vec3(0.0, 0.0, 15.0);
                    // Both of them stay under the face of each lamp they are by, so nothing of it is between.
                    for lamp in underground::lamps() {
                        let (sin, cos) = trig::sin_cos(lamp.tilt);
                        let up = (Vec2::from_angle(lamp.turn) * sin).at_height(cos);
                        for at in [eye, head] {
                            let off = at - lamp.at;
                            let under = -off.dot(up);
                            assert!(off.length() > 9.0 || under > 0.3, "{gate:?}, {held}, {aside} aside, {frame}: {under} under a lamp");
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn no_light_goes_on_or_off_at_once_as_one_turns_round() {
    // On the landing under the home, where more lamps are near than are lit.
    let eye = vec3(366.0, 192.5, -62.0);
    let lit = |turn: f32| {
        let ahead = Vec2::from_angle(turn);
        let mut d = DrawList::new();
        d.scene(Camera3::look(eye, eye + ahead.at_height(-0.2)));
        underground::draw(&mut d, eye, ahead);
        d.end_scene();
        let of = |command: &Command| match &command.op {
            Op::Lamp { lamp } => Some((command.tag?.id, lamp.strength)),
            _ => None,
        };
        d.commands().iter().filter_map(of).collect::<std::collections::BTreeMap<u32, f32>>()
    };
    let mut last = lit(0.0);
    assert!(last.len() > 15);
    for step in 1..=3600 {
        let now = lit(step as f32 * std::f32::consts::TAU / 3600.0);
        for id in last.keys().chain(now.keys()) {
            let (was, is) = (last.get(id).copied().unwrap_or(0.0), now.get(id).copied().unwrap_or(0.0));
            assert!((is - was).abs() < 0.06, "lamp {id} from {was} to {is} at step {step}");
        }
        last = now;
    }
}

#[test]
fn the_stairs_of_the_hall_are_run_up_with_no_vault() {
    for aside in [-15.0, -12.0, -9.0, 0.0, 1.0, 3.0, 5.0, 9.0, 12.0, 15.0] {
        for (moves, from) in [run(), Tuning::default().moves].iter().flat_map(|moves| [-10.0, -7.3, -4.1].map(|from| (moves, from))) {
            let mut runner = Runner::new(HALL + vec3(from, aside, 0.2), 0.0);
            let want = Want { go: vec2(1.0, 0.0), sprint: true, ..Want::default() };
            let mut did = Vec::new();
            for step in 0..140 {
                runner.step(town().place(), moves, want, &mut did);
                if runner.pos.x - HALL.x > 92.0 {
                    break;
                }
                assert!(step < 20 || runner.vel.ground().length() > 40.0, "{aside} aside: held at {:?}", runner.pos - HALL);
            }
            assert!(did.iter().all(|did| !matches!(did, parkour::runner::Did::Vaulted)), "{aside} aside: {did:?}");
            assert!((runner.pos.z - HALL.z - 46.0).abs() < 1.0, "{aside} aside: {:?}", runner.pos - HALL);
        }
    }
}
