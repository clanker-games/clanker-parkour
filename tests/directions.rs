//! Directions to a race: the ways they are found on, that who follows the dots gets there from
//! anywhere on the island, and what the phone, the dots and the flag do for one who asks.

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use engine::prelude::*;
use parkour::areas::WATER;
use parkour::guide::CLOSE;
use parkour::phone::Page;
use parkour::race::{Course, Flag, NEAR, Race, Rules, trials};
use parkour::runner::{RUNNER, Runner};
use parkour::town::town;
use parkour::way::{By, Net, net};
use parkour::{Event, FLAG, HOME, LEDGES, PHONE, SEATS, Seat, Start, Tuning, USE, Welcome, World, home};

#[path = "explore/follow.rs"]
mod follow;

use follow::{Mind, follow};

const NONE: Input = Input::NONE;
const UP: Input = Input { up: true, ..NONE };
const DOWN: Input = Input { down: true, ..NONE };
const LEFT: Input = Input { left: true, ..NONE };
const RIGHT: Input = Input { right: true, ..NONE };
const A: Input = Input { a: true, ..NONE };

fn acts(act: Act) -> Input {
    NONE.holding(act)
}

fn new(start: Start) -> World {
    World::new(1, Tuning { start, welcome: Welcome::Never, ..Tuning::default() })
}

fn holds(world: &mut World, input: Input, steps: usize) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..steps {
        let mut inputs = [NONE; SEATS];
        inputs[0] = input;
        world.step_players(&inputs, &mut events);
        world.check_invariants().unwrap();
    }
    events
}

fn press(world: &mut World, input: Input) -> Vec<Event> {
    let mut events = holds(world, input, 1);
    events.extend(holds(world, NONE, 1));
    events
}

fn own(world: &World) -> &Seat {
    world.seat(0).unwrap()
}

/// The phone out on the page of races, and a race of it chosen.
fn chooses(world: &mut World, course: Course) {
    press(world, acts(PHONE));
    while own(world).phone.as_ref().unwrap().page != Page::Races {
        press(world, acts(LEDGES));
    }
    let row = world.races.all().iter().position(|own| *own == course).unwrap() as u32;
    while own(world).phone.as_ref().unwrap().row != row {
        press(world, DOWN);
    }
}

/// The way to a race, by the phone.
fn asks(world: &mut World, course: Course) -> Vec<Event> {
    chooses(world, course);
    press(world, RIGHT);
    press(world, A)
}

fn puts(world: &mut World, at: Vec3) {
    world.seats[0].as_mut().unwrap().runner = Runner::new(at, 0.0);
}

/// A race that someone planted, from a place to the building site.
fn planted(world: &mut World, at: Vec3) -> Course {
    let flag = Flag { at, heading: 0.0 };
    world.races.planted.push(Race { id: 0, who: 9, top: 1, start: flag, finish: Start::Site.slot(0).0, rules: Rules::default(), runs: Vec::new() });
    Course::Planted(0)
}

/// How many things of a tag seat `index` sees.
fn seen(world: &World, index: u32, tag: &str) -> usize {
    let mut d = DrawList::new();
    world.draw_seat(index, &mut d);
    engine::parts::check_gpu::<World>(&d).unwrap();
    d.commands().iter().filter(|command| command.tag.is_some_and(|its| its.kind == tag)).count()
}

/// Goes through `jobs` on four threads, and gives what each comes to in their order.
fn each<T: Sync, R: Send>(jobs: &[T], work: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let (next, done) = (AtomicUsize::new(0), Mutex::new(Vec::new()));
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                while let Some((k, job)) = { let k = next.fetch_add(1, Ordering::Relaxed); jobs.get(k).map(|job| (k, job)) } {
                    let made = work(job);
                    done.lock().unwrap().push((k, made));
                }
            });
        }
    });
    let mut done = done.into_inner().unwrap();
    done.sort_by_key(|(k, _)| *k);
    done.into_iter().map(|(_, made)| made).collect()
}

#[test]
fn the_net_file_is_what_the_code_gives() {
    let made = parkour::net::made(town(), home::slot(0).0, 4);
    assert!(made == include_bytes!("../src/ways.net"), "run `cargo run -q --release --example ways`");
    assert!(Net::read(&made[..made.len() - 1]).is_none() && Net::read(&[]).is_none());
}

