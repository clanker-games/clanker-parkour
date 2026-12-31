//! Races from one flag to another. Anyone plants a flag where they stand and a second where
//! they get to, and the way between is a race, by any route. It keeps each one's best time,
//! and the best few runs whole, which go along as pale runners with whoever tries it. The
//! long lines of the island, `b.flow` in its areas, are races that are there from the start.
//!
//! A race may ask more than that, its [`Rules`]: middle flags to go by, in any order, and that
//! no foot touches the ground.
//!
//! `Races` is the state's, one for all who play, and `Racing` is one player's go at a race, in
//! their `Seat`. A go begins on the mark, on one's feet and at rest, and the clock with the
//! first button, so a late start costs nothing and no one has a run-up. `src/flags.rs` draws it
//! all, and `docs/races.md` is the design.

use std::sync::OnceLock;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::areas::{Area, Level, is_ground};
use crate::geom::Body;
use crate::home::{self, Thing};
use crate::look::Row;
use crate::older::{Ground, mix_place};
use crate::pale::Pale;
use crate::pose::Style;
use crate::runner::{Mode, Moves, RUNNER, Runner, Want};
use crate::town::town;
use crate::track::Track;
use crate::{Event, FLAG, FLASH, LEDGES, Seat, Tuning, USE, World};

/// How near a flag one uses it, in units.
pub const NEAR: f32 = 11.0;
/// How far round the second flag the race is over, and how far over and under it.
pub const ROUND: f32 = 10.0;
const HIGH: (f32, f32) = (-6.0, 18.0);
/// How far apart two flags of a race are at the least.
pub const APART: f32 = 40.0;
/// How many middle flags a race has at the most, and how far each is from any other flag.
pub const MIDDLES: usize = 3;
pub const BETWEEN: f32 = 20.0;
/// The steps a race takes at the most: three minutes.
pub const LONGEST: u32 = 180 * 60;
/// How many races one player has out, and how many there are of all.
pub const EACH: usize = 4;
pub const MOST: usize = 64;
/// How many times a race keeps, one a player, and how many of the best are kept whole.
pub const TIMES: usize = 16;
pub const WHOLE: usize = 3;
/// The bytes of runs that are kept in all: a match copies them at each step.
pub const KEPT: usize = 200_000;
/// Whoever is no member of a shared world has a number past this, and no member has.
const GUESTS: u32 = 100;
/// How many pale runners go along: the best, and the next one ahead.
const PALES: usize = 2;
/// Slower than this one sets off from rest, in units a second.
const REST: f32 = 6.0;
/// Steps a press in the air waits for the ground, and the question whether to take flags up.
const WAITS: u32 = 60;
const ASKS: u32 = 150;
/// Steps from a touch of the ground, where that is not allowed, to the mark again.
pub const BACK: u32 = 40;
/// Steps it is told that a middle flag was gone by, and that one was missed.
pub const PASSED: u32 = 100;
const MISSED: u32 = 300;
/// Steps what is new is told for, and how much of it at once.
pub const TOLD: u32 = 420;
const NEWS: usize = 3;
/// How far from where a race ended its time is still shown.
const LEAVES: f32 = 90.0;

/// A place to stand, and the way one faces there.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Flag {
    pub at: Vec3,
    pub heading: f32,
}

/// Which race: one of the island's own by its place in [`trials`], or a planted one by its
/// number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Course {
    Trial(u8),
    Planted(u32),
}

/// What a race asks beside its two flags.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Rules {
    /// The middle flags. Each has to be gone by, in any order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub by: Vec<Vec3>,
    /// Whether one who touches the ground is back on the mark: [`is_ground`]. In a race that
    /// begins on the ground it is so from the first middle flag on.
    #[serde(default, skip_serializing_if = "is_false")]
    pub no_ground: bool,
}

impl Rules {
    pub fn is_plain(&self) -> bool {
        *self == Rules::default()
    }

    /// The middle flags that feet at `at` go by, a bit for each.
    fn passed(&self, at: Vec3) -> u32 {
        self.by.iter().enumerate().filter(|(_, flag)| is_by(at, **flag)).fold(0, |been, (k, _)| been | 1 << k)
    }

    /// Whether the ground is out of bounds by now, if it is to be, for one who began at `start`
    /// and has been by the flags `been`.
    pub fn is_up(start: Vec3, been: u32) -> bool {
        !is_ground(start) || been & 1 == 1
    }

    /// The bits of all of them.
    fn all(&self) -> u32 {
        (1 << self.by.len()) - 1
    }

    /// A number of what is asked, which a time is kept with: one that was run by other rules is
    /// none to be held to. It is 0 for two flags and nothing more, as in every race before there
    /// were rules.
    pub fn number(&self) -> u32 {
        if self.is_plain() {
            return 0;
        }
        let places = self.by.iter().fold(u32::from(self.no_ground), |hash, at| mix_place(hash, *at));
        places.max(1)
    }
}

/// One player's best at a race.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Run {
    /// Whose it is, and the color of the top they had on.
    pub who: u32,
    pub top: u8,
    pub steps: u32,
    /// How it was run, or nothing for one that is not among the best.
    #[serde(default, skip_serializing_if = "Track::is_empty")]
    pub track: Track,
    /// What it was run on, and whether that, or how a body moves, is another by now: it is
    /// then of an older game, and comes after every time that is of this one.
    #[serde(default)]
    pub ground: Ground,
    #[serde(default, skip_serializing_if = "is_false")]
    pub old: bool,
    /// The number of the [`Rules`] it was run by.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub rules: u32,
    /// How they ran, for the pale runner: only seen.
    #[serde(default)]
    pub style: Style,
}

