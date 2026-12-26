//! Races from one flag to another. Anyone plants a flag where they stand and a second where
//! they get to, and the way between is a race, by any route. It keeps each one's best time,
//! and the best few runs whole, which go along as pale runners with whoever tries it. The
//! long lines of the island, `b.flow` in its areas, are races that are there from the start.
//!
//! `Races` is the state's, one for all who play, and `Racing` is one player's go at a race, in
//! their `Seat`. A go begins on the mark, on one's feet and at rest, and the clock with the
//! first button, so a late start costs nothing and no one has a run-up. `src/flags.rs` draws it
//! all, and `docs/races.md` is the design.

use std::sync::OnceLock;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::areas::{Area, Level};
use crate::geom::Body;
use crate::home::{self, Thing};
use crate::look::Row;
use crate::older::Ground;
use crate::pale::Pale;
use crate::pose::Style;
use crate::runner::{Mode, Moves, RUNNER, Runner, Want};
use crate::town::town;
use crate::track::Track;
use crate::{Event, FLAG, FLASH, Seat, Tuning, USE, World};

/// How near a flag one uses it, in units.
pub const NEAR: f32 = 11.0;
/// How far round the second flag the race is over, and how far over and under it.
pub const ROUND: f32 = 10.0;
const HIGH: (f32, f32) = (-6.0, 18.0);
/// How far apart two flags of a race are at the least.
pub const APART: f32 = 40.0;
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
    /// How they ran, for the pale runner: only seen.
    #[serde(default)]
    pub style: Style,
}

// By reference, as serde calls it.
#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_false(value: &bool) -> bool {
    !*value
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
    /// For one that ends near where it begins, a place it goes by.
    pub by: Option<Vec3>,
}

/// What a line is called on a board, by its name.
const TITLES: [(&str, &str); 14] = [
    ("down over the white houses", "White houses"),
    ("over the market", "Over the market"),
    ("over the tall houses and down to the street", "Tall houses"),
    ("through the site to the harbor", "Building site"),
    ("down the boxes and over the boat", "Boxes and boat"),
    ("off the flats and out to sea", "Flats to the sea"),
    ("over the low walls and out along the boxes", "Park boxes"),
    ("along the sea", "Along the sea"),
    ("once round the yellow ring", "Yellow ring"),
    ("up the trunk and round the red trail", "Red trail"),
    ("from the ruins to the wood", "Ruins to the wood"),
    ("down the street over the traffic", "Over the traffic"),
    ("up the garage", "Up the garage"),
    ("from wall to wall", "Wall to wall"),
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
                let title = TITLES.iter().find(|(name, _)| *name == flow.name).map_or(flow.name, |(_, title)| title);
                let to = flow.legs.last().expect("a line has a leg").1;
                let by = ((to - flow.from).length() < APART).then(|| flow.legs[(flow.legs.len() - 1) / 2].1);
                let heading = (flow.legs[0].1 - flow.from).ground().angle();
                Trial { title, name: flow.name, level: flow.level, start: Flag { at: on(flow.from, heading), heading }, finish: on(to, heading), by }
            })
            .collect();
        trials.sort_by_key(|trial| trial.level);
        trials
    })
}