/// From every start of the tuning to every race of the island's own, by the phone and the dots
/// alone.
fn every_race_is_got_to(sprints: bool) {
    let jobs: Vec<_> = Start::ALL.iter().flat_map(|start| (0..trials().len()).map(move |k| (*start, k))).collect();
    let did = each(&jobs, |((from, start), k)| {
        let (mut world, title) = (new(*start), trials()[*k].title);
        let course = Course::Trial(*k as u8);
        if !own(&world).may_ask(&world.races, course) {
            return None;
        }
        asks(&mut world, course);
        let mut mind = Mind::default();
        let steps = follow(&mut world, &mut mind, sprints, 60 * 150, |_| ());
        let off = (own(&world).runner.pos - trials()[*k].start.at).length();
        assert!(steps.is_some() && off < NEAR, "{from} to {title}: at {:?}, {off} from it", own(&world).runner.pos);
        Some((steps.unwrap(), mind.again))
    });
    let far: Vec<_> = did.into_iter().flatten().collect();
    let again = far.iter().filter(|(_, again)| *again > 0).count();
    println!("{} ways, the longest {} s, dots laid anew on {again}", far.len(), far.iter().map(|(steps, _)| steps / 60).max().unwrap());
    // Most of them are not by where one starts, and one who runs along the dots stays on them.
    assert!(far.len() > 350 && again < far.len() / 6, "{again} of {}", far.len());
}

#[test]
fn who_follows_the_dots_at_a_run_gets_to_every_race_from_every_start() {
    every_race_is_got_to(false);
}

#[test]
fn who_follows_the_dots_at_a_sprint_gets_to_every_race_from_every_start() {
    every_race_is_got_to(true);
}

/// The places a way leads to the foot of alone, since no way that anyone gets up by was found.
const NO_WAY_UP: [&str; 9] = ["under the mill's cap", "the crane's cab", "the chair on the crane's arm", "the end of the harbor crane", "the highest wall of the park", "the boards in the old tree", "the gate in the ruins", "the top of the sign", "the top of the wall stair"];

#[test]
fn a_flag_on_a_roof_is_got_up_to_and_one_no_way_leads_up_to_ends_under_it() {
    let marks = &town().marks;
    let did = each(marks, |mark| {
        let mut world = new(Start::Home);
        let course = planted(&mut world, mark.at);
        if !own(&world).may_ask(&world.races, course) {
            return None;
        }
        asks(&mut world, course);
        let last = own(&world).guide.as_ref().unwrap().dots.last().unwrap().at;
        let off = last - mark.at;
        if NO_WAY_UP.contains(&mark.name) {
            assert!(off.ground().length() < 24.0 && off.z < -12.0, "{} ends at {last:?}", mark.name);
            return None;
        }
        assert!(off.length() < 12.0, "{} ends at {last:?}", mark.name);
        Some((mark.name, follow(&mut world, &mut Mind::default(), false, 60 * 120, |_| ()).is_some()))
    });
    let far: Vec<_> = did.into_iter().flatten().collect();
    let not: Vec<_> = far.iter().filter(|(_, there)| !there).map(|(name, _)| *name).collect();
    println!("{} of {} got to, and not {not:?}", far.len() - not.len(), far.len());
    // The one is a leap onto a thin sail, which these hands do not get every time.
    assert!(far.len() > 45 && not.iter().all(|name| *name == "the tip of the sail"), "{not:?}");
}

#[test]
fn one_who_asks_from_up_high_or_in_the_water_gets_down_and_out() {
    let mut from: Vec<(&str, Vec3)> = town().marks.iter().filter(|mark| town().solids.fits(&RUNNER.body, mark.at)).map(|mark| (mark.name, mark.at)).collect();
    // Off the shore, as far as one gets.
    let shores: Vec<Vec3> = Start::ALL.iter().map(|(_, start)| start.slot(0).0).filter(|at| at.z > WATER).collect();
    for start in shores {
        let to = start.ground().normalized();
        let far = (0..160).map(|k| start.ground() + to * (k as f32 * 8.0)).find(|at| parkour::areas::wet(*at));
        from.extend(far.map(|at| ("the sea", (at + to * 24.0).at_height(20.0))));
    }
    let did = each(&from, |(name, at)| {
        let mut world = new(Start::Street);
        puts(&mut world, *at);
        holds(&mut world, NONE, 40);
        let course = Course::Trial(trials().iter().position(|trial| trial.title == "Park boxes").unwrap() as u8);
        if !own(&world).may_ask(&world.races, course) {
            return None;
        }
        asks(&mut world, course);
        let there = follow(&mut world, &mut Mind::default(), false, 60 * 150, |_| ()).is_some();
        Some((*name, *at, own(&world).runner.pos, there))
    });
    let far: Vec<_> = did.into_iter().flatten().collect();
    let not: Vec<_> = far.iter().filter(|(.., there)| !there).collect();
    println!("{} of {} from there, and not {not:?}", far.len() - not.len(), far.len());
    // From some of these one got up to only by a leap or two, and there is no way down but that.
    assert!(far.len() > 60 && not.len() < 10, "{not:?}");
}