// By reference, as serde calls it.
#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_false(value: &bool) -> bool {
    !*value
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_zero(value: &u32) -> bool {
    *value == 0
}

/// A race that was planted.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Race {
    pub id: u32,
    /// Who planted it, and the color of their top, which its flags have.
    pub who: u32,
    pub top: u8,
    pub start: Flag,
    pub finish: Vec3,
    #[serde(default, skip_serializing_if = "Rules::is_plain")]
    pub rules: Rules,
    /// The best first.
    pub runs: Vec<Run>,
}

/// The times of a race of the island's own.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Board {
    pub trial: u8,
    pub runs: Vec<Run>,
}

/// Something all are told.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct News {
    pub who: u32,
    pub top: u8,
    /// Whether it is a race that was planted, and else a best time that was beaten.
    pub planted: bool,
    pub title: String,
    pub steps: Option<u32>,
    pub at: u32,
}

/// All the races there are.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Races {
    pub planted: Vec<Race>,
    /// Those of the island's own that anyone has a time in.
    pub boards: Vec<Board>,
    /// The number of the next race, and how many players came in who are no members.
    pub next: u32,
    pub came: u32,
    pub news: Vec<News>,
    /// Who is in now, and the color of the top each of them was last seen in, which their
    /// flags and times go by.
    pub here: Vec<u32>,
    #[serde(default)]
    pub tops: Vec<(u32, u8)>,
}

/// What a shared world keeps of its races (the engine's A191 and A209). Whose each thing is it
/// says by a member's number in the world, and the island's own races by their names.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct KeptRaces {
    /// No player's own save has this, by which the two are told apart.
    pub flags: Vec<Race>,
    pub trials: Vec<KeptBoard>,
    #[serde(default)]
    pub next: u32,
}

/// The times of one of the island's own races, by its line's name.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct KeptBoard {
    pub line: String,
    pub runs: Vec<Run>,
}

/// A race of the island's own: a long line, from where it begins to where it ends.
#[derive(Clone, Debug, PartialEq)]
pub struct Trial {
    pub title: &'static str,
    /// The line's own name, which a save has.
    pub name: &'static str,
    pub level: Level,
    pub start: Flag,
    pub finish: Vec3,
    pub rules: Rules,
}

/// What a line is as a race: its name, what it is called on a board, its middle flags by which
/// legs of the line end at them, the first 0, and whether the ground is out of bounds.
struct Asks {
    name: &'static str,
    title: &'static str,
    by: &'static [usize],
    no_ground: bool,
}

/// The lines as races. The flags stand where who runs along the ground instead of the line loses
/// more by going up to them than the line takes, which `tests/trials.rs` holds each to, and where
/// no flags do that the ground is out of bounds. Such a one begins off the ground, so that it is
/// so from the first step to the last.
const ASKS_OF: [Asks; 22] = [
    Asks { name: "down over the white houses", title: "White houses", by: &[1], no_ground: false },
    Asks { name: "over the market", title: "Over the market", by: &[1, 3], no_ground: false },
    Asks { name: "over the tall houses and down to the street", title: "Tall houses", by: &[2, 5], no_ground: false },
    Asks { name: "through the site to the harbor", title: "Building site", by: &[2], no_ground: true },
    Asks { name: "down the boxes and over the boat", title: "Boxes and boat", by: &[0, 2], no_ground: false },
    Asks { name: "off the flats and out to sea", title: "Flats to the sea", by: &[2], no_ground: true },
    Asks { name: "over the low walls and out along the boxes", title: "Park boxes", by: &[2], no_ground: true },
    Asks { name: "along the sea", title: "Along the sea", by: &[0, 2], no_ground: false },
    Asks { name: "once round the yellow ring", title: "Yellow ring", by: &[3], no_ground: true },
    Asks { name: "up the trunk and round the red trail", title: "Red trail", by: &[1], no_ground: true },
    Asks { name: "from the ruins to the wood", title: "Ruins to the wood", by: &[0, 1], no_ground: false },
    Asks { name: "down the street over the traffic", title: "Over the traffic", by: &[2, 3], no_ground: false },
    Asks { name: "up the garage", title: "Up the garage", by: &[12, 26], no_ground: false },
    Asks { name: "from wall to wall", title: "Wall to wall", by: &[4, 10], no_ground: false },
    Asks { name: "the gold line", title: "Gold line", by: &[10, 20], no_ground: false },
    Asks { name: "the teal line", title: "Teal line", by: &[6, 17], no_ground: false },
    Asks { name: "the orange line", title: "Orange line", by: &[16, 23], no_ground: false },
    Asks { name: "the night line", title: "Night line", by: &[6, 21], no_ground: false },
    Asks { name: "the circle line", title: "Circle line", by: &[24, 39], no_ground: false },
    Asks { name: "the green line", title: "Green line", by: &[10, 15], no_ground: false },
    Asks { name: "the freight line", title: "Freight line", by: &[12, 30], no_ground: false },
    Asks { name: "the twin line", title: "Twin line", by: &[10, 27], no_ground: false },
];

