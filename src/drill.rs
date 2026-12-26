//! The training places the computer at home sends one to, and how a time in one goes.
//!
//! Each is a [`Level`]: a town of its own, far from the island and no part of it, with
//! [`Stage`]s one after another, each a thing to do from a pad to a goal. What is said at
//! each is a step of an engine's `Lesson` over the [`Seat`], in [`LESSONS`], which moves on
//! when the runner stands at the goal and got there by the move. One who falls, or gets
//! there some other way, is back at the pad at once. `src/drills.rs` builds them.
//!
//! A level is worked out the first time anyone goes there, the same for everyone, and is in
//! no state, as the town is. So is the ghost that shows each stage: a runner by the game's
//! own steps, moved by [`Stage::play`], as a list of bodies. The state has a [`Run`].

use std::sync::OnceLock;

use engine::lessons::Lessons;
use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::build::{Maker, Span};
use crate::figure::Joints;
use crate::gait::Gait;
use crate::runner::{Did, Mode, Place, Runner, Want};
use crate::town::{Part, Town, town};
use crate::{Event, Seat, Tuning, drills};

/// How many there are.
pub const COUNT: usize = 12;
/// A bit for each is kept in 16.
const _: () = assert!(COUNT <= 16);

/// How long one stands at a goal that they got to some other way before they are put back.
const WRONG: u32 = 24;
/// How long the word on that is shown.
const SAID: u32 = 200;
/// How far a ghost waits after it is done, and how long before the first time.
const RESTS: u32 = 50;
const FIRST: u32 = 30;
/// How long a ghost may take over a stage.
const LONGEST: u32 = 1200;

/// What a runner has done, a bit for each.
pub mod did {
    pub const JUMP: u32 = 1;
    /// Hands on an edge, or up over one.
    pub const LEDGE: u32 = 1 << 1;
    pub const HOP: u32 = 1 << 2;
    pub const DROP: u32 = 1 << 3;
    pub const VAULT: u32 = 1 << 4;
    pub const UP: u32 = 1 << 5;
    pub const ALONG: u32 = 1 << 6;
    pub const KICK: u32 = 1 << 7;
    pub const SWING: u32 = 1 << 8;
    pub const SLIDE: u32 = 1 << 9;
    pub const ROLL: u32 = 1 << 10;
    pub const DIVE: u32 = 1 << 11;
    pub const UNDER: u32 = 1 << 12;
    pub const SPRINT: u32 = 1 << 13;

    /// What is said to one who did without: "with ...".
    pub const WORDS: [(u32, &str); 14] = [
        (JUMP, "a jump"), (LEDGE, "your hands on the edge"), (HOP, "a hop from edge to edge"), (DROP, "a drop from the edge"),
        (VAULT, "a vault"), (UP, "a run up the wall"), (ALONG, "a run along the wall"), (KICK, "a jump off the wall"),
        (SWING, "a swing on the bar"), (SLIDE, "a slide"), (ROLL, "a roll as you land"), (DIVE, "a dive"),
        (UNDER, "a way under the bar"), (SPRINT, "a sprint"),
    ];
}

/// One thing to do.
pub struct Stage {
    /// Where one starts it, on the ground. All go to the x of the level.
    pub pad: Vec3,
    /// Where one is done: x and y from and to, and how high its ground is.
    pub goal: (Span, Span, f32),
    /// What it has to be done by, all of it.
    pub needs: u32,
    /// How low is a fall.
    pub low: f32,
    /// How it is done, by the runner and the steps since the pad.
    pub play: fn(&Runner, u32) -> Want,
    /// The one who shows it, a body for every second step.
    pub ghost: Vec<Joints>,
}

impl Stage {
    /// Whether feet at `at` are at the goal.
    pub fn is_goal(&self, at: Vec3) -> bool {
        let (x, y, z) = self.goal;
        (x.0..=x.1).contains(&at.x) && (y.0..=y.1).contains(&at.y) && (at.z - z).abs() < 3.0
    }

    pub fn middle(&self) -> Vec3 {
        let (x, y, z) = self.goal;
        vec3((x.0 + x.1) / 2.0, (y.0 + y.1) / 2.0, z)
    }

