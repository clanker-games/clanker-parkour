//! What is heard: every event has a sound that there is, feet are heard on what they are on,
//! friends from where they are and never from another place, the sounds that last, and that the
//! songs of the radio go round.

use std::collections::BTreeSet;

use engine::assets::Assets;
use engine::prelude::*;
use engine::sound::{Sounding, sounding};
use parkour::areas::{Area, underground};
use parkour::radio::{Radio, STATIONS};
use parkour::runner::Runner;
use parkour::sound::{Ground, HEARING, sea};
use parkour::town::town;
use parkour::{Event, SEATS, Start, Tuning, World};

fn played(start: Start, script: &str) -> Vec<Event> {
    let script = Script::parse_for::<World>(script).expect("a valid script");
    let run = Run::<World>::new(1, Tuning { start, ..Tuning::default() }, script);
    let mut runner = run.runner();
    runner.run_to(run.end());
    runner.events().iter().map(|event| event.event.clone()).collect()
}

fn voices(world: &World, seat: u32) -> Vec<Sounding> {
    sounding(world, seat)
}

fn voice(world: &World, seat: u32, name: &str) -> Option<Sounding> {
    voices(world, seat).into_iter().find(|voice| voice.name == name)
}

/// One of each event at a place, of the second seat.
fn each_event(at: Vec3) -> Vec<Event> {
    let seat = 1;
    let mut all = vec![
        Event::Jumped { seat, at },
        Event::Caught { seat, at, ledge: 0 },
        Event::Hopped { seat, at },
        Event::Leapt { seat, at },
        Event::Dropped { seat, at },
        Event::Vaulted { seat, at },
        Event::WallRan { seat, at, up: true },
        Event::Kicked { seat, at },
        Event::Swung { seat, at, bar: 0 },
        Event::Flew { seat, at },
        Event::Slid { seat, at },
        Event::Rolled { seat, at },
        Event::Fell { seat, at },
        Event::GotUp { seat, at },
        Event::Dived { seat, at },
        Event::WentUnder { seat, at },
        Event::Returned { seat },
        Event::Joined { seat },
        Event::Opened { seat, first: false },
        Event::Dressed { seat },
        Event::WentTo { seat, drill: 0 },
        Event::WentHome { seat },
        Event::Passed { seat, drill: 0 },
        Event::Learned { seat, drill: 0 },
        Event::HintsBack { seat },
        Event::PhoneOut { seat },
        Event::PhoneAway { seat },
        Event::Dialed { seat, station: 0 },
        Event::FlagPlanted { seat, at },
        Event::RacePlanted { seat },
        Event::FlagsUp { seat },
        Event::OnTheMark { seat },
        Event::SetOff { seat },
        Event::WentBy { seat },
        Event::Missed { seat },
        Event::Grounded { seat },
        Event::GroundRuled { seat },
        Event::RaceLeft { seat },
        Event::WayAsked { seat },
        Event::WayEnded { seat, there: true },
        Event::WayEnded { seat, there: false },
        Event::Raced { seat, steps: 600, best: true },
        Event::Raced { seat, steps: 600, best: false },
        // Of rounds of tag without the first seat, as it, as who was, and as another.
        Event::TagBegan { seat, it: 2, players: 0b1110 },
        Event::TagOn { seat: 2, players: 0b1110 },
        Event::Tagged { seat, by: Some(2), players: 0b1110 },
        Event::Tagged { seat: 2, by: Some(seat), players: 0b1110 },
        Event::Tagged { seat: 2, by: Some(3), players: 0b1110 },
        Event::Tagged { seat: 2, by: None, players: 0b1110 },
        Event::TagJoined { seat: 2, players: 0b1110 },
        Event::TagLeft { seat: 2, players: 0b1110 },
        Event::TagOver { players: 0b1110 },
    ];
    for on in [Ground::Hard, Ground::Wood, Ground::Soft, Ground::Metal, Ground::Water] {
        all.push(Event::Stepped { seat, at, on });
        all.push(Event::Landed { seat, at, speed: 40.0, on });
        all.push(Event::Landed { seat, at, speed: 160.0, on });
    }
    all
}