/// The races of the island's own, the easiest first.
pub fn trials() -> &'static [Trial] {
    static TRIALS: OnceLock<Vec<Trial>> = OnceLock::new();
    TRIALS.get_or_init(|| {
        let town = town();
        // Where one who is put there comes to stand, clear of what is beside it.
        let moves = Tuning::default().moves;
        let on = |at: Vec3, heading: f32| {
            let mut runner = Runner::new(at, heading);
            for _ in 0..20 {
                runner.step(town.place(), &moves, Want::default(), &mut Vec::new());
            }
            runner.pos
        };
        let mut trials: Vec<Trial> = (town.flows.iter())
            .map(|flow| {
                let asks = ASKS_OF.iter().find(|asks| asks.name == flow.name);
                let to = flow.legs.last().expect("a line has a leg").1;
                let heading = (flow.legs[0].1 - flow.from).ground().angle();
                let rules = asks.map_or_else(Rules::default, |asks| Rules { by: asks.by.iter().map(|leg| on(flow.legs[*leg].1, heading)).collect(), no_ground: asks.no_ground });
                let start = Flag { at: on(flow.from, heading), heading };
                Trial { title: asks.map_or(flow.name, |asks| asks.title), name: flow.name, level: flow.level, start, finish: on(to, heading), rules }
            })
            .collect();
        trials.sort_by_key(|trial| trial.level);
        trials
    })
}

/// What a place is called in the name of a race that begins or ends there.
pub(crate) fn called(at: Vec3) -> &'static str {
    match Area::at_place(at) {
        Some(Area::Hill) => "Hill",
        Some(Area::Medina) => "Old town",
        Some(Area::Roofs) => "Roofs",
        Some(Area::Site) => "Site",
        Some(Area::Harbor) => "Harbor",
        Some(Area::Concrete) => "Flats",
        Some(Area::Park) => "Park",
        Some(Area::Cliffs) => "Cliffs",
        Some(Area::Wood) => "Wood",
        Some(Area::Canyon) => "Canyon",
        Some(Area::Garage) => "Garage",
        Some(Area::Taghouse) => "Tag house",
        Some(Area::Underground) => "Underground",
        Some(Area::Street) | None => "Street",
    }
}

/// A time as it is read: 12.35, or 1:02.35.
pub fn clock(steps: u32) -> String {
    let hundredths = steps * 100 / 60;
    let (seconds, part) = (hundredths / 100, hundredths % 100);
    if seconds < 60 { format!("{seconds}.{part:02}") } else { format!("{}:{:02}.{part:02}", seconds / 60, seconds % 60) }
}

/// Whether feet at `at` are at the second flag of a race.
pub fn is_there(at: Vec3, finish: Vec3) -> bool {
    let off = at - finish;
    off.ground().length() < ROUND && (HIGH.0..HIGH.1).contains(&off.z)
}

/// Whether a runner is on the ground, with their feet or all of them.
fn touches(runner: &Runner) -> bool {
    let down = matches!(runner.mode, Mode::Ground | Mode::Slide { .. } | Mode::Roll { .. } | Mode::Down { .. } | Mode::Rise { .. } | Mode::Crawl { .. });
    down && is_ground(runner.pos)
}

/// Whether feet at `at` go by a middle flag: as near it as that, and no lower than it, so that a
/// jump beside what it stands on is not enough.
pub fn is_by(at: Vec3, flag: Vec3) -> bool {
    is_there(at, flag) && at.z > flag.z - 2.5
}

/// A body a little thinner than one is, which fits wherever one is.
fn slim() -> Body {
    Body { radius: RUNNER.body.radius * 0.6, ..RUNNER.body }
}

/// Whether one can stand on a mark.
fn stands(at: Vec3) -> bool {
    let solids = &town().solids;
    solids.fits(&slim(), at) && solids.floor(at + vec3(0.0, 0.0, 1.0), 3.0).is_some()
}

impl Races {
    pub fn race(&self, id: u32) -> Option<&Race> {
        self.planted.iter().find(|race| race.id == id)
    }

    /// Where a race begins and ends, if there is such a one.
    pub fn ends(&self, course: Course) -> Option<(Flag, Vec3)> {
        match course {
            Course::Trial(k) => trials().get(usize::from(k)).map(|trial| (trial.start, trial.finish)),
            Course::Planted(id) => self.race(id).map(|race| (race.start, race.finish)),
        }
    }

    /// What a race asks beside its two flags.
    pub fn rules(&self, course: Course) -> &Rules {
        static NONE: Rules = Rules { by: Vec::new(), no_ground: false };
        match course {
            Course::Trial(k) => trials().get(usize::from(k)).map_or(&NONE, |trial| &trial.rules),
            Course::Planted(id) => self.race(id).map_or(&NONE, |race| &race.rules),
        }
    }

    /// The times of a race, the best first.
    pub fn runs(&self, course: Course) -> &[Run] {
        match course {
            Course::Trial(k) => self.boards.iter().find(|board| board.trial == k).map_or(&[], |board| &board.runs),
            Course::Planted(id) => self.race(id).map_or(&[], |race| &race.runs),
        }
    }

    pub fn title(&self, course: Course) -> String {
        let of = |race: &Race| {
            let (from, to) = (called(race.start.at), called(race.finish));
            if from == to { from.to_string() } else { format!("{from} to {}", to.to_lowercase()) }
        };
        match course {
            Course::Trial(k) => trials().get(usize::from(k)).map_or(String::new(), |trial| trial.title.to_string()),
            Course::Planted(id) => self.race(id).map_or(String::new(), |race| {
                let title = of(race);
                // The second from the harbor to the site, and so on.
                let alike = self.planted.iter().take_while(|other| other.id != id).filter(|other| of(other) == title).count();
                if alike == 0 { title } else { format!("{title} {}", alike + 1) }
            }),
        }
    }