    /// The body of the one who shows it, `since` steps after the stage began.
    pub fn shown(&self, since: u32) -> Option<&Joints> {
        let round = self.ghost.len() as u32 * 2 + RESTS;
        let step = since.checked_sub(FIRST)? % round;
        self.ghost.get(step as usize / 2)
    }
}

/// A place to learn something in.
pub struct Level {
    pub town: Town,
    pub stages: Vec<Stage>,
}

impl Level {
    pub fn place(&self) -> Place<'_> {
        Place { solids: &self.town.solids, ledges: &self.town.ledges, wet: |_| false }
    }

    fn new(build: fn(&mut Setter)) -> Level {
        let mut parts: Vec<Part> = Vec::new();
        let mut stages = Vec::new();
        build(&mut Setter { make: Maker { parts: &mut parts, at: Vec3::ZERO, flip: 1.0, tag: "drill" }, stages: &mut stages });
        let mut level = Level { town: Town::from_parts(parts, Vec::new()), stages };
        let moves = Tuning::default().moves;
        for k in 0..level.stages.len() {
            let ghost = plays(&level, k, |runner, step| (level.stages[k].play)(runner, step), &moves).ghost;
            level.stages[k].ghost = ghost;
        }
        level
    }
}

/// What came of one go at a stage.
pub struct Go {
    pub done: bool,
    pub did: u32,
    pub steps: u32,
    pub ghost: Vec<Joints>,
    pub end: Runner,
}

/// Goes at stage `k` of a level by what `want` holds.
pub fn plays(level: &Level, k: usize, mut want: impl FnMut(&Runner, u32) -> Want, moves: &crate::runner::Moves) -> Go {
    let stage = &level.stages[k];
    let place = level.place();
    let mut runner = Runner::new(stage.pad, 0.0);
    let mut gait = Gait::new(&runner, place);
    let (mut all, mut ghost, mut events) = (0, Vec::new(), Vec::new());
    // Stands on for a little at the goal, so one sees where it ended.
    let mut stood = 0;
    for step in 0..LONGEST {
        if step % 2 == 0 {
            ghost.push(Joints::of(&gait.shown, &gait.frame(&runner)));
        }
        let there = runner.mode == Mode::Ground && stage.is_goal(runner.pos) && all & stage.needs == stage.needs;
        stood += u32::from(there || stood > 0);
        if stood > 24 || runner.pos.z < stage.low {
            return Go { done: stood > 0, did: all, steps: step, ghost, end: runner };
        }
        let want = if stood > 0 { Want::default() } else { want(&runner, step) };
        runner.step(place, moves, want, &mut events);
        gait.step(&runner, place);
        for one in events.drain(..) {
            all |= bit(one);
        }
        if runner.rush > SPRINTS {
            all |= did::SPRINT;
        }
    }
    Go { done: false, did: all, steps: LONGEST, ghost, end: runner }
}

/// How near all of a sprint counts as one.
const SPRINTS: f32 = 0.5;

fn bit(one: Did) -> u32 {
    match one {
        Did::Jumped => did::JUMP,
        Did::Caught { .. } | Did::Climbed { .. } => did::LEDGE,
        Did::Hopped => did::HOP,
        Did::Dropped => did::DROP,
        Did::Vaulted => did::VAULT,
        Did::WallRan { up: true } => did::UP,
        Did::WallRan { up: false } => did::ALONG,
        Did::Kicked => did::KICK,
        Did::Swung { .. } | Did::Flew => did::SWING,
        Did::Slid => did::SLIDE,
        Did::Rolled => did::ROLL,
        Did::Dived => did::DIVE,
        Did::WentUnder => did::UNDER,
        Did::Landed { .. } | Did::Leapt | Did::Fell | Did::GotUp => 0,
    }
}

/// Builds a level: its parts, and its stages in their order.
pub struct Setter<'a> {
    pub make: Maker<'a>,
    stages: &'a mut Vec<Stage>,
}