#[test]
fn every_event_has_a_sound_and_every_sound_is_heard() {
    let assets = Assets::of::<World>().unwrap();
    let mut heard: BTreeSet<&str> = BTreeSet::new();
    // On the island, and under it.
    for event in (0..24).flat_map(|k| each_event(vec3(k as f32 * 3.0, 0.0, if k < 12 { 0.0 } else { -130.0 }))) {
        let sound = World::sound_seat(&event, 1).unwrap_or_else(|| panic!("{event:?} is not heard"));
        assert!(assets.sound(sound).is_some(), "there is no `{sound}`, of {event:?}");
        heard.insert(sound);
        // What a body does has a place and a friend hears it; what is said to one has neither.
        let placed = World::sound_place(&event).is_some();
        let told = matches!(event, Event::Joined { .. } | Event::RacePlanted { .. } | Event::Raced { best: true, .. });
        assert_eq!(World::sound_seat(&event, 0).is_some(), placed || told, "{event:?}");
    }
    heard.extend(["wind", "sea", "gull", "bird_song_1", "bird_song_2", "bird_song_3", "bird_song_4"]);
    heard.extend(["lamp_hum", "drip_1", "drip_2", "drip_3", "far_train"]);
    heard.extend(STATIONS.map(|station| station.sound));
    let made: BTreeSet<&str> = assets.sounds().map(|sound| sound.name.as_str()).collect();
    assert_eq!(made, heard);
}

#[test]
fn a_run_is_heard_step_by_step_and_one_who_stands_is_not() {
    let steps = |events: &[Event]| events.iter().filter(|event| matches!(event, Event::Stepped { .. })).count();
    // Two seconds at a run is some six or seven steps, and more at a sprint than not many times.
    let run = steps(&played(Start::Street, "up:120"));
    let sprint = steps(&played(Start::Street, "up+sprint:120"));
    assert!((5..=12).contains(&run) && (5..=14).contains(&sprint), "{run} and {sprint} steps");
    assert_eq!(steps(&played(Start::Street, "wait:120")), 0);
    assert_eq!(steps(&played(Start::Street, "~900,0 wait:60 ~-900,0 wait:60")), 0);
}

#[test]
fn feet_are_heard_on_what_they_are_on() {
    let on = |start: Start| {
        let events = played(start, "up:60");
        let on = events.iter().find_map(|event| match event {
            Event::Stepped { on, .. } => Some(*on),
            _ => None,
        });
        on.unwrap_or_else(|| panic!("no step at {start:?}"))
    };
    assert_eq!(on(Start::Street), Ground::Hard);
    assert_eq!(on(Start::Wood), Ground::Soft);
    assert_eq!(on(Start::Park), Ground::Soft);
    let has = |ground: Ground| town().under.contains(&ground);
    assert!(has(Ground::Hard) && has(Ground::Wood) && has(Ground::Soft) && has(Ground::Metal));
    assert_eq!(town().under.len(), town().parts.iter().filter(|part| part.hard).count());
}

/// Out over the sea and in.
#[test]
fn water_splashes() {
    let mut world = World::new(1, Tuning { start: Start::Harbor, ..Tuning::default() });
    let mut events = Vec::new();
    world.seats[0].as_mut().unwrap().here = true;
    world.seats[0].as_mut().unwrap().runner = Runner::new(vec3(-860.0, 0.0, 30.0), 0.0);
    for _ in 0..200 {
        world.step_players(&[Input::NONE; SEATS], &mut events);
    }
    assert!(events.iter().any(|event| matches!(event, Event::Landed { on: Ground::Water, .. })), "{events:?}");
}