    /// The color a race's flags have, by its place in the colors there are.
    pub fn top(&self, course: Course) -> Option<u8> {
        match course {
            Course::Trial(_) => None,
            Course::Planted(id) => self.race(id).map(|race| race.top),
        }
    }

    /// Every race: the planted ones, the newest first, and the island's own.
    pub fn all(&self) -> Vec<Course> {
        let own = (0..trials().len()).map(|k| Course::Trial(k as u8));
        self.planted.iter().rev().map(|race| Course::Planted(race.id)).chain(own).collect()
    }

    /// The race whose flag one at `at` stands by, the nearest, and a first flag before a second.
    pub fn near(&self, at: Vec3) -> Option<Course> {
        let mut best: Option<(f32, Course)> = None;
        for course in self.all() {
            let Some((start, finish)) = self.ends(course) else { continue };
            for (flag, more) in [(start.at, 0.0), (finish, NEAR)] {
                let off = (at - flag).length();
                if off < NEAR && best.is_none_or(|(least, _)| off + more < least) {
                    best = Some((off + more, course));
                }
            }
        }
        best.map(|(_, course)| course)
    }

    /// The runs that go along with `who`: the best of all, and the next one ahead of their own.
    fn along(&self, course: Course, who: u32) -> Vec<&Run> {
        let runs = self.runs(course);
        let own = runs.iter().position(|run| run.who == who);
        let next = own.map_or(0, |own| own.saturating_sub(1));
        let mut chosen: Vec<&Run> = Vec::new();
        for run in [runs.first(), runs.get(next)].into_iter().flatten() {
            if !run.track.is_empty() && chosen.len() < PALES && chosen.iter().all(|other| other.who != run.who) {
                chosen.push(run);
            }
        }
        chosen
    }

    /// Forbids the ground in a planted race or allows it again, with the times there are kept as
    /// run by that.
    fn forbids(&mut self, id: u32, no_ground: bool) {
        if let Some(race) = self.planted.iter_mut().find(|race| race.id == id) {
            race.rules.no_ground = no_ground;
            let number = race.rules.number();
            race.runs.iter_mut().for_each(|run| run.rules = number);
        }
    }

    /// Takes in a run, and says its place and whether it is kept: not if they have a better.
    pub fn take(&mut self, course: Course, run: Run) -> (usize, bool) {
        let runs = match course {
            Course::Trial(k) => {
                let at = self.boards.iter().position(|board| board.trial >= k).unwrap_or(self.boards.len());
                if self.boards.get(at).is_none_or(|board| board.trial != k) {
                    self.boards.insert(at, Board { trial: k, runs: Vec::new() });
                }
                &mut self.boards[at].runs
            }
            Course::Planted(id) => match self.planted.iter_mut().find(|race| race.id == id) {
                Some(race) => &mut race.runs,
                None => return (0, false),
            },
        };
        // Who came first with a time keeps the place. One of an older game is behind any new
        // one, and goes for a new one of the same player's, whatever it was.
        let place = runs.iter().filter(|other| other.who != run.who && !other.old && other.steps <= run.steps).count();
        if runs.iter().any(|own| own.who == run.who && !own.old && own.steps <= run.steps) {
            return (place, false);
        }
        runs.retain(|own| own.who != run.who);
        runs.insert(place.min(runs.len()), run);
        runs.truncate(TIMES);
        for run in runs.iter_mut().skip(WHOLE) {
            run.track = Track::default();
        }
        self.trim();
        (place, true)
    }

    /// Lets go of whole runs until what is left is no more than is kept: a third's before a
    /// second's, and the longest of those first.
    fn trim(&mut self) {
        let all = |races: &Races| -> usize {
            let planted = races.planted.iter().flat_map(|race| &race.runs);
            planted.chain(races.boards.iter().flat_map(|board| &board.runs)).map(|run| run.track.size()).sum()
        };
        while all(self) > KEPT {
            let runs = self.planted.iter_mut().map(|race| &mut race.runs).chain(self.boards.iter_mut().map(|board| &mut board.runs));
            let last = runs.flat_map(|runs| runs.iter_mut().enumerate()).max_by_key(|(place, run)| (if run.track.is_empty() { 0 } else { place + 1 }, run.track.size()));
            match last {
                Some((_, run)) => run.track = Track::default(),
                None => return,
            }
        }
    }

    /// What a shared world keeps.
    pub fn kept(&self) -> KeptRaces {
        let trials = self.boards.iter().filter_map(|board| {
            let line = trials().get(usize::from(board.trial))?.name.to_string();
            Some(KeptBoard { line, runs: board.runs.clone() })
        });
        KeptRaces { flags: self.planted.clone(), trials: trials.collect(), next: self.next }
    }