impl Setter<'_> {
    pub fn stage(&mut self, pad: Vec3, goal: (Span, Span, f32), needs: u32, play: fn(&Runner, u32) -> Want) {
        let low = pad.z.min(goal.2) - 26.0;
        self.stages.push(Stage { pad, goal, needs, low, play, ghost: Vec::new() });
    }
}

/// The level of a drill, worked out once.
pub fn level(drill: u8) -> &'static Level {
    static LEVELS: [OnceLock<Level>; COUNT] = [const { OnceLock::new() }; COUNT];
    let k = usize::from(drill) % COUNT;
    LEVELS[k].get_or_init(|| Level::new(drills::BUILD[k]))
}

/// What stands round one who is at a drill, or at none and in the town.
pub fn town_of(drill: Option<u8>) -> &'static Town {
    drill.map_or_else(town, |drill| &level(drill).town)
}

pub fn place_of(drill: Option<u8>) -> Place<'static> {
    drill.map_or_else(|| town().place(), |drill| level(drill).place())
}

/// How one gets on in a training place.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Run {
    pub drill: u8,
    pub lessons: Lessons,
    /// What was done since the pad, a bit each, and the steps since then.
    pub did: u32,
    pub since: u32,
    /// Steps stood at a goal that was got to some other way.
    pub wrong: u32,
    /// What was missing the last time, and the steps that is still said for.
    pub missed: u32,
    pub said: u32,
    /// Steps since all of it was done.
    pub done: Option<u32>,
}

impl Run {
    fn new(drill: u8) -> Run {
        let mut lessons = Lessons::default();
        lessons.replay(LESSONS[usize::from(drill)].name);
        Run { drill, lessons, ..Run::default() }
    }

    /// The one lesson that is on here.
    pub fn lesson(&self) -> &'static [Lesson<Seat>] {
        let k = usize::from(self.drill);
        &LESSONS[k..=k]
    }

    /// The stage one is at, the last once all is done.
    pub fn at(&self) -> usize {
        self.lessons.now(self.lesson()).map_or(level(self.drill).stages.len() - 1, |now| now.index)
    }

    pub fn stage(&self) -> &'static Stage {
        &level(self.drill).stages[self.at()]
    }
}

/// Whether one stands at the goal of a stage, and got there as was asked.
fn past<const DRILL: u8, const STAGE: usize>(seat: &Seat) -> bool {
    let Some(run) = &seat.run else {
        return false;
    };
    let stage = &level(DRILL).stages[STAGE];
    seat.runner.mode == Mode::Ground && stage.is_goal(seat.runner.pos) && run.did & stage.needs == stage.needs
}

type Step = LessonStep<Seat>;

macro_rules! lessons {
    ($($drill:literal $lesson:literal { $($stage:literal $step:literal $text:literal)* })*) => {
        /// What is said at each stage, a lesson for each drill.
        pub const LESSONS: &[Lesson<Seat>] = &[$(
            Lesson::new($lesson, |seat| seat.run.as_ref().is_some_and(|run| run.drill == $drill), &[$(
                Step::new($step, $text, past::<$drill, $stage>),
            )*]),
        )*];
    };
}