#[test]
fn a_friend_is_heard_from_their_side_and_not_from_another_place() {
    let mut world = World::new(1, Tuning { start: Start::Street, ..Tuning::default() });
    world.step_players(&[Input { up: true, ..Input::NONE }; SEATS], &mut Vec::new());
    let listener = world.listener(0).unwrap();
    let ear = vec3(listener.at[0], listener.at[1], listener.at[2]);
    let heard_at = |at: [f32; 3]| engine::sound::heard_from(Some(listener), Some(at), HEARING);
    let heard = |at: Vec3| heard_at(at.into());
    // The first looks along x, so y is to the right.
    let (left, right) = (heard(ear + vec3(0.0, -60.0, 0.0)), heard(ear + vec3(0.0, 60.0, 0.0)));
    assert!(left.pan < -0.5 && right.pan > 0.5, "{left:?} {right:?}");
    assert!(heard(ear + vec3(200.0, 0.0, 0.0)).level < 0.3 && left.level > 0.8);

    // One at a training place, whose floor is where the street is, is not heard in the street.
    let mut there = world.clone();
    let events = |world: &mut World| {
        let mut events = Vec::new();
        for _ in 0..60 {
            world.step_players(&[Input::NONE, Input { up: true, ..Input::NONE }, Input::NONE, Input::NONE], &mut events);
        }
        events.into_iter().filter_map(|event| World::sound_place(&event)).collect::<Vec<_>>()
    };
    let near = events(&mut world);
    assert!(!near.is_empty() && near.iter().all(|at| heard_at(*at).level > 0.2));
    there.seats[1].as_mut().unwrap().run = Some(parkour::drill::Run { drill: 0, ..Default::default() });
    let far = events(&mut there);
    assert!(far.iter().all(|at| heard_at(*at).level == 0.0), "{far:?}");
}

#[test]
fn the_sea_is_at_the_shore_and_not_in_the_middle_of_the_town() {
    let harbor = Area::Harbor.at().at_height(20.0);
    assert!(sea(harbor).is_some());
    assert_eq!(sea(vec3(0.0, 0.0, 10.0)), None);
    // It is to the side the water is on.
    let at = sea(vec3(-780.0, 0.0, 10.0)).unwrap();
    assert!(at.x < -780.0);
}

#[test]
fn nothing_of_the_island_is_heard_down_in_the_underground() {
    // The harbor's quay is right over a part of it.
    let run = Run::<World>::new(1, Tuning { start: Start::Underground, ..Tuning::default() }, Script::parse_for::<World>("wait:900").unwrap());
    let mut runner = run.runner();
    for frame in (30..run.end()).step_by(30) {
        runner.run_to(frame);
        let heard = voices(runner.state(), 0);
        assert!(heard.iter().all(|voice| !["sea", "gull"].contains(&voice.name) && !voice.name.starts_with("bird_song")), "{frame}: {heard:?}");
    }
}

#[test]
fn the_wind_is_heard_in_a_long_fall_alone_and_the_birds_sing_by_turns() {
    let mut world = World::new(1, Tuning { start: Start::Wood, ..Tuning::default() });
    let mut at = |vel: Vec3| {
        world.seats[0].as_mut().unwrap().runner.vel = vel;
        voice(&world, 0, "wind").map_or(0.0, |voice| voice.heard.level)
    };
    // Standing, at a sprint, down from a jump on the level, and off a high roof.
    assert_eq!([Vec3::ZERO, vec3(90.0, 0.0, 0.0), vec3(60.0, 0.0, -57.0)].map(&mut at), [0.0; 3]);
    assert!(at(vec3(0.0, 0.0, -200.0)) > 0.8);
    let mut sung = BTreeSet::new();
    let mut quiet = 0;
    for tick in 0..6000 {
        world.tick = tick;
        let birds: Vec<&str> = voices(&world, 0).iter().map(|voice| voice.name).filter(|name| name.starts_with("bird")).collect();
        quiet += u32::from(birds.is_empty());
        sung.extend(birds);
    }
    assert!(sung.len() >= 3 && quiet > 1000, "{sung:?}, {quiet} steps with none");
}