#[test]
fn the_phone_lays_dots_and_takes_them_up_and_going_there_is_as_it_was() {
    let mut world = new(Start::Street);
    let far = Course::Trial(0);
    let events = asks(&mut world, far);
    assert!(events.contains(&Event::WayAsked { seat: 0 }) && events.contains(&Event::PhoneAway { seat: 0 }), "{events:?}");
    assert!(own(&world).is_led_to(far) && own(&world).phone.is_none() && own(&world).racing.is_none());
    // One is where one was, and sees the dots, which no one else does.
    assert!((own(&world).runner.pos - Start::Street.slot(0).0).length() < 2.0);
    holds(&mut world, NONE, 90);
    assert!(seen(&world, 0, "way") > 10, "{}", seen(&world, 0, "way"));
    assert_eq!(seen(&world, 1, "way"), 0);
    // The phone comes out on that race, with what takes them up chosen.
    press(&mut world, acts(PHONE));
    let phone = own(&world).phone.clone().unwrap();
    assert_eq!((phone.page, phone.row, phone.walks), (Page::Races, 0, true));
    let events = press(&mut world, A);
    assert!(events.contains(&Event::WayEnded { seat: 0, there: false }), "{events:?}");
    assert!(own(&world).guide.is_none() && seen(&world, 0, "way") == 0);
    // Another race while there are dots: those are the only ones.
    asks(&mut world, far);
    asks(&mut world, Course::Trial(4));
    assert!(own(&world).is_led_to(Course::Trial(4)));
    // To the left is what the button always did.
    chooses(&mut world, far);
    press(&mut world, LEFT);
    assert!(press(&mut world, A).contains(&Event::OnTheMark { seat: 0 }));
    assert_eq!(own(&world).runner.pos, trials()[0].start.at);
}

#[test]
fn the_mouse_presses_the_same_buttons() {
    for (word, led) in [("Directions", true), ("Go there", false)] {
        let mut world = new(Start::Street);
        chooses(&mut world, Course::Trial(0));
        holds(&mut world, NONE, 14);
        let mut d = DrawList::new();
        world.draw_seat(0, &mut d);
        let to = d.commands().iter().find_map(|command| match &command.op {
            Op::Text { pos, text, .. } if text == word => Some(*pos + vec2(word.len() as f32 * 4.0, 4.0)),
            _ => None,
        });
        let to = to.unwrap_or_else(|| panic!("no button {word}"));
        for _ in 0..200 {
            let off = to - own(&world).phone.as_ref().unwrap().pointer.unwrap_or(vec2(320.0, 180.0));
            if off.length() < 1.0 {
                break;
            }
            let count = |by: f32| if by.abs() < 0.5 { 0 } else { (by * 2.0).clamp(-90.0, 90.0) as i16 };
            holds(&mut world, Input { look: (count(off.x), count(off.y)), ..NONE }, 1);
        }
        press(&mut world, Input { mouse_left: true, ..NONE });
        assert_eq!((own(&world).is_led_to(Course::Trial(0)), own(&world).racing.is_none()), (led, led), "{word}");
    }
}

#[test]
fn none_are_offered_by_the_flag_at_a_training_place_or_to_ground_that_is_gone() {
    let mut world = new(Start::Street);
    let at = trials()[0].start.at;
    puts(&mut world, at + vec3(0.0, 0.0, 1.0));
    assert!(!own(&world).may_ask(&world.races, Course::Trial(0)) && own(&world).may_ask(&world.races, Course::Trial(1)));
    // Asked for all the same, one is there at once, as before there were any.
    assert!(asks(&mut world, Course::Trial(0)).contains(&Event::OnTheMark { seat: 0 }));
    let lost = planted(&mut world, vec3(0.0, 0.0, 300.0));
    assert!(world.races.is_lost(lost) && !own(&world).may_ask(&world.races, lost));
    let far = Course::Trial(1);
    world.seats[0].as_mut().unwrap().run = Some(parkour::drill::Run { drill: 0, ..Default::default() });
    assert!(!own(&world).may_ask(&world.races, far));
}