lessons! {
    0 "drill_run" {
        0 "run_to_the_gold" "Look around, then run to the gold square. Gold is where to go, and what to use."
        1 "run_the_beam" "Over the beam. Small steps to the side keep you on it."
        2 "run_a_jump" "{a} jumps, and on a keyboard the space bar does as well. Over the gap."
        3 "run_a_long_jump" "A run makes a jump go further. Run up, and press {a} right at the edge."
        4 "run_up_the_boxes" "A jump gets your feet on what is as high as your waist. Up the boxes."
    }
    1 "drill_ledge" {
        0 "ledge_climb" "Too high for your feet. Jump at it: your hands catch the edge by themselves. {a} climbs up."
        1 "ledge_gap" "Too far for your feet as well. Jump, and let your hands take the far edge."
        2 "ledge_drop" "Press {drop} right at an edge, and you let yourself down to hang from it. {drop} again lets go."
    }
    2 "drill_climb" {
        0 "climb_hop" "Catch the lowest edge. While you hang, {a} hops up to the next one."
        1 "climb_along" "Turn to the wall on your left, catch the gold edge, and hold to the side to go along it over the gap."
        2 "climb_corner" "Hands go round corners too. Catch the edge ahead, go round to the far side, and let go with {drop}."
    }
    3 "drill_sprint" {
        0 "sprint_hold" "Hold {sprint} while you run. It never runs out."
        1 "sprint_jump" "Every jump keeps your speed. This gap wants a sprint."
        2 "sprint_two" "Two in a row. Keep holding {sprint}, and it is there again as you land."
    }
    4 "drill_vault" {
        0 "vault_low" "Run straight at the low walls. You go over them by yourself, and keep your speed."
        1 "vault_high" "A higher one wants a press: {a} as you get to it."
        2 "vault_off" "Press {a} again while your hand is on the wall, and you jump off it, over the gap."
    }
    5 "drill_slide" {
        0 "slide_under" "Press {drop} at a run, and hold it: you slide under anything a meter up."
        1 "slide_long" "Hold it for longer to get under both."
        2 "slide_jump" "{a} jumps right out of a slide. Under, and over the gap."
    }
    6 "drill_wall" {
        0 "wall_up" "Run straight at the wall, jump, and keep {a} held. Your feet go up it, and your hands take the edge."
        1 "wall_along" "Run at the gold wall at a slant, jump, and keep {a} held: you run along it, over the gap."
        2 "wall_kick" "Along the wall again, and press {a} anew to jump off it, to the right."
    }
    7 "drill_swing" {
        0 "swing_one" "Jump at the bar. Your hands catch it. Swing, and press {a} on the way up to let go."
        1 "swing_two" "From one bar to the next. Let go of the first the same way."
    }
    8 "drill_fall" {
        0 "fall_free" "Seven meters down cost nothing. Run off the edge."
        1 "fall_roll" "Further than that wants a roll: press {drop} just before your feet touch the ground."
        2 "fall_catch" "Hands hold however fast you fall. Run off with no jump, keep on, and they take the edge over there."
    }
    9 "drill_dive" {
        0 "dive_slot" "Run, jump, and press {sprint} in the air: head first through the slot. {drop} just before you land rolls you out of it."
        1 "dive_two" "Two slots, one after the other. Roll out of the first, and go again."
    }
    10 "drill_under" {
        0 "under_one" "Jump at the bar, and press {drop} as it comes near: your feet go first, under it and through."
        1 "under_two" "And two in a row. It gives you speed, so the second comes sooner."
    }
    11 "drill_all" {
        0 "all_vault_and_slide" "Now all together. Sprint, over the wall, over the gap, and slide under the gate."
        1 "all_wall" "Along the gold wall, over the gap."
        2 "all_swing_and_dive" "Swing over on the bar, then dive through the slot and roll out."
        3 "all_roll" "And down, with a roll. Then the island is yours."
    }
}

/// What the computer says of each: its name, and what one learns there.
pub const ABOUT: [(&str, &str); COUNT] = [
    ("Run and jump", "Your feet: running, a beam, gaps, and how high a jump gets you."),
    ("Ledges", "Hands catch edges by themselves. Climb up, reach the far side of a gap, and let yourself down."),
    ("Climbing", "Up a wall from edge to edge, along one over nothing, and round its corners."),
    ("Sprint", "Hold {sprint} for speed that never runs out, and jump the gaps that want it."),
    ("Vaults", "Over low walls in one run, and off the top of one into a longer jump."),
    ("Slides", "Hold {drop} at a run to go under things, and jump out of it."),
    ("Wall runs", "Hold {a} at a wall to run up it or along it, and jump off again."),
    ("Bar swings", "Catch a bar, swing, let go at the right time, and on to the next."),
    ("Falls and rolls", "How far is too far, the roll that makes it twice as far, and the edge that saves you."),
    ("The dive", "{sprint} in the air goes head first, through gaps no jump fits. Land it with a roll."),
    ("The underbar", "{drop} at a bar goes under it feet first, over what is below, and out with more speed."),
    ("All of it", "One line with everything in it. Take it slowly, then take it at a sprint."),
];