#[test]
fn friends_on_one_station_hear_one_bar_of_it() {
    let mut world = World::new(1, Tuning::default());
    for _ in 0..500 {
        world.step_players(&[Input::NONE; SEATS], &mut Vec::new());
    }
    // One who never touched the dial has the first station on.
    let on = |world: &World| voices(world, 1).iter().filter(|voice| voice.name.starts_with("radio")).map(|voice| voice.name).collect::<Vec<_>>();
    assert_eq!(on(&world), ["radio_lofi"]);
    world.seats[1].as_mut().unwrap().radio.on = 0;
    for (k, station) in STATIONS.iter().enumerate() {
        for seat in [0, 2] {
            world.seats[seat].as_mut().unwrap().radio = Radio { on: k as u8 + 1, loud: 10 };
        }
        let (one, other) = (voice(&world, 0, station.sound).unwrap(), voice(&world, 2, station.sound).unwrap());
        assert_eq!((one.since, one.heard.pan), (500, 0.0));
        assert_eq!((one.since, one.heard.level), (other.since, other.heard.level));
        assert!(on(&world).is_empty());
    }
}

/// Feet ring in the tunnels, and what else is heard there is quieter than they are: a friend is
/// heard over all of it. There is no wind, which the owner had bad on the ground twice.
#[test]
fn the_underground_is_heard_and_is_quieter_than_feet() {
    let assets = Assets::of::<World>().unwrap();
    let sound = |name: &str| assets.sound(name).unwrap().sound();
    let loud = |name: &str| sound(name).loud_db().unwrap();
    let step = |z: f32, k: u32| World::sound_seat(&Event::Stepped { seat: 0, at: vec3(k as f32 * 2.9, 0.0, z), on: Ground::Hard }, 0).unwrap();
    for k in 0..12 {
        let under = step(-130.0, k);
        let over = under.replace("deep", "soft");
        assert!(under.starts_with("step_deep") && step(0.0, k).starts_with("step_soft"));
        let over = over.as_str();
        // The same shoe, no louder to speak of, and heard for longer.
        assert!((loud(over) - loud(under)).abs() < 2.0, "{over}: {} and {under}: {}", loud(over), loud(under));
        assert!(sound(under).seconds() > sound(over).seconds() + 0.3);
    }
    let foot = loud("step_deep_1");
    for name in ["lamp_hum", "drip_1", "drip_2", "drip_3", "far_train"] {
        println!("{name}: {:.1} of {foot:.1}, steep {:.4}, half {:?}", loud(name), steep(name), sound(name).makeup().half_hz);
        assert!(loud(name) < foot - 4.0, "{name}: {} and a step {foot}", loud(name));
        assert!(steep(name) < 0.022, "{name}: {}", steep(name));
    }

    // One who stands in the hall, by a pool, and over the street.
    let mut world = World::new(1, Tuning { start: Start::Underground, ..Tuning::default() });
    let mut names = |at: Vec3| {
        world.seats[0].as_mut().unwrap().runner.pos = at;
        let mut names = BTreeSet::new();
        for tick in 0..3600 {
            world.tick = tick;
            let voices = voices(&world, 0);
            assert!(voices.iter().all(|voice| voice.name != "wind" || voice.heard.level == 0.0));
            names.extend(voices.iter().filter(|voice| voice.heard.level > 0.02).map(|voice| voice.name));
        }
        names
    };
    let pool = underground::drips()[0];
    let lamp = underground::lamps()[0].at;
    assert!(names(pool).iter().any(|name| name.starts_with("drip")) && names(pool).contains("far_train"));
    assert!(names(lamp).contains("lamp_hum"));
    let street = names(vec3(0.0, 0.0, 0.0));
    assert!(!street.iter().any(|name| ["lamp_hum", "far_train"].contains(name) || name.starts_with("drip")), "{street:?}");
}