    /// The races as they were kept, on the island as it is now: a time that is of an older one
    /// is marked and goes behind those that are not, and a line that is no more takes its
    /// times with it.
    pub fn from_kept(kept: KeptRaces, moves: &Moves) -> Races {
        let solids = &town().solids;
        let of_now = |runs: &mut Vec<Run>, rules: &Rules| {
            for run in runs.iter_mut() {
                run.old = run.rules != rules.number() || !run.ground.is_as_it_was(solids, moves);
            }
            runs.sort_by_key(|run| (run.old, run.steps));
            // An old one that was among the best may be behind them now.
            runs.iter_mut().skip(WHOLE).for_each(|run| run.track = Track::default());
        };
        let mut races = Races { planted: kept.flags, next: kept.next, ..Races::default() };
        races.planted.iter_mut().for_each(|race| of_now(&mut race.runs, &race.rules));
        for (k, trial) in trials().iter().enumerate() {
            if let Some(board) = kept.trials.iter().find(|board| board.line == trial.name) {
                let mut runs = board.runs.clone();
                of_now(&mut runs, &trial.rules);
                races.boards.push(Board { trial: k as u8, runs });
            }
        }
        races
    }

    /// Whether the ground under a race's flags is not what it was, so that no one can run it.
    pub fn is_lost(&self, course: Course) -> bool {
        let Course::Planted(id) = course else { return false };
        self.race(id).is_some_and(|race| {
            let solids = &town().solids;
            // One stood there, on an edge or a beam maybe: a body a little lower meets what it was.
            let there = |flag: Vec3| solids.fits(&slim(), flag) && !solids.fits(&RUNNER.body, flag - vec3(0.0, 0.0, 6.0));
            !(stands(race.start.at) && race.rules.by.iter().chain([&race.finish]).all(|flag| there(*flag)))
        })
    }

    /// One line on what there is, for the list of a player's worlds.
    pub fn summary(&self) -> String {
        let times: usize = self.planted.iter().map(|race| race.runs.len()).chain(self.boards.iter().map(|board| board.runs.len())).sum();
        let of = |count: usize, one: &str| format!("{count} {one}{}", if count == 1 { "" } else { "s" });
        format!("{}, {}", of(self.planted.len(), "race"), of(times, "time"))
    }

    /// `who` is seen in a top of the color `top` from here on: all that is theirs has it.
    fn paint(&mut self, who: u32, top: u8) {
        if self.tops.contains(&(who, top)) {
            return;
        }
        self.tops.retain(|(other, _)| *other != who);
        self.tops.push((who, top));
        for race in self.planted.iter_mut().filter(|race| race.who == who) {
            race.top = top;
        }
        let runs = self.planted.iter_mut().map(|race| &mut race.runs).chain(self.boards.iter_mut().map(|board| &mut board.runs));
        for run in runs.flatten().filter(|run| run.who == who) {
            run.top = top;
        }
    }

    fn tells(&mut self, news: News) {
        self.news.push(news);
        if self.news.len() > NEWS {
            self.news.remove(0);
        }
    }

    pub(crate) fn step(&mut self, tick: u32) {
        self.news.retain(|news| tick.wrapping_sub(news.at) < TOLD);
    }

    /// What a state holds of races is what can be: no time twice or out of its order, and no
    /// more than there may be.
    pub fn check(&self) -> Result<(), String> {
        let lists = self.planted.iter().map(|race| &race.runs).chain(self.boards.iter().map(|board| &board.runs));
        for runs in lists {
            let sorted = runs.windows(2).all(|two| (two[0].old, two[0].steps) <= (two[1].old, two[1].steps));
            let once = runs.iter().enumerate().all(|(k, run)| runs[..k].iter().all(|other| other.who != run.who));
            if !sorted || !once || runs.len() > TIMES || runs.iter().skip(WHOLE).any(|run| !run.track.is_empty()) {
                return Err(format!("the times of a race are not in order: {:?}", runs.iter().map(|run| (run.who, run.steps)).collect::<Vec<_>>()));
            }
        }
        if self.planted.iter().any(|race| race.rules.by.len() > MIDDLES) {
            return Err(format!("a race has more than {MIDDLES} middle flags"));
        }
        if self.planted.len() > MOST || self.boards.iter().any(|board| usize::from(board.trial) >= trials().len()) {
            return Err(format!("{} races are planted, and {} have times", self.planted.len(), self.boards.len()));
        }
        Ok(())
    }
}

/// How a go ended.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Done {
    pub steps: u32,
    /// Its place among all who have a time, the first 0.
    pub place: u32,
    /// Their own best before it, and the best of anyone's, with the color of their top.
    pub own: Option<u32>,
    pub best: Option<(u32, u8)>,
    /// Steps since.
    pub since: u32,
}

/// One player's go at a race, or the way they mark out from a first flag.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Racing {
    /// None while the second flag is not planted.
    pub course: Option<Course>,
    pub start: Flag,
    /// The steps the clock has gone, or none on the mark.
    pub since: Option<u32>,
    /// Whether it began at rest. A way that was marked out at a run has no time.
    pub rested: bool,
    /// The middle flags of a way that is marked out.
    pub by: Vec<Vec3>,
    /// The middle flags they have been by, a bit for each.
    pub been: u32,
    /// Whether they were at the second flag a step ago, and what is told of the flags, for how
    /// many steps still.
    pub there: bool,
    pub told: Option<(Told, u32)>,
    /// Where they first touched the ground, once that may be out of bounds: [`Rules::is_up`].
    pub touched: Option<Vec3>,
    /// Steps since they did in a race that forbids it.
    pub lost: Option<u32>,
    /// On the mark again by that, with what they held still held: it moves no one until it is
    /// let go of.
    pub held: bool,
    pub track: Track,
    pub pales: Vec<Pale>,
    pub done: Option<Done>,
}