#[test]
fn they_end_at_the_flag_and_it_waits_for_one_there() {
    let mut world = new(Start::Street);
    let course = Course::Trial(trials().iter().position(|trial| trial.title == "Gold line").unwrap() as u8);
    asks(&mut world, course);
    let start = world.races.ends(course).unwrap().0.at;
    puts(&mut world, start + vec3(NEAR + 6.0, 0.0, 0.0));
    holds(&mut world, NONE, 2);
    let mut events = Vec::new();
    for _ in 0..60 {
        let off = (start - own(&world).runner.pos).ground();
        world.seats[0].as_mut().unwrap().heading = off.angle();
        events.extend(holds(&mut world, UP, 1));
        if own(&world).guide.is_none() {
            break;
        }
    }
    assert_eq!(events.iter().filter(|event| **event == Event::WayEnded { seat: 0, there: true }).count(), 1, "{events:?}");
    holds(&mut world, NONE, 20);
    assert_eq!(seen(&world, 0, "way"), 0);
    assert!(press(&mut world, acts(USE)).contains(&Event::OnTheMark { seat: 0 }));
}

#[test]
fn who_goes_their_own_way_has_them_laid_from_where_they_are() {
    let mut world = new(Start::Street);
    let course = Course::Trial(0);
    asks(&mut world, course);
    let first = own(&world).guide.clone().unwrap();
    // Off to the side, for a little while: nothing changes as they are still by.
    let away = (first.dots[4].at - first.dots[0].at).ground().angle() + std::f32::consts::PI;
    world.seats[0].as_mut().unwrap().heading = away;
    holds(&mut world, UP, 20);
    assert_eq!(own(&world).guide.as_ref().unwrap().dots, first.dots);
    holds(&mut world, UP, 200);
    let guide = own(&world).guide.as_ref().unwrap();
    assert!(guide.dots != first.dots && guide.dots.last() == first.dots.last());
    assert!((guide.dots[guide.at as usize].at - own(&world).runner.pos).length() < 40.0);
    // Home is far off, and it is led from there at once.
    press(&mut world, acts(HOME));
    press(&mut world, acts(HOME));
    holds(&mut world, NONE, 10);
    let guide = own(&world).guide.as_ref().unwrap();
    assert!((guide.dots[0].at - own(&world).runner.pos).length() < 12.0, "{:?} from {:?}", guide.dots[0], own(&world).runner.pos);
}

#[test]
fn one_in_a_race_is_out_of_it_and_a_race_on_the_way_does_not_end_them() {
    let mut world = new(Start::Street);
    let mark = Start::Street.slot(0).0;
    let near = planted(&mut world, mark);
    // Steps on a mark, and off again, are no race one leaves.
    puts(&mut world, mark);
    press(&mut world, acts(USE));
    holds(&mut world, UP, 40);
    assert!(own(&world).racing.is_some());
    let events = asks(&mut world, Course::Trial(0));
    assert!(events.contains(&Event::RaceLeft { seat: 0 }) && own(&world).racing.is_none(), "{events:?}");
    // A go at the race one is by hides them for as long as it takes.
    puts(&mut world, mark);
    holds(&mut world, NONE, 2);
    press(&mut world, acts(USE));
    assert_eq!(own(&world).racing.as_ref().unwrap().course, Some(near));
    holds(&mut world, UP, 60);
    assert_eq!(seen(&world, 0, "way"), 0);
    press(&mut world, acts(FLAG));
    holds(&mut world, NONE, 90);
    assert!(own(&world).is_led_to(Course::Trial(0)) && seen(&world, 0, "way") > 10);
}

#[test]
fn flags_that_are_taken_up_take_the_dots_with_them() {
    let mut world = new(Start::Street);
    let course = planted(&mut world, Start::Park.slot(0).0);
    asks(&mut world, course);
    assert!(own(&world).is_led_to(course));
    world.races.planted.clear();
    assert!(holds(&mut world, NONE, 1).contains(&Event::WayEnded { seat: 0, there: false }));
    assert!(own(&world).guide.is_none());
}