/// The owner had the first of these all hiss and far too loud.
#[test]
fn what_goes_round_under_the_game_is_quieter_than_a_landing_and_does_not_hiss() {
    let assets = Assets::of::<World>().unwrap();
    let sound = |name: &str| assets.sound(name).unwrap().sound();
    // What goes on under all else is under the loudest a body does alone, a fall from far up.
    let land = sound("land_heavy").loud_db().unwrap();
    for name in ["wind", "sea"] {
        let own = sound(name);
        assert!(own.loud_db().unwrap() < land, "{name}: {:?} and a landing {land}", own.loud_db());
        assert!(own.makeup().half_hz.unwrap() < 1200.0, "{name}: {:?}", own.makeup().half_hz);
        // It comes round without a click: the step from its end to its start is one like others.
        let samples = &own.samples;
        let usual = samples.windows(2).map(|two| (two[1] - two[0]).abs()).fold(0.0f32, f32::max);
        assert!((samples[0] - samples[samples.len() - 1]).abs() <= usual, "{name}");
    }
}

/// The owner had steps too loud and a click as hands took an edge: both are to stay under the rest.
#[test]
fn steps_and_hands_on_an_edge_are_quiet_and_have_no_click() {
    let assets = Assets::of::<World>().unwrap();
    let sound = |name: &str| assets.sound(name).unwrap().sound();
    let at = Vec3::ZERO;
    let step = |on| World::sound_seat(&Event::Stepped { seat: 0, at, on }, 0).unwrap();
    // The same shoe on all that is dry.
    for on in [Ground::Hard, Ground::Wood, Ground::Metal] {
        assert_eq!(step(on), step(Ground::Soft));
    }
    let land = sound("land_1").loud_db().unwrap();
    for name in [step(Ground::Soft), step(Ground::Water), "catch", "leap"] {
        assert!(sound(name).loud_db().unwrap() < land - 5.0, "{name}: {:?} and a landing {land}", sound(name).loud_db());
    }
    // And from ledge to ledge there is no air, which the owner heard as wind.
    for name in ["catch", "leap"] {
        let half = sound(name).makeup().half_hz;
        assert!(half.unwrap() < 500.0, "{name}: {half:?}");
    }
}

/// How steep a sound is: the share of it that is in the step from one sample to the next. The steps
/// and landings of noise that the owner heard as clicks had 0.03 and up, a step on stone 0.7, and
/// none that they called good has 0.02.
fn steep(name: &str) -> f32 {
    let samples = &Assets::of::<World>().unwrap().sound(name).unwrap().sound().samples;
    let steps: f32 = samples.windows(2).map(|two| (two[1] - two[0]).powi(2)).sum();
    steps / samples.iter().map(|one| one * one).sum::<f32>()
}

/// "The drop onto the ground sound is still a click noise": nothing feet, hands or a body meet
/// has one, on any ground and from any height.
#[test]
fn nothing_a_body_meets_clicks() {
    let at = |k: u32| vec3(k as f32 * 2.9, 0.0, if k < 12 { 0.0 } else { -130.0 });
    let mut names = Vec::new();
    for on in [Ground::Hard, Ground::Wood, Ground::Soft, Ground::Metal] {
        for k in 0..24 {
            let at = at(k);
            let events = [
                Event::Stepped { seat: 0, at, on }, Event::Landed { seat: 0, at, speed: 57.0, on }, Event::Landed { seat: 0, at, speed: 150.0, on },
                Event::Jumped { seat: 0, at }, Event::Caught { seat: 0, at, ledge: 0 }, Event::Leapt { seat: 0, at }, Event::Hopped { seat: 0, at },
                Event::WallRan { seat: 0, at, up: false }, Event::Kicked { seat: 0, at }, Event::Swung { seat: 0, at, bar: 0 }, Event::Vaulted { seat: 0, at },
                Event::Slid { seat: 0, at }, Event::Rolled { seat: 0, at }, Event::Fell { seat: 0, at }, Event::GotUp { seat: 0, at }, Event::WentUnder { seat: 0, at },
            ];
            names.extend(events.iter().filter_map(|event| World::sound_seat(event, 0)));
        }
    }
    names.sort_unstable();
    names.dedup();
    assert!(names.len() > 18 && ["land_1", "land_2", "land_heavy", "on_wall", "tumble"].iter().all(|name| names.contains(name)), "{names:?}");
    for name in names {
        assert!(steep(name) < 0.022, "{name}: {}", steep(name));
    }
}