/// What one is told of the flags of a race they are in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Told {
    /// A middle flag is behind them.
    Passed,
    /// They are at the second flag and have not been by all.
    Missed,
    /// The middle flag from which on the ground is out of bounds is behind them.
    OffGround,
}

/// Why a flag was not planted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum No {
    TooNear,
    TooMany,
    /// A middle flag, that is, by another flag, or one more than there may be.
    TooClose,
    NoMore,
    TooLong,
    NotHere,
}

/// What of flags a player is at beside a go: a press that waits for the ground, a question and
/// a no.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Hand {
    pub waits: u32,
    /// Whether it is a middle flag that waits.
    #[serde(default)]
    pub middle: bool,
    /// The race whose flags are asked about, and for how many steps still.
    pub asks: Option<(u32, u32)>,
    pub no: Option<(No, u32)>,
}

impl Seat {
    fn top(&self) -> u8 {
        self.look.get(Row::TopColor) as u8
    }

    /// Puts them on the mark of a race, with whoever goes along.
    pub(crate) fn on_the_mark(&mut self, course: Course, races: &Races, events: &mut Vec<Event>, index: usize) {
        let Some((start, _)) = races.ends(course).filter(|(start, _)| stands(start.at) && !races.is_lost(course)) else {
            return;
        };
        self.put(start.at, start.heading);
        let place = self.place();
        let pales = races.along(course, self.who).into_iter().filter_map(|run| Some(Pale::new(run.who, run.steps, &run.track, place)?.in_style(run.style))).collect();
        self.racing = Some(Racing { course: Some(course), pales, there: true, ..racing_of(start) });
        self.hand = Hand::default();
        self.flash = self.flash.max(FLASH / 2);
        events.push(Event::OnTheMark { seat: index as u32 });
    }

    /// The race one could begin from here with `use`: again the one they are in, or that of a
    /// flag they stand by.
    pub fn race_here(&self, races: &Races) -> Option<Course> {
        if self.run.is_some() || self.near().is_some() {
            return None;
        }
        let own = self.racing.as_ref().and_then(|racing| racing.course);
        let near = || if self.racing.is_none() { races.near(self.runner.pos) } else { None };
        own.or_else(near).filter(|course| !races.is_lost(*course))
    }

    /// The race of their own whose flag they stand by, which they may take up.
    pub fn own_here(&self, races: &Races) -> Option<u32> {
        match races.near(self.runner.pos)? {
            Course::Planted(id) if self.racing.is_none() && races.race(id)?.who == self.who => Some(id),
            _ => None,
        }
    }

    /// The buttons of flags, for one who is in no menu.
    pub(crate) fn flags(&mut self, index: usize, pressed: &Input, moves: &Moves, races: &mut Races, tick: u32, events: &mut Vec<Event>) {
        let id = index as u32;
        self.hand.waits = self.hand.waits.saturating_sub(1);
        self.hand.asks = self.hand.asks.and_then(|(race, left)| (left > 1).then(|| (race, left - 1)));
        self.hand.no = self.hand.no.and_then(|(no, left)| (left > 1).then(|| (no, left - 1)));
        if self.run.is_some() {
            return;
        }
        if pressed.held(USE) && let Some(course) = self.race_here(races) {
            self.on_the_mark(course, races, events, index);
            return;
        }
        if pressed.held(LEDGES) && let Some((race, forbids)) = self.may_forbid(races) {
            races.forbids(race, !forbids);
            events.push(Event::GroundRuled { seat: id });
        }
        // A middle flag, of a way that is marked out. What is used at home comes first.
        if pressed.held(USE) && self.near().is_none() && self.racing.as_ref().is_some_and(|racing| racing.course.is_none()) {
            (self.hand.waits, self.hand.middle) = (WAITS, true);
        }
        if pressed.held(FLAG) {
            // In a race it is out of it.
            if self.racing.as_ref().is_some_and(|racing| racing.course.is_some() && racing.done.is_none()) {
                self.racing = None;
                events.push(Event::RaceLeft { seat: id });
                return;
            }
            if self.racing.as_ref().is_some_and(|racing| racing.done.is_some()) {
                self.racing = None;
            }
            if let Some(race) = self.own_here(races) {
                if self.hand.asks.is_some_and(|(asked, _)| asked == race) {
                    races.planted.retain(|other| other.id != race);
                    self.hand.asks = None;
                    events.push(Event::FlagsUp { seat: id });
                } else {
                    self.hand.asks = Some((race, ASKS));
                }
                return;
            }
            (self.hand.waits, self.hand.middle) = (WAITS, false);
        }
        // In the air it waits until there is something to plant it in.
        if self.hand.waits > 0 && self.runner.mode == Mode::Ground {
            self.hand.waits = 0;
            match &self.racing {
                _ if self.hand.middle => self.plants_middle(index, events),
                None => self.plants_first(index, races, events),
                Some(_) => self.plants_second(index, moves, races, tick, events),
            }
        }
    }