/// The drills one has been through, a bit for each, by their names and back, for a save that
/// outlives a new one between two others.
pub fn names(learnt: u16) -> Vec<String> {
    (LESSONS.iter().enumerate()).filter(|(k, _)| learnt >> k & 1 == 1).map(|(_, lesson)| lesson.name.to_string()).collect()
}

pub fn learnt(names: &[String]) -> u16 {
    (LESSONS.iter().enumerate()).filter(|(_, lesson)| names.iter().any(|name| name == lesson.name)).fold(0, |all, (k, _)| all | 1 << k)
}

impl Seat {
    /// The drill they are at.
    pub fn drill(&self) -> Option<u8> {
        self.run.as_ref().map(|run| run.drill)
    }

    /// Sends them to a drill, to its first pad.
    pub(crate) fn go_to(&mut self, drill: u8, index: usize) {
        self.run = Some(Run::new(drill));
        self.no_race();
        self.back_at_the_pad(index);
        self.flash = crate::FLASH;
    }

    /// Puts them back where the stage they are at begins.
    fn back_at_the_pad(&mut self, index: usize) {
        let Some(run) = &mut self.run else {
            return;
        };
        let pad = run.stage().pad;
        (run.did, run.since, run.wrong) = (0, 0, 0);
        // Friends start side by side.
        let at = pad + vec3(0.0, (index as f32 - 1.5) * 4.0, 0.0);
        self.put(at, 0.0);
    }

    /// Puts them back, and says why.
    pub(crate) fn once_more(&mut self, index: usize, missed: u32) {
        self.back_at_the_pad(index);
        if let Some(run) = &mut self.run {
            (run.missed, run.said) = (missed, SAID);
        }
        self.flash = self.flash.max(crate::FLASH / 2);
    }

    /// A step in a training place, after the runner's own, which did `did`.
    pub(crate) fn drills(&mut self, index: usize, all: &[Did], events: &mut Vec<Event>) {
        let Some(run) = &mut self.run else {
            return;
        };
        let id = index as u32;
        run.did |= all.iter().fold(0, |all, one| all | bit(*one));
        if self.runner.rush > SPRINTS {
            run.did |= did::SPRINT;
        }
        run.since = run.since.saturating_add(1);
        run.said = run.said.saturating_sub(1);
        let (was, lesson) = (run.at(), run.lesson());
        if let Some(done) = &mut run.done {
            *done = done.saturating_add(1);
        } else {
            Lessons::step_in(self, lesson, |seat| &mut seat.run.as_mut().expect("they are at one").lessons);
        }
        let run = self.run.as_mut().expect("they are at one");
        if run.done.is_none() && run.lessons.finished(&lesson[0]) {
            run.done = Some(0);
            (run.said, run.wrong) = (0, 0);
            self.learnt |= 1 << run.drill;
            events.push(Event::Learned { seat: id, drill: u32::from(run.drill) });
        } else if run.done.is_none() && run.at() != was {
            events.push(Event::Passed { seat: id, drill: u32::from(run.drill) });
            (run.did, run.since, run.wrong, run.said) = (0, 0, 0, 0);
        }
        let run = self.run.as_mut().expect("they are at one");
        let stage = run.stage();
        if self.runner.pos.z < stage.low {
            self.once_more(index, 0);
            events.push(Event::Returned { seat: id });
            return;
        }
        // There, but not by the move: it is shown once more.
        let there = run.done.is_none() && self.runner.mode == Mode::Ground && stage.is_goal(self.runner.pos);
        run.wrong = if there { run.wrong + 1 } else { 0 };
        if run.wrong >= WRONG {
            let missed = stage.needs & !run.did;
            self.once_more(index, missed);
            events.push(Event::Returned { seat: id });
        }
    }
}