/// The owner's word: up over an edge is not heard, and a slide only as it begins.
#[test]
fn a_climb_is_silent_and_a_slide_has_no_scrape() {
    assert_eq!(World::sound_seat(&Event::Climbed { seat: 0, at: Vec3::ZERO, ledge: 0 }, 0), None);
    let script = Script::parse_for::<World>("up+sprint:70 up+drop:20").unwrap();
    let mut runner = Run::<World>::new(1, Tuning { start: Start::Street, ..Tuning::default() }, script).runner();
    runner.run_to(90);
    let world = runner.state();
    assert!(matches!(world.seats[0].as_ref().unwrap().runner.mode, parkour::runner::Mode::Slide { .. }));
    let on: Vec<_> = voices(world, 0).into_iter().filter(|voice| voice.heard.level > 0.0).map(|voice| voice.name).collect();
    assert!(on.iter().all(|name| ["radio_lofi", "sea", "gull"].contains(name) || name.starts_with("bird_song")), "{on:?}");
}

/// A song that is cut in a wave clicks each time round.
#[test]
fn the_songs_go_round_and_are_as_loud_as_one_another() {
    let assets = Assets::of::<World>().unwrap();
    let mut loud = Vec::new();
    for station in STATIONS {
        let sound = assets.sound(station.sound).unwrap().sound();
        let samples = &sound.samples;
        let seconds = samples.len() as f32 / sound.rate as f32;
        assert!((40.0..90.0).contains(&seconds), "{}: {seconds} s", station.name);
        let peak = samples.iter().fold(0.0f32, |peak, x| peak.max(x.abs()));
        assert!((0.2..0.95).contains(&peak), "{}: a peak of {peak}", station.name);
        // From its last sample to its first is a step like any other round there.
        let step = (samples[0] - samples[samples.len() - 1]).abs();
        let usual = samples.windows(2).map(|two| (two[1] - two[0]).abs()).fold(0.0f32, f32::max);
        assert!(step <= usual * 0.6, "{}: a step of {step}, and none over {usual}", station.name);
        // And nowhere is it silent, its end and its start among them.
        let part = sound.rate as usize / 2;
        for (k, half) in samples.chunks_exact(part).enumerate() {
            let power = half.iter().map(|x| x * x).sum::<f32>() / part as f32;
            assert!(power > 1e-5, "{}: silent at {} s", station.name, k as f32 / 2.0);
        }
        // Over the whole song, with less of what is under 250 Hz, as an ear has it.
        let keep = 1.0 / (1.0 + std::f32::consts::TAU * 250.0 / sound.rate as f32);
        let (mut high, mut last, mut sum) = (0.0, 0.0, 0.0f64);
        for &x in samples.iter() {
            high = keep * (high + x - last);
            last = x;
            sum += f64::from(high * high);
        }
        loud.push((sum / samples.len() as f64) as f32);
    }
    let (least, most) = loud.iter().fold((f32::MAX, 0.0f32), |(least, most), x| (least.min(*x), most.max(*x)));
    // Six decibels.
    assert!(most / least < 4.0, "{loud:?}");
}