    /// The race one may forbid the ground in now, and whether it is forbidden: one of their own
    /// that they have just run with no touch of it, which no one else has a time in.
    pub fn may_forbid(&self, races: &Races) -> Option<(u32, bool)> {
        let racing = self.racing.as_ref()?;
        let (Some(Course::Planted(id)), Some(done)) = (racing.course, racing.done) else {
            return None;
        };
        let race = races.race(id).filter(|race| race.who == self.who)?;
        // A second flag may be on the ground: whoever comes down to it is there before they touch.
        if is_ground(race.start.at) && race.rules.by.is_empty() {
            return None;
        }
        let clean = racing.touched.is_none_or(|at| is_there(at, race.finish));
        let [own] = &race.runs[..] else {
            return None;
        };
        (clean && own.who == self.who && own.steps == done.steps && !own.old).then_some((id, race.rules.no_ground))
    }

    /// Out of whatever they are at with flags, as one who is somewhere else at once.
    pub(crate) fn no_race(&mut self) {
        (self.racing, self.hand) = (None, Hand::default());
    }

    fn told_no(&mut self, no: No) {
        self.hand.no = Some((no, ASKS));
    }

    fn plants_first(&mut self, index: usize, races: &Races, events: &mut Vec<Event>) {
        let at = self.runner.pos;
        if home::inside(at) && Thing::near(at).is_some() || !stands(at) {
            return self.told_no(No::NotHere);
        }
        if races.planted.iter().filter(|race| race.who == self.who).count() >= EACH {
            return self.told_no(No::TooMany);
        }
        let rested = self.runner.vel.length() < REST;
        let start = Flag { at, heading: self.heading };
        let since = (!rested).then_some(0);
        self.racing = Some(Racing { since, rested, ..racing_of(start) });
        events.push(Event::FlagPlanted { seat: index as u32, at });
    }

    /// A middle flag where they stand, or the one that is there taken up again.
    fn plants_middle(&mut self, index: usize, events: &mut Vec<Event>) {
        let (at, id) = (self.runner.pos, index as u32);
        let Some(racing) = self.racing.as_mut().filter(|racing| racing.course.is_none()) else {
            return;
        };
        if let Some(k) = racing.by.iter().position(|flag| (*flag - at).length() < NEAR) {
            racing.by.remove(k);
            // What was the first is another now, or none.
            racing.touched = racing.touched.or((k == 0 && is_ground(racing.start.at)).then_some(racing.start.at));
            events.push(Event::FlagsUp { seat: id });
            return;
        }
        let near = racing.by.iter().chain([&racing.start.at]).any(|flag| (*flag - at).length() < BETWEEN);
        let no = if near {
            No::TooClose
        } else if racing.by.len() >= MIDDLES {
            No::NoMore
        } else if home::inside(at) && Thing::near(at).is_some() || !stands(at) {
            No::NotHere
        } else {
            if racing.by.is_empty() && is_ground(racing.start.at) {
                racing.touched = None;
            }
            racing.by.push(at);
            events.push(Event::FlagPlanted { seat: id, at });
            return;
        };
        self.told_no(no);
    }

    fn plants_second(&mut self, index: usize, moves: &Moves, races: &mut Races, tick: u32, events: &mut Vec<Event>) {
        let (at, id) = (self.runner.pos, index as u32);
        let Some(racing) = self.racing.take_if(|racing| racing.course.is_none()) else {
            return;
        };
        let off = (at - racing.start.at).length();
        if off < NEAR {
            // Back at the first with no way gone: it is taken up again.
            events.push(Event::FlagsUp { seat: id });
            return;
        }
        if off < APART {
            self.racing = Some(racing);
            return self.told_no(No::TooNear);
        }
        // Room for a new one: the oldest of someone who has left goes.
        if races.planted.len() >= MOST {
            let gone = races.planted.iter().position(|race| !races.here.contains(&race.who)).unwrap_or(0);
            races.planted.remove(gone);
        }
        let (who, top) = (self.who, self.top());
        let course = Course::Planted(races.next);
        let rules = Rules { by: racing.by, no_ground: false };
        let number = rules.number();
        races.planted.push(Race { id: races.next, who, top, start: racing.start, finish: at, rules, runs: Vec::new() });
        races.next = races.next.wrapping_add(1);
        events.push(Event::RacePlanted { seat: id });
        let steps = racing.since.filter(|steps| racing.rested && *steps > 0);
        let mut news = News { who, top, planted: true, title: races.title(course), steps, at: tick };
        let done = steps.map(|steps| {
            let mut track = racing.track;
            track.add(steps, &self.runner, true);
            let ground = Ground::of(&track, &town().solids, moves);
            races.take(course, Run { who, top, steps, track, ground, old: false, rules: number, style: self.look.style() });
            Done { steps, place: 0, own: None, best: None, since: 0 }
        });
        news.steps = steps;
        races.tells(news);
        self.racing = done.map(|done| Racing { course: Some(course), touched: racing.touched, done: Some(done), ..racing_of(racing.start) });
    }