/// What is round a training place and moves, clouds over and under it, and the mark over the
/// goal of the one who looks with the ghost that shows the way.
pub fn draw(d: &mut DrawList, drill: u8, run: Option<&Run>, tick: u32) {
    let time = tick as f32 / 60.0;
    let mut rng = Rng::new(40 + u64::from(drill));
    for k in 0..22 {
        let x = (rng.range_f32(-900.0, 1300.0) + time * 1.4 + 900.0).rem_euclid(2200.0) - 900.0;
        // Most are under it, and a few far over it and to the sides.
        let high = k % 4 == 3;
        let y = rng.range_f32(-620.0, 620.0) + if high { 340.0 * (k as f32 / 4.0 - 2.5).signum() } else { 0.0 };
        let z = if high { rng.range_f32(120.0, 260.0) } else { rng.range_f32(-330.0, -200.0) };
        let scale = rng.range_f32(1.0, 2.2);
        d.solid(if k % 2 == 0 { "cloud_a" } else { "cloud_b" }, vec3(x, y, z)).turn(k as f32).scale(scale).no_shadow().tag("cloud", k);
    }
    let Some(run) = run.filter(|run| run.done.is_none()) else {
        return;
    };
    let stage = run.stage();
    let (x, y, z) = stage.goal;
    // A frame on the ground, and an arrow over it that nods.
    let gold = crate::town::paint::GOLD;
    let (middle, wide) = (stage.middle(), vec2(x.1 - x.0, y.1 - y.0));
    for (at, size) in [
        (vec2(middle.x, y.0 + 0.6), vec2(wide.x, 1.2)), (vec2(middle.x, y.1 - 0.6), vec2(wide.x, 1.2)),
        (vec2(x.0 + 0.6, middle.y), vec2(1.2, wide.y - 2.4)), (vec2(x.1 - 0.6, middle.y), vec2(1.2, wide.y - 2.4)),
    ] {
        d.block(at.at_height(z + 0.15), size.at_height(0.3), gold).no_shadow().shine(0.8).tag("goal", 0);
    }
    // Never far under the pad, or one who looks from up there would not see it.
    arrow(d, middle.ground().at_height((z + 20.0).max(stage.pad.z + 6.0)), tick, "goal");
    if let Some(joints) = stage.shown(run.since) {
        crate::figure::ghost(d, joints);
    }
}

/// An arrow that points down at `at` and nods and turns.
pub fn arrow(d: &mut DrawList, at: Vec3, tick: u32, tag: &'static str) {
    arrow_of(d, at, tick, (crate::town::paint::GOLD, 1.0), tag);
}

/// The same in a color, and larger.
pub fn arrow_of(d: &mut DrawList, at: Vec3, tick: u32, (color, scale): (Color, f32), tag: &'static str) {
    let (sin, _) = trig::sin_cos(tick as f32 * 0.07);
    let at = at + vec3(0.0, 0.0, 3.0 + 1.2 * sin) * scale;
    let turn = tick as f32 * 0.03;
    for (z, wide) in [(0.0, 1.4), (1.6, 3.2), (3.2, 5.0)] {
        d.block(at + vec3(0.0, 0.0, z) * scale, vec3(wide, wide, 1.6) * scale, color).turn(turn).no_shadow().shine(0.85).tag(tag, 1);
    }
    d.block(at + vec3(0.0, 0.0, 6.4) * scale, vec3(2.0, 2.0, 4.8) * scale, color).turn(turn).no_shadow().shine(0.85).tag(tag, 1);
}

/// How long a button's name is, for lines that have one in them.
pub fn buttons_named() -> &'static engine::buttons::Names {
    static NAMES: OnceLock<engine::buttons::Names> = OnceLock::new();
    NAMES.get_or_init(|| engine::buttons::Names::begin(crate::World::ACTIONS, engine::Device::Keyboard))
}

/// `text` in lines of at most `wide` letters, a button's mark counted as its name.
pub fn rows(text: &str, wide: usize) -> Vec<String> {
    let mut rows: Vec<String> = Vec::new();
    for word in text.split(' ') {
        match rows.last_mut() {
            Some(row) if buttons_named().shown_len(row) + 1 + buttons_named().shown_len(word) <= wide => {
                row.push(' ');
                row.push_str(word);
            }
            _ => rows.push(word.to_string()),
        }
    }
    rows
}