#[test]
fn dots_lie_on_the_floor_all_over_the_island_and_say_where_one_climbs() {
    let mut climbs = 0;
    for (from, start) in Start::ALL {
        for (k, trial) in trials().iter().enumerate() {
            let mut world = new(start);
            if (trial.start.at - start.slot(0).0).length() < CLOSE || k % 3 != 0 {
                continue;
            }
            asks(&mut world, Course::Trial(k as u8));
            let guide = own(&world).guide.clone().unwrap();
            assert!(guide.dots.len() < 400, "{} dots", guide.dots.len());
            for two in guide.dots.windows(2) {
                let (a, b) = (two[0].at, two[1].at);
                climbs += usize::from(two[1].by == By::Climb);
                assert!(two[1].by != By::Walk || (b - a).ground().length() < 26.0, "{from} to {}: {a:?} to {b:?}", trial.title);
                // In eighths a dot by an edge may be a hair over it.
                let floor = [(0.0, 0.0), (0.1, 0.1), (-0.1, 0.1), (0.1, -0.1), (-0.1, -0.1)].into_iter().find_map(|(x, y)| town().solids.floor(b + vec3(x, y, 3.0), 12.0));
                let floor = floor.unwrap_or_else(|| panic!("{from} to {}: {b:?} is over nothing", trial.title));
                let wet = parkour::areas::in_water(floor.at);
                assert!((floor.at.z - b.z).abs() < 0.6 || wet && b.z > floor.at.z, "{from} to {}: {b:?} over {:?}", trial.title, floor.at);
            }
        }
    }
    assert!(climbs > 10, "{climbs}");
}

#[test]
fn a_way_is_found_from_where_no_one_stands() {
    let to = trials()[0].start.at;
    for from in [vec3(-900.0, -1060.0, 0.0), vec3(1000.0, 1060.0, 0.0), vec3(5000.0, 5000.0, 900.0), vec3(0.0, 0.0, -900.0)] {
        let way = net().straight(from, to).unwrap_or_else(|| panic!("none from {from:?}"));
        assert!((way.last().unwrap().at - to).length() < 1.0);
    }
}

/// Eight who press anything, most of all what has to do with the phone, from every start.
#[test]
fn nothing_that_is_pressed_breaks_them() {
    let asked = each(&Start::ALL, |(from, start)| {
        let mut world = new(*start);
        let mut seed = start.slot(0).0.x.to_bits() | 1;
        let mut any = |below: u32| {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed % below
        };
        let mut held = [(NONE, 0_u32); SEATS];
        let mut events = Vec::new();
        for frame in 0..3000 {
            for (index, (input, left)) in held.iter_mut().enumerate() {
                if *left == 0 {
                    // Not the first all the time, so that some way is run along.
                    let out = world.seat(index).unwrap().phone.is_some();
                    let press = |act: Act| (acts(act), 2);
                    (*input, *left) = match any(if out { 14 } else { 22 }) {
                        0..=2 if out => (DOWN, 2),
                        3..=6 if out => (RIGHT, 2),
                        7..=9 if out => (A, 2),
                        10..=12 if out => press(LEDGES),
                        0 | 1 => press(PHONE),
                        2 => press(USE),
                        3 => press(FLAG),
                        4 if frame % 5 == 0 => press(HOME),
                        5 | 6 => (Input { look: (any(180) as i16 - 90, 0), up: true, ..NONE }, 4),
                        7..=9 => (Input { a: true, up: true, ..NONE }, 3 + any(20)),
                        10 => (LEFT, 10),
                        _ => (UP, 20 + any(60)),
                    };
                } else {
                    *left -= 1;
                    if *left == 0 {
                        *input = NONE;
                    }
                }
            }
            world.step_players(&held.map(|(input, _)| input), &mut events);
            world.check_invariants().unwrap_or_else(|why| panic!("{from}, frame {frame}: {why}"));
            if frame % 300 == 0 {
                (0..SEATS as u32).for_each(|index| _ = seen(&world, index, "way"));
                let text = serde_json::to_string(&world).unwrap();
                assert!(serde_json::from_str::<World>(&text).unwrap() == world, "{from}, frame {frame}");
            }
        }
        events.iter().filter(|event| matches!(event, Event::WayAsked { .. })).count()
    });
    println!("ways asked for: {asked:?}");
    assert!(asked.iter().sum::<usize>() > 60, "{asked:?}");
}