    /// The clock and the way of one who races, after their runner's step, which `want` moved.
    pub(crate) fn races(&mut self, index: usize, want: Want, moves: &Moves, races: &mut Races, tick: u32, events: &mut Vec<Event>) {
        let place = self.place();
        let Some(racing) = &mut self.racing else {
            return;
        };
        let id = index as u32;
        if let Some(done) = &mut racing.done {
            done.since = done.since.saturating_add(1);
            let far = racing.course.and_then(|course| races.ends(course)).is_none_or(|(_, finish)| (finish - self.runner.pos).length() > LEAVES);
            if far {
                self.racing = None;
            }
            return;
        }
        // The flags were taken up meanwhile.
        let ends = match racing.course {
            Some(course) => match races.ends(course) {
                Some((_, finish)) => Some((course, finish)),
                None => {
                    self.racing = None;
                    events.push(Event::RaceLeft { seat: id });
                    return;
                }
            },
            None => None,
        };
        if let Some(lost) = &mut racing.lost {
            *lost += 1;
            if *lost > BACK && let Some((course, _)) = ends {
                self.on_the_mark(course, races, events, index);
                if let Some(racing) = &mut self.racing {
                    racing.held = true;
                }
            }
            return;
        }
        let since = match racing.since {
            Some(since) => since + 1,
            None if want == Want::default() => return,
            None => {
                events.push(Event::SetOff { seat: id });
                1
            }
        };
        racing.since = Some(since);
        if since > LONGEST {
            self.racing = None;
            self.hand.no = Some((No::TooLong, ASKS));
            events.push(Event::RaceLeft { seat: id });
            return;
        }
        racing.told = racing.told.and_then(|(told, left)| (left > 1).then(|| (told, left - 1)));
        let there = ends.is_some_and(|(course, finish)| {
            let rules = races.rules(course);
            let been = racing.been | rules.passed(self.runner.pos);
            if been != racing.been {
                let up = |been: u32| rules.no_ground && Rules::is_up(racing.start.at, been);
                let told = if up(been) && !up(racing.been) { Told::OffGround } else { Told::Passed };
                (racing.been, racing.told) = (been, Some((told, PASSED)));
                events.push(Event::WentBy { seat: id });
            }
            let there = is_there(self.runner.pos, finish);
            let was = std::mem::replace(&mut racing.there, there);
            if there && !was && been != rules.all() {
                racing.told = Some((Told::Missed, MISSED));
                events.push(Event::Missed { seat: id });
            }
            there && been == rules.all()
        });
        // A way that is marked out has been by each middle flag as it is planted.
        let been = if ends.is_none() { u32::from(!racing.by.is_empty()) } else { racing.been };
        if racing.touched.is_none() && Rules::is_up(racing.start.at, been) && touches(&self.runner) {
            racing.touched = Some(self.runner.pos);
        }
        if since == 1 {
            // Where it stood on the mark.
            let mark = Runner::new(racing.start.at, racing.start.heading);
            racing.track.add(0, &mark, false);
        }
        racing.track.add(since, &self.runner, there);
        if let Some((course, _)) = ends {
            for pale in &mut racing.pales {
                if let Some(run) = (races.runs(course).iter()).find(|run| run.who == pale.who && run.steps == pale.steps) {
                    pale.step(&run.track, since, place, moves);
                }
            }
        }
        let Some((course, _)) = ends.filter(|_| there) else {
            // Whoever comes down on the second flag's ground is there before they touch it.
            if racing.touched.is_some() && ends.is_some_and(|(course, _)| races.rules(course).no_ground) {
                racing.lost = Some(0);
                events.push(Event::Grounded { seat: id });
            }
            return;
        };
        let track = std::mem::take(&mut racing.track);
        let (who, top) = (self.who, self.look.get(Row::TopColor) as u8);
        let runs = races.runs(course);
        // A time of an older game is none to beat.
        let own = runs.iter().find(|run| run.who == who && !run.old).map(|run| run.steps);
        let best = runs.first().filter(|run| !run.old).map(|run| (run.steps, run.top));
        let ground = Ground::of(&track, &town().solids, moves);
        let (at, kept) = races.take(course, Run { who, top, steps: since, track, ground, old: false, rules: races.rules(course).number(), style: self.look.style() });
        let first = kept && at == 0;
        racing.done = Some(Done { steps: since, place: at as u32, own, best, since: 0 });
        racing.pales.clear();
        events.push(Event::Raced { seat: id, steps: since, best: first });
        if first && best.is_some() {
            races.tells(News { who, top, planted: false, title: races.title(course), steps: Some(since), at: tick });
        }
    }
}

impl Seat {
    /// What of `want` moves them: nothing on the mark they were put back on, until all is let go.
    pub(crate) fn on_hold(&mut self, want: Want) -> Want {
        match self.racing.as_mut().filter(|racing| racing.held) {
            Some(racing) if want == Want::default() => racing.held = false,
            Some(_) => return Want::default(),
            None => {}
        }
        want
    }
}

/// A go that is on the mark.
fn racing_of(start: Flag) -> Racing {
    Racing {
        course: None,
        start,
        since: None,
        rested: true,
        by: Vec::new(),
        been: 0,
        there: false,
        told: None,
        touched: None,
        lost: None,
        held: false,
        track: Track::default(),
        pales: Vec::new(),
        done: None,
    }
}

impl World {
    /// Who plays each seat, which times and flags go by: a member of a shared world by their
    /// number in it, which stays theirs from evening to evening, and else a number of their own
    /// for as long as they are in.
    pub(crate) fn who_is_who(&mut self, inputs: &[Input]) {
        self.races.here.clear();
        for (seat, input) in self.seats.iter_mut().zip(inputs) {
            let Some(seat) = seat else { continue };
            if input.member != 0 {
                seat.who = u32::from(input.member);
            } else if seat.who == 0 {
                self.races.came = self.races.came.wrapping_add(1);
                seat.who = GUESTS.wrapping_add(self.races.came);
            }
            self.races.here.push(seat.who);
            if seat.here {
                self.races.paint(seat.who, seat.top());
            }
        }
    }
}
