//! What the bar along the bottom says, and when it stops: a move's hint is there until one has
//! done that move so many times, `[hints]` in `tuning.toml`, each by itself. What one has done is
//! [`Practice`], in the [`Seat`] and in what is kept for them, so a hint that has gone stays gone.
//! No move reads any of it.
//!
//! A move counts when it came off and not as a button is pressed: a roll that saved a fall, a
//! hop that got to another edge, a dive that did not end on the face.
//!
//! A hint that belongs to a moment is no lesson and stays: what gets one up, out of a race, out of
//! a training place or into a round of tag, and what a menu or the phone wants.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::runner::{Did, Mode, Runner, Want};
use crate::{BAR, Event, Seat, World, flags, is_usual, menu, phone};

/// The most times that are kept: more than any hint is for.
const MOST: u32 = 99;
/// How far hands go along an edge or a bar for it to count, in units: a meter. It counts once
/// for each hold.
const ALONG: f32 = 8.0;
/// How near all of a sprint counts as one.
const SPRINTS: f32 = 0.5;

macro_rules! skills {
    ($($(#[$doc:meta])* $skill:ident $name:ident,)*) => {
        /// What a hint teaches.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "snake_case")]
        pub enum Skill { $($(#[$doc])* $skill,)* }

        impl Skill {
            pub const ALL: &'static [Skill] = &[$(Skill::$skill,)*];
        }

        /// How many times each is done until its hint goes, and 0 for a hint that stays.
        #[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(default, deny_unknown_fields)]
        pub struct Needs { $(pub $name: u32,)* }

        impl Needs {
            pub fn of(&self, skill: Skill) -> u32 {
                match skill { $(Skill::$skill => self.$name,)* }
            }
        }

        /// How many times one has done each. By their names in a save, as a later game may have
        /// more of them.
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(default)]
        pub struct Practice { $(#[serde(skip_serializing_if = "is_usual")] pub $name: u32,)* }

        impl Practice {
            pub fn of(&self, skill: Skill) -> u32 {
                match skill { $(Skill::$skill => self.$name,)* }
            }

            /// Once more, and how many times that makes.
            fn adds(&mut self, skill: Skill) -> u32 {
                let times = match skill { $(Skill::$skill => &mut self.$name,)* };
                *times = (*times + 1).min(MOST);
                *times
            }

            /// The more of two, for what was done on either of two devices: a part of it may be
            /// in both.
            #[must_use]
            pub fn or(self, other: Practice) -> Practice {
                Practice { $($name: self.$name.max(other.$name).min(MOST),)* }
            }
        }
    };
}

skills! {
    Jump jump,
    Sprint sprint,
    Slide slide,
    /// A jump right out of a slide.
    SlideJump slide_jump,
    /// Feet on a wall, up it or along it, and a jump off it.
    Wall wall,
    Kick kick,
    Dive dive,
    Roll roll,
    /// Feet first under a bar.
    Under under,
    /// A swing on a bar, let go of into a jump.
    Swing swing,
    /// Up on what one hangs from, a hop to an edge over it, and along it.
    Climb climb,
    Hop hop,
    Along along,
    /// Down from what one holds, an edge, a bar or a wall.
    LetGo let_go,
    /// Down over an edge to hang from it.
    Edge edge,
    // What is no move: the buttons beside them.
    Phone phone,
    View view,
    Ledges ledges,
    Flag flag,
}

/// What of a runner is asked after their step: what they were at before it.
pub(crate) struct Was {
    mode: Mode,
    rush: f32,
    pos: Vec3,
}

impl Was {
    pub(crate) fn of(runner: &Runner) -> Was {
        Was { mode: runner.mode, rush: runner.rush, pos: runner.pos }
    }
}

/// What one is in the middle of that counts once it is done.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Trying {
    /// How far hands have gone along since they took hold.
    #[serde(default, skip_serializing_if = "is_usual")]
    pub along: f32,
    /// The edge one hopped up from.
    #[serde(default, skip_serializing_if = "is_usual")]
    pub hopped: Option<u32>,
}

impl Seat {
    /// Whether the hint of `skill` is still for them.
    pub fn is_new_to(&self, skill: Skill, needs: &Needs) -> bool {
        let need = needs.of(skill);
        need == 0 || self.practice.of(skill) < need
    }

    /// Whether any hint is gone, and could be had back.
    pub(crate) fn has_hints_gone(&self, needs: &Needs) -> bool {
        Skill::ALL.iter().any(|skill| !self.is_new_to(*skill, needs))
    }

    /// Counts `skill` once more. It is kept for as long as its hint is not gone.
    pub(crate) fn practises(&mut self, id: u32, skill: Skill, needs: &Needs, events: &mut Vec<Event>) {
        let new = self.is_new_to(skill, needs);
        let times = self.practice.adds(skill);
        if new && needs.of(skill) > 0 {
            events.push(Event::Practised { seat: id, skill, times });
        }
    }

    /// Counts what the runner did in a step, who was as `was` has it before.
    pub(crate) fn counts(&mut self, id: u32, was: &Was, want: Want, did: &[Did], needs: &Needs, events: &mut Vec<Event>) {
        let mut done = Vec::new();
        let slid = matches!(was.mode, Mode::Slide { .. });
        let hung = matches!(was.mode, Mode::Hang { .. } | Mode::Swing { .. });
        for did in did {
            match *did {
                Did::Jumped if slid => done.extend([Skill::Jump, Skill::SlideJump]),
                Did::Jumped => done.push(Skill::Jump),
                Did::Vaulted if slid => done.push(Skill::SlideJump),
                Did::Slid => done.push(Skill::Slide),
                Did::WallRan { .. } => done.push(Skill::Wall),
                Did::Kicked => done.push(Skill::Kick),
                Did::Rolled => done.push(Skill::Roll),
                Did::WentUnder => done.push(Skill::Under),
                Did::Flew => done.push(Skill::Swing),
                Did::Climbed { .. } if hung => done.push(Skill::Climb),
                Did::Dropped if was.mode == Mode::Ground => done.push(Skill::Edge),
                Did::Dropped => done.push(Skill::LetGo),
                _ => {}
            }
            // A hop is one once hands have another edge.
            match (*did, was.mode) {
                (Did::Hopped, Mode::Hang { ledge, .. }) => self.trying.hopped = Some(ledge),
                (Did::Caught { ledge } | Did::Climbed { ledge }, _) => {
                    done.extend(self.trying.hopped.take().filter(|from| *from != ledge).map(|_| Skill::Hop));
                }
                (Did::Landed { .. } | Did::Swung { .. } | Did::Leapt, _) => self.trying.hopped = None,
                _ => {}
            }
        }
        let now = &self.runner;
        if matches!(was.mode, Mode::Dive { .. }) && matches!(now.mode, Mode::Roll { .. } | Mode::Slide { .. } | Mode::Crawl { .. } | Mode::Ground) {
            done.push(Skill::Dive);
        }
        if want.sprint && was.rush < SPRINTS && now.rush >= SPRINTS {
            done.push(Skill::Sprint);
        }
        let went = match (was.mode, now.mode) {
            (Mode::Hang { .. }, Mode::Hang { .. }) => Some((now.pos - was.pos).length()),
            (Mode::Swing { bar, along, .. }, Mode::Swing { bar: same, along: to, .. }) if bar == same => Some((to - along).abs()),
            _ => None,
        };
        let before = self.trying.along;
        self.trying.along = went.map_or(0.0, |went| (before + went).min(ALONG));
        if before < ALONG && self.trying.along >= ALONG {
            done.push(Skill::Along);
        }
        for skill in done {
            self.practises(id, skill, needs, events);
        }
    }
}

/// What of the buttons beside the moves some events of one player are a use of.
pub(crate) fn used(events: &[Event]) -> Vec<Skill> {
    let skill = |event: &Event| match event {
        Event::PhoneOut { .. } => Some(Skill::Phone),
        Event::FlagPlanted { .. } | Event::RacePlanted { .. } => Some(Skill::Flag),
        _ => None,
    };
    events.iter().filter_map(skill).collect()
}

impl World {
    /// What the bar says to seat `index`.
    pub fn hints(&self, index: usize) -> Vec<Hint> {
        let Some(seat) = self.seat(index) else {
            return Vec::new();
        };
        let needs = &self.tuning.hints;
        if let Some(menu) = &seat.menu {
            return BAR.fit(menu::hints(menu, seat.has_hints_gone(needs)));
        }
        if seat.phone.is_some() {
            return BAR.fit(phone::hints(self, index));
        }
        let mut hints = self.hints_to_move(seat);
        // While what is kept for them is still on its way they are not told what they know.
        let new = |skill| !seat.own.is_coming() && seat.is_new_to(skill, needs);
        let view = new(Skill::View).then(|| Hint::key("{view}", "view"));
        if seat.run.is_some() {
            hints.extend([Hint::key("{use}", "again"), Hint::key("{home}", "home")]);
        } else if self.tag.as_ref().is_some_and(|round| round.on() && round.plays(index)) {
            // In a round of tag a flag is the way out of it, and no one is to press it by a hint.
            // The last is the one that stays where there is little room.
            hints.extend(view);
            hints.push(Hint::key("{phone}", "tag"));
        } else {
            hints.extend(new(Skill::Phone).then(|| Hint::key("{phone}", "phone")));
            hints.extend(view);
            hints.extend(new(Skill::Ledges).then(|| Hint::key("{ledges}", "show ledges")));
            hints.extend(flags::hints(self, seat, new(Skill::Flag)));
        }
        BAR.fit(hints)
    }

    /// What the buttons do for what their runner is at, but for what they know.
    fn hints_to_move(&self, seat: &Seat) -> Vec<Hint> {
        let (moves, needs) = (&self.tuning.moves, &self.tuning.hints);
        let new = |skill| !seat.own.is_coming() && seat.is_new_to(skill, needs);
        let one = |skill, key: &'static str, text: &'static str| new(skill).then_some((key, text));
        let roll = one(Skill::Roll, "{drop}", "just before you land: roll");
        let told: Vec<Option<(&'static str, &'static str)>> = match seat.runner.mode {
            // Past what a roll takes, hands are all there is.
            _ if seat.runner.lost => vec![Some(("^v<>", "too far to roll: reach for a ledge"))],
            Mode::Hang { ledge, .. } => {
                let up = seat.town().ledges.get(ledge).is_some_and(|ledge| ledge.stand);
                vec![
                    if up { one(Skill::Climb, buttons::A, "climb") } else { one(Skill::Hop, buttons::A, "hop up") },
                    one(Skill::Along, "<>", "along"),
                    one(Skill::LetGo, "{drop}", "drop"),
                ]
            }
            Mode::Swing { .. } => vec![
                match (new(Skill::Swing), new(Skill::Along)) {
                    (true, true) => Some(("<>", "swing and go along")),
                    (true, false) => Some(("<>", "swing")),
                    (false, true) => Some(("<>", "go along")),
                    (false, false) => None,
                },
                match (new(Skill::Swing), new(Skill::Climb)) {
                    (true, true) => Some((buttons::A, "let go, or climb up when still")),
                    (true, false) => Some((buttons::A, "let go")),
                    (false, true) => Some((buttons::A, "climb up when still")),
                    (false, false) => None,
                },
                one(Skill::LetGo, "{drop}", "drop"),
            ],
            Mode::Wall { .. } => vec![one(Skill::Kick, buttons::A, "jump off"), one(Skill::LetGo, "{drop}", "let go")],
            Mode::Slide { .. } => vec![one(Skill::SlideJump, buttons::A, "jump"), one(Skill::Slide, "{drop}", "let go to stand up")],
            Mode::Down { .. } | Mode::Rise { .. } => vec![Some((buttons::A, "get up"))],
            Mode::Dive { .. } => vec![roll],
            Mode::Under { .. } => Vec::new(),
            Mode::Crawl { .. } => vec![Some(("<>", "crawl out"))],
            Mode::Air if seat.runner.falls_hard(moves) => vec![roll, one(Skill::Dive, "{sprint}", "dive")],
            Mode::Air => vec![
                one(Skill::Dive, "{sprint}", "dive, then roll"),
                one(Skill::Under, "{drop}", "at a bar: under it"),
                one(Skill::Wall, buttons::A, "hold to run on a wall"),
            ],
            _ => {
                let slides = seat.runner.vel.ground().length() >= moves.slide_speed;
                vec![
                    match (new(Skill::Jump), new(Skill::Wall)) {
                        (true, true) => Some((buttons::A, "jump, hold to run on a wall")),
                        (true, false) => Some((buttons::A, "jump")),
                        (false, true) => Some((buttons::A, "hold to run on a wall")),
                        (false, false) => None,
                    },
                    one(Skill::Sprint, "{sprint}", "sprint"),
                    if slides { one(Skill::Slide, "{drop}", "slide") } else { one(Skill::Edge, "{drop}", "hang from an edge") },
                ]
            }
        };
        told.into_iter().flatten().map(|(key, text)| Hint::key(key, text)).collect()
    }
}