/// What a place is called in the name of a race that begins or ends there.
fn called(at: Vec3) -> &'static str {
    match Area::of(at.ground()) {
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
        let of_now = |runs: &mut Vec<Run>| {
            for run in runs.iter_mut() {
                run.old = !run.ground.is_as_it_was(solids, moves);
            }
            runs.sort_by_key(|run| (run.old, run.steps));
            // An old one that was among the best may be behind them now.
            runs.iter_mut().skip(WHOLE).for_each(|run| run.track = Track::default());
        };
        let mut races = Races { planted: kept.flags, next: kept.next, ..Races::default() };
        races.planted.iter_mut().for_each(|race| of_now(&mut race.runs));
        for (k, trial) in trials().iter().enumerate() {
            if let Some(board) = kept.trials.iter().find(|board| board.line == trial.name) {
                let mut runs = board.runs.clone();
                of_now(&mut runs);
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
            let on = !solids.fits(&RUNNER.body, race.finish - vec3(0.0, 0.0, 6.0));
            !(stands(race.start.at) && solids.fits(&slim(), race.finish) && on)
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
    /// Whether they have been by where the race goes by.
    pub by: bool,
    pub track: Track,
    pub pales: Vec<Pale>,
    pub done: Option<Done>,
}

/// Why a flag was not planted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum No {
    TooNear,
    TooMany,
    TooLong,
    NotHere,
}

/// What of flags a player is at beside a go: a press that waits for the ground, a question and
/// a no.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Hand {
    pub waits: u32,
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
        self.racing = Some(Racing { course: Some(course), start, since: None, rested: true, by: false, track: Track::default(), pales, done: None });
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
            self.hand.waits = WAITS;
        }
        // In the air it waits until there is something to plant it in.
        if self.hand.waits > 0 && self.runner.mode == Mode::Ground {
            self.hand.waits = 0;
            match &self.racing {
                None => self.plants_first(index, races, events),
                Some(_) => self.plants_second(index, moves, races, tick, events),
            }
        }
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
        self.racing = Some(Racing { course: None, start, since, rested, by: false, track: Track::default(), pales: Vec::new(), done: None });
        events.push(Event::FlagPlanted { seat: index as u32, at });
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
        races.planted.push(Race { id: races.next, who, top, start: racing.start, finish: at, runs: Vec::new() });
        races.next = races.next.wrapping_add(1);
        events.push(Event::RacePlanted { seat: id });
        let steps = racing.since.filter(|steps| racing.rested && *steps > 0);
        let mut news = News { who, top, planted: true, title: races.title(course), steps, at: tick };
        let done = steps.map(|steps| {
            let mut track = racing.track;
            track.add(steps, &self.runner, true);
            let ground = Ground::of(&track, &town().solids, moves);
            races.take(course, Run { who, top, steps, track, ground, old: false, style: self.look.style() });
            Done { steps, place: 0, own: None, best: None, since: 0 }
        });
        news.steps = steps;
        races.tells(news);
        self.racing = done.map(|done| Racing { course: Some(course), track: Track::default(), done: Some(done), ..racing_of(racing.start) });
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
        let there = ends.is_some_and(|(course, finish)| {
            if let Course::Trial(k) = course {
                racing.by |= trials()[usize::from(k)].by.is_none_or(|by| is_there(self.runner.pos, by));
            } else {
                racing.by = true;
            }
            racing.by && is_there(self.runner.pos, finish)
        });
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
            return;
        };
        let track = std::mem::take(&mut racing.track);
        let (who, top) = (self.who, self.look.get(Row::TopColor) as u8);
        let runs = races.runs(course);
        // A time of an older game is none to beat.
        let own = runs.iter().find(|run| run.who == who && !run.old).map(|run| run.steps);
        let best = runs.first().filter(|run| !run.old).map(|run| (run.steps, run.top));
        let ground = Ground::of(&track, &town().solids, moves);
        let (at, kept) = races.take(course, Run { who, top, steps: since, track, ground, old: false, style: self.look.style() });
        let first = kept && at == 0;
        racing.done = Some(Done { steps: since, place: at as u32, own, best, since: 0 });
        racing.pales.clear();
        events.push(Event::Raced { seat: id, steps: since, best: first });
        if first && best.is_some() {
            races.tells(News { who, top, planted: false, title: races.title(course), steps: Some(since), at: tick });
        }
    }
}

/// A go that is on the mark.
fn racing_of(start: Flag) -> Racing {
    Racing { course: None, start, since: None, rested: true, by: false, track: Track::default(), pales: Vec::new(), done: None }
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
