//! Tag: one of those who play is it, a touch passes it on, and whoever has been it for the
//! least time when the round is over wins. It is started on the phone, `src/phone.rs`, and
//! picks up every friend who is free, near where the one who starts it stands.
//!
//! A [`Round`] is the state's, `World::tag`, one for all who play and none when no one does. It
//! is stepped after every runner, so that who is touched is by where all of them are, and not
//! by whose seat comes first. `src/tag_seen.rs` draws it all, and `docs/tag.md` is the design.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::areas::taghouse;
use crate::look::Row;
use crate::runner::{Mode, Moves, RUNNER, Runner};
use crate::town::town;
use crate::{Event, FLASH, SEATS, Seat, Start, World};

/// How long a round may be, in minutes, and which of them it is unless one says so.
pub const MINUTES: [u32; 3] = [2, 3, 5];
pub const USUAL: u32 = 1;
/// Steps at the start in which no one can be tagged, and for how many of them the one who is
/// it stands still.
pub const FREE: u32 = 5 * 60;
pub const HELD: u32 = 3 * 60;
/// How near a touch is, seen from above, and how far one body may be over the other, in units.
pub const REACH: f32 = 9.0;
pub const SPARE: f32 = 3.0;
/// Steps one who was it cannot be touched for, nor one who comes in late, and steps the new one
/// cannot touch for.
pub const SAFE: u32 = 2 * 60;
pub const WAITS: u32 = 60;
/// How much faster the one who is it runs and sprints than all others, how much more that is each
/// [`EVERY`] steps they stay it, and the most it comes to. It is what it was at the next touch.
pub const FASTER: f32 = 1.05;
pub const GROWS: f32 = 0.01;
pub const EVERY: u32 = 5 * 60;
pub const FASTEST: f32 = 1.12;
/// Steps the table is shown for when a round is over, and for how many of them no other can be
/// started: who is on the phone as the time is up had another button under their thumb.
pub const SHOWN: u32 = 8 * 60;
pub const SETTLES: u32 = 2 * 60;
/// Steps what is new is told for, and how much of it at once.
pub const TOLD: u32 = 4 * 60;
const NEWS: usize = 2;
/// How far apart they are put at the start, in units, and how far round it a place is looked for.
pub const SPREAD: f32 = 14.0;
const RINGS: [f32; 10] = [15.0, 23.0, 32.0, 42.0, 54.0, 68.0, 84.0, 104.0, 130.0, 160.0];
const ROUND: usize = 12;
/// How far over or under where one stands is still the same floor, and how far down another is
/// looked for.
const LEVEL: f32 = 6.0;
const DOWN: f32 = 500.0;
/// In a round that stays in the tag house, who is out of it and no higher than this is put back
/// in at a door. Off the roof one falls first.
const OUT: f32 = 24.0;
/// How far a floor over or under one counts there for who is nearest, in units: about the way up
/// a flight of stairs and to it.
const A_FLOOR: f32 = 160.0;

/// One who is in a round, or was.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Player {
    pub seat: u8,
    /// Who they are, as flags have it, and the color of the top they were last seen in.
    pub who: u32,
    pub top: u8,
    /// The steps they have been it.
    pub steps: u32,
    /// Whether they are in it still. What one had who left is theirs again if they come back.
    pub plays: bool,
    /// Steps they cannot be touched for still.
    pub safe: u32,
    /// Whether they went out as the one who is it, which they are again if they come back.
    pub owes: bool,
    /// Steps they are still told for that they were put back into the house.
    #[serde(default)]
    pub back: u32,
}

/// What is told of a round.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum What {
    Began,
    Tagged,
    Joined,
    Left,
}

/// Something new: who did it, and who is it now where that is another, each with their top.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct News {
    pub what: What,
    pub who: (u32, u8),
    pub next: Option<(u32, u8)>,
    pub at: u32,
}

/// A round of tag.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Round {
    pub minutes: u32,
    /// Steps since it began, the first [`FREE`] of them before anyone can be tagged.
    pub since: u32,
    /// The seat of the one who is it, and where they were last.
    pub it: u8,
    pub at: Vec3,
    /// The seat of the one who started it, while they are in it.
    pub by: Option<u8>,
    /// By their seats.
    pub players: Vec<Player>,
    /// Steps the one who is it cannot touch anyone for still, and how many they have been it
    /// without a break.
    pub waits: u32,
    pub hunts: u32,
    pub news: Vec<News>,
    /// Steps since it was over.
    pub over: Option<u32>,
    /// Whether it began in the tag house, and stays in there.
    #[serde(default)]
    pub inside: bool,
}

/// What one may do about tag on the phone. A start has the place of its length in [`MINUTES`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    Start(u32),
    Join,
    Leave,
    End,
}

/// What the page has to press for the player of a seat, and whether each can be pressed:
/// `friends` is how many would play with them, and `trains` whether they are at a training place.
pub fn asks(round: Option<&Round>, seat: usize, long: u32, friends: usize, trains: bool) -> Vec<(Ask, bool)> {
    let Some(on) = round.filter(|round| round.on()) else {
        return vec![(Ask::Start(long), friends > 0 && !trains && round.is_none_or(Round::settled))];
    };
    let mut asks = vec![if on.plays(seat) { (Ask::Leave, true) } else { (Ask::Join, !trains) }];
    if on.ends(seat) {
        asks.push((Ask::End, true));
    }
    asks
}

impl Round {
    /// Whether it goes on, and is not only told of.
    pub fn on(&self) -> bool {
        self.over.is_none()
    }

    /// Whether it has been over for long enough for another to be started.
    pub fn settled(&self) -> bool {
        self.over.is_some_and(|over| over >= SETTLES)
    }

    /// Its length by its place in [`MINUTES`].
    pub fn long(&self) -> u32 {
        MINUTES.iter().position(|minutes| *minutes == self.minutes).map_or(USUAL, |k| k as u32)
    }

    /// Whether the player of a seat is in it.
    pub fn plays(&self, seat: usize) -> bool {
        self.playing().any(|player| usize::from(player.seat) == seat)
    }

    pub fn playing(&self) -> impl Iterator<Item = &Player> {
        self.players.iter().filter(|player| player.plays)
    }

    /// Whether `who` in a seat is in it, and no one who came to that seat after it was over.
    pub fn has(&self, seat: usize, who: u32) -> bool {
        self.playing().any(|player| usize::from(player.seat) == seat && player.who == who)
    }

    /// Whether `who` is out of it and would be it again on coming back.
    pub fn owes(&self, who: u32) -> bool {
        self.players.iter().any(|player| player.who == who && !player.plays && player.owes)
    }

    /// The steps the player of a seat cannot be touched for still.
    pub fn safe(&self, seat: usize) -> u32 {
        self.playing().find(|player| usize::from(player.seat) == seat).map_or(0, |player| player.safe)
    }

    /// Whether the player of a seat is it, as long as it goes on.
    pub fn is_it(&self, seat: usize) -> bool {
        self.on() && usize::from(self.it) == seat
    }

    /// Whether a touch counts by now.
    pub fn counts(&self) -> bool {
        self.on() && self.since >= FREE
    }

    /// Whether a seat has to stand still while the others get away.
    pub fn holds(&self, seat: usize) -> bool {
        self.is_it(seat) && self.since < HELD
    }

    /// Whether the player of a seat may end it: the one who started it, or anyone once they
    /// are gone.
    pub fn ends(&self, seat: usize) -> bool {
        self.by.is_none_or(|by| usize::from(by) == seat)
    }

    /// The steps that are left, all of them while no one can be tagged yet.
    pub fn left(&self) -> u32 {
        (FREE + self.minutes * 60 * 60).saturating_sub(self.since.max(FREE))
    }

    /// The moves of a seat's runner where they are not those of all: the one who is it is a
    /// little faster.
    pub fn moves(&self, seat: usize, moves: &Moves) -> Option<Moves> {
        let faster = self.faster();
        self.is_it(seat).then(|| Moves { run_speed: moves.run_speed * faster, sprint_speed: moves.sprint_speed * faster, ..moves.clone() })
    }

    /// How much faster the one who is it is by now.
    pub fn faster(&self) -> f32 {
        (FASTER + GROWS * (self.hunts / EVERY) as f32).min(FASTEST)
    }

    /// The nearest of the others to the one who is it, one who is safe only where all are, or the
    /// one who is it to all others: who that is, how far off they are and where.
    pub fn sought(&self, seat: usize, seats: &[Option<Seat>]) -> Option<(&Player, f32, Vec3)> {
        let own = seats.get(seat)?.as_ref()?.runner.pos;
        // Who is right overhead is not near.
        let way = |at: Vec3| if self.inside { (at - own).ground().length() + A_FLOOR * self.floors(own, at).unsigned_abs() as f32 } else { (at - own).length() };
        let others = self.playing().filter(|player| usize::from(player.seat) != seat && (self.is_it(seat) || player.seat == self.it));
        let far = others.filter_map(|player| {
            let at = seats.get(usize::from(player.seat))?.as_ref()?.runner.pos;
            Some((player, way(at), at))
        });
        let safe = |player: &Player| self.is_it(seat) && player.safe > 0;
        let (player, _, at) = far.min_by(|one, other| safe(one.0).cmp(&safe(other.0)).then(one.1.total_cmp(&other.1)))?;
        Some((player, (at - own).length(), at))
    }

    /// How many floors `at` is over `own` in a round in the house, less than none for under it, and
    /// none in any other round.
    pub fn floors(&self, own: Vec3, at: Vec3) -> i32 {
        if self.inside { taghouse::floor_of(at.z) as i32 - taghouse::floor_of(own.z) as i32 } else { 0 }
    }

    /// The steps the player of a seat is still told for that they were put back into the house.
    pub fn back(&self, seat: usize) -> u32 {
        self.playing().find(|player| usize::from(player.seat) == seat).map_or(0, |player| player.back)
    }

    /// The way from one who is in it to who they seek, or flee, seen from above.
    pub fn toward(&self, seat: usize, seats: &[Option<Seat>]) -> Option<Vec2> {
        if !self.on() || !self.plays(seat) {
            return None;
        }
        let (_, _, at) = self.sought(seat, seats)?;
        Some((at - seats[seat].as_ref()?.runner.pos).ground())
    }

    /// Those who are in it, the least time as it first.
    pub fn table(&self) -> Vec<&Player> {
        let mut table: Vec<&Player> = self.playing().collect();
        table.sort_by_key(|player| (player.steps, player.seat));
        table
    }

    /// Who wins: all who have the least time, and no one where there was no one to play with or
    /// none was it for a step.
    pub fn winners(&self) -> Vec<&Player> {
        let table = self.table();
        if table.len() < 2 || table.iter().all(|player| player.steps == 0) {
            return Vec::new();
        }
        table.iter().filter(|player| player.steps == table[0].steps).copied().collect()
    }

    /// A bit for the seat of each who plays, for who hears of it.
    fn bits(&self) -> u32 {
        self.playing().fold(0, |bits, player| bits | 1 << player.seat)
    }

    fn whose(&self, seat: u8) -> (u32, u8) {
        self.players.iter().find(|player| player.seat == seat).map_or((0, 0), |player| (player.who, player.top))
    }

    fn tells(&mut self, what: What, who: (u32, u8), next: Option<(u32, u8)>, at: u32) {
        self.news.push(News { what, who, next, at });
        if self.news.len() > NEWS {
            self.news.remove(0);
        }
    }

    /// Another is it: they wait before they can touch, and who was it, if still in, is safe.
    fn passes(&mut self, to: u8) {
        for player in self.players.iter_mut().filter(|player| player.plays) {
            if player.seat == to {
                (player.safe, player.owes) = (0, false);
            } else if player.seat == self.it {
                player.safe = SAFE;
            }
        }
        (self.it, self.waits, self.hunts) = (to, WAITS, 0);
    }

    /// Takes one in who came later. They begin with as much time as the others have had each,
    /// or with their own if that is more, so that no one wins by coming late or by going out
    /// and in. One who is new to it is safe at first, and one who went out as the one who is it
    /// is it again, or going would be a way to be rid of it.
    fn takes(&mut self, seat: u8, who: u32, top: u8) {
        let (all, count) = self.playing().fold((0, 0), |(all, count), player| (all + player.steps, count + 1));
        let usual = all / count.max(1);
        let had = self.players.iter().find(|player| player.who == who).map(|player| (player.steps, player.owes));
        let (steps, owes) = had.unwrap_or((0, false));
        self.players.retain(|player| player.seat != seat && player.who != who);
        let at = self.players.iter().take_while(|player| player.seat < seat).count();
        let safe = if had.is_none() { SAFE } else { 0 };
        self.players.insert(at, Player { seat, who, top, steps: steps.max(usual), plays: true, safe, owes: false, back: 0 });
        if owes {
            self.passes(seat);
        }
    }

    /// What a state holds of a round is what can be.
    pub fn check(&self, seats: &[Option<Seat>]) -> Result<(), String> {
        let sorted = self.players.windows(2).all(|two| two[0].seat < two[1].seat);
        if !sorted || !MINUTES.contains(&self.minutes) || self.news.len() > NEWS || self.players.iter().any(|player| usize::from(player.seat) >= SEATS) {
            return Err(format!("a round of tag that cannot be: {self:?}"));
        }
        if self.over.is_some_and(|over| over > SHOWN) || self.players.iter().any(|player| player.steps > self.since) {
            return Err(format!("a round of tag has gone on for too long: {self:?}"));
        }
        if self.waits > WAITS || self.players.iter().any(|player| player.safe > SAFE || player.back > TOLD || player.plays && player.owes) {
            return Err(format!("a round of tag with one who waits, or is safe, for too long: {self:?}"));
        }
        if !self.on() {
            return Ok(());
        }
        if self.playing().count() < 2 || !self.plays(usize::from(self.it)) || self.left() == 0 {
            return Err(format!("a round of tag that should be over: {self:?}"));
        }
        for player in self.playing() {
            let own = seats.get(usize::from(player.seat)).and_then(Option::as_ref);
            if own.is_none_or(|own| own.who != player.who || !own.here || own.run.is_some() || own.racing.is_some()) {
                return Err(format!("player {} is in a round of tag and elsewhere", player.seat));
            }
        }
        Ok(())
    }
}

/// How far apart two runners are for a touch, or none for two out of reach of one another. A
/// wall or a floor between them is not asked for here.
pub fn reach(one: &Runner, other: &Runner) -> Option<f32> {
    let off = one.pos - other.pos;
    let (low, high) = if off.z > 0.0 { (other, one) } else { (one, other) };
    let gap = high.pos.z - (low.pos.z + low.body().height);
    (off.ground().length() <= REACH && gap <= SPARE).then(|| off.length())
}

/// The middle of a body, where a touch is from and to.
fn chest(runner: &Runner) -> Vec3 {
    let body = runner.body();
    runner.pos + vec3(0.0, 0.0, body.height * 0.6)
}

/// Whether `one` can touch `other`: in reach, and nothing solid between them.
pub fn touches(one: &Runner, other: &Runner) -> Option<f32> {
    reach(one, other).filter(|_| town().solids.ray(chest(one), chest(other)).is_none())
}

/// Whether one can stand at `at` and take a step to every side, and it is dry.
fn stands(at: Vec3) -> bool {
    let town = town();
    let under = |way: Vec2| town.solids.floor(at + way.at_height(3.0), 6.0).is_some();
    let wide = [vec2(3.0, 0.0), vec2(-3.0, 0.0), vec2(0.0, 3.0), vec2(0.0, -3.0), Vec2::ZERO].into_iter().all(under);
    wide && town.solids.fits(&RUNNER.body, at) && !(town.place().wet)(at)
}

/// Places round `from`, the nearest first: those on its own floor and in sight of it, and then
/// those further down, under open air that is in sight of it.
fn spots(from: Vec3) -> impl Iterator<Item = Vec3> {
    let solids = &town().solids;
    let eye = from + vec3(0.0, 0.0, 9.0);
    let ways = move |ring: f32| (0..ROUND).map(move |k| Vec2::from_angle((k as f32 + 0.5) * std::f32::consts::TAU / ROUND as f32) * ring);
    let near = RINGS.into_iter().take(6).flat_map(ways).filter_map(move |way| {
        let floor = solids.floor(from + way.at_height(LEVEL), LEVEL * 2.0)?.at;
        solids.ray(eye, floor + vec3(0.0, 0.0, 9.0)).is_none().then_some(floor)
    });
    let under = std::iter::once(0.0).chain(RINGS).flat_map(ways).filter_map(move |way| {
        let over = eye + way.at_height(0.0);
        let floor = solids.floor(over, DOWN)?.at;
        solids.ray(eye, over).is_none().then_some(floor)
    });
    near.chain(under).filter(|at| stands(*at))
}

/// Where a round begins, for the one who starts it from where their runner is, the first, and
/// `others` more: each on ground with room to stand and clear of the rest, and the way they
/// face, which is outward for all but the first. In the tag house all of them are in it.
pub fn places(from: &Runner, heading: f32, others: usize) -> Vec<(Vec3, f32)> {
    let house = taghouse::inside(from.pos);
    let there = |at: &Vec3| taghouse::inside(*at) == house;
    let own = from.mode == Mode::Ground && stands(from.pos);
    let first = if own { Some(from.pos) } else { spots(from.pos).find(there) };
    // Out at sea there is no ground: the street has some.
    let other = if house { Start::Taghouse } else { Start::Street };
    let first = first.unwrap_or_else(|| other.slot(0).0);
    let mut places = vec![(first, heading)];
    for at in spots(first).filter(there) {
        if places.len() > others {
            break;
        }
        if places.iter().all(|(other, _)| (*other - at).length() >= SPREAD) {
            places.push((at, (at - first).ground().angle()));
        }
    }
    for seat in places.len()..=others {
        places.push(other.slot(seat));
    }
    places
}

impl Seat {
    /// What keeps them out of a round that a friend starts, if anything does.
    pub fn busy(&self) -> Option<&'static str> {
        let races = self.racing.as_ref().is_some_and(|racing| racing.done.is_none());
        match () {
            () if self.run.is_some() => Some("training"),
            () if self.menu.is_some() => Some("in a menu"),
            () if races => Some("in a race"),
            () => None,
        }
    }

    /// Out of a race and with the phone in the pocket, as one who begins to play tag.
    fn frees_up(&mut self, index: usize, events: &mut Vec<Event>) {
        if self.phone.is_some() {
            self.puts_away(index, events);
        }
        if self.racing.as_ref().is_some_and(|racing| racing.done.is_none()) {
            events.push(Event::RaceLeft { seat: index as u32 });
        }
        self.no_race();
        self.asks = 0;
    }
}

impl World {
    /// The seats of those who would be in a round that `starter` begins, theirs among them.
    pub fn would_play(&self, starter: usize) -> Vec<usize> {
        let is_in = |seat: &usize| *seat == starter || self.seat(*seat).is_some_and(|own| own.here && own.busy().is_none());
        (0..self.seats.len()).filter(is_in).collect()
    }

    /// Friends see them from here on, as one who has moved.
    fn arrives(&mut self, index: usize) {
        let others = self.others(index);
        if let Some(own) = self.seats[index].as_mut().filter(|own| !own.here) {
            own.here = true;
            own.look = own.look.apart(&others);
        }
    }

    fn begins(&mut self, starter: usize, long: u32, events: &mut Vec<Event>) {
        let seats = self.would_play(starter);
        let Some(own) = self.seat(starter).filter(|own| own.run.is_none() && seats.len() > 1) else {
            return;
        };
        let mut places = places(&own.runner, own.heading, seats.len() - 1);
        let first = places.remove(0);
        self.arrives(starter);
        let mut places = places.into_iter();
        let mut players = Vec::new();
        for &seat in &seats {
            let place = if seat == starter { Some(first) } else { places.next() };
            let (Some(own), Some((at, heading))) = (self.seats[seat].as_mut(), place) else { continue };
            own.frees_up(seat, events);
            own.put(at, heading);
            own.flash = FLASH;
            players.push(Player { seat: seat as u8, who: own.who, top: own.look.get(Row::TopColor) as u8, steps: 0, plays: true, safe: 0, owes: false, back: 0 });
        }
        let it = seats[self.rng.index(seats.len())];
        let at = self.seat(it).map_or(first.0, |own| own.runner.pos);
        let minutes = MINUTES[long as usize % MINUTES.len()];
        let mut round = Round { minutes, since: 0, it: it as u8, at, by: Some(starter as u8), players, waits: 0, hunts: 0, news: Vec::new(), over: None, inside: taghouse::inside(first.0) };
        round.tells(What::Began, round.whose(starter as u8), Some(round.whose(it as u8)), self.tick);
        events.push(Event::TagBegan { seat: starter as u32, it: it as u32, players: round.bits() });
        self.tag = Some(round);
    }

    /// Does what was asked for on the phones.
    fn asked(&mut self, index: usize, ask: Ask, events: &mut Vec<Event>) {
        let on = self.tag.as_ref().is_some_and(Round::on);
        match ask {
            Ask::Start(long) if self.tag.as_ref().is_none_or(Round::settled) => self.begins(index, long, events),
            Ask::Join if on && self.seat(index).is_some_and(|own| own.run.is_none()) => {
                self.arrives(index);
                if let (Some(own), Some(round)) = (&mut self.seats[index], &mut self.tag)
                    && !round.plays(index)
                {
                    own.frees_up(index, events);
                    round.takes(index as u8, own.who, own.look.get(Row::TopColor) as u8);
                    let again = round.is_it(index);
                    round.tells(What::Joined, round.whose(index as u8), again.then(|| round.whose(index as u8)), self.tick);
                    events.push(Event::TagJoined { seat: index as u32, players: round.bits() });
                    if again {
                        events.push(Event::Tagged { seat: index as u32, by: None, players: round.bits() });
                    }
                }
            }
            Ask::Leave => self.leave(&[index], events),
            Ask::End => {
                if let Some(round) = self.tag.as_mut().filter(|round| round.on() && round.ends(index)) {
                    ends(round, events);
                }
            }
            _ => {}
        }
    }

    /// Takes seats out of the round. If one of them is it, the nearest of the rest is.
    fn leave(&mut self, seats: &[usize], events: &mut Vec<Event>) {
        let Some(round) = self.tag.as_mut().filter(|round| round.on()) else {
            return;
        };
        let gone: Vec<u8> = round.playing().map(|player| player.seat).filter(|seat| seats.contains(&usize::from(*seat))).collect();
        if gone.is_empty() {
            return;
        }
        let bits = round.bits();
        let it = round.it;
        for player in round.players.iter_mut().filter(|player| gone.contains(&player.seat)) {
            (player.plays, player.safe, player.owes) = (false, 0, player.seat == it);
        }
        round.by = round.by.filter(|by| !gone.contains(by));
        let mut next = None;
        if gone.contains(&round.it) {
            let off = |player: &Player| self.seats[usize::from(player.seat)].as_ref().map(|own| (own.runner.pos - round.at).length());
            next = nearest(round.playing().filter_map(|player| Some((off(player)?, player.seat))));
            if let Some(next) = next {
                round.passes(next);
            }
        }
        for &seat in &gone {
            let next = next.filter(|_| seat == gone[gone.len() - 1]).map(|next| round.whose(next));
            round.tells(What::Left, round.whose(seat), next, self.tick);
            events.push(Event::TagLeft { seat: u32::from(seat), players: bits });
        }
        if round.playing().count() < 2 {
            ends(round, events);
        } else if let Some(next) = next {
            events.push(Event::Tagged { seat: u32::from(next), by: None, players: round.bits() });
        }
    }

    /// Puts who plays in the tag house and has got out of it, or joined from elsewhere, back in at
    /// the nearest door, where whoever is after them is.
    fn keeps_in(&mut self) {
        let Some(round) = self.tag.as_mut().filter(|round| round.on() && round.inside) else {
            return;
        };
        for player in round.players.iter_mut().filter(|player| player.plays) {
            player.back = player.back.saturating_sub(1);
            let Some(own) = &mut self.seats[usize::from(player.seat)] else { continue };
            let at = own.runner.pos;
            if taghouse::inside(at) || at.z > OUT {
                continue;
            }
            let [one, other] = taghouse::doors();
            let (door, heading) = if (one.0 - at).length() <= (other.0 - at).length() { one } else { other };
            own.put(door, heading);
            own.flash = FLASH;
            player.back = TOLD;
        }
    }

    /// A step of the round, after every runner's own: what was asked for on the phones, who is
    /// no more in it, `home` among them, the time, and who is touched.
    pub(crate) fn tags(&mut self, asked: &[(usize, Ask)], home: &[usize], events: &mut Vec<Event>) {
        let began = self.tag.as_ref().is_some_and(Round::on);
        let away = |player: &&Player| {
            let seat = usize::from(player.seat);
            let own = self.seat(seat).filter(|own| own.who == player.who);
            home.contains(&seat) || own.is_none_or(|own| own.run.is_some() || own.racing.is_some())
        };
        let gone: Vec<usize> = self.tag.iter().flat_map(|round| round.playing().filter(away)).map(|player| usize::from(player.seat)).collect();
        self.leave(&gone, events);
        for (index, ask) in asked {
            self.asked(*index, *ask, events);
        }
        self.keeps_in();
        let tick = self.tick;
        let seats = &self.seats;
        let Some(round) = &mut self.tag else {
            return;
        };
        round.news.retain(|news| tick.wrapping_sub(news.at) < TOLD);
        if let Some(over) = &mut round.over {
            *over += 1;
            if *over > SHOWN {
                self.tag = None;
            }
            return;
        }
        if !began {
            return;
        }
        for player in &mut round.players {
            if let Some(own) = seats[usize::from(player.seat)].as_ref().filter(|_| player.plays) {
                player.top = own.look.get(Row::TopColor) as u8;
            }
        }
        round.since += 1;
        if round.since == FREE {
            events.push(Event::TagOn { seat: u32::from(round.it), players: round.bits() });
        }
        if round.since > FREE {
            let it = round.it;
            round.players.iter_mut().filter(|player| player.seat == it).for_each(|player| player.steps += 1);
            round.hunts += 1;
        }
        if round.left() == 0 {
            ends(round, events);
            return;
        }
        round.waits = round.waits.saturating_sub(1);
        round.players.iter_mut().for_each(|player| player.safe = player.safe.saturating_sub(1));
        let Some(own) = &seats[usize::from(round.it)] else {
            return;
        };
        round.at = own.runner.pos;
        if !round.counts() || round.waits > 0 {
            return;
        }
        let others = round.playing().filter(|player| player.seat != round.it && player.safe == 0).map(|player| player.seat);
        let near = others.filter_map(|seat| Some((touches(&own.runner, &seats[usize::from(seat)].as_ref()?.runner)?, seat)));
        if let Some(next) = nearest(near) {
            let was = round.it;
            round.passes(next);
            round.at = seats[usize::from(next)].as_ref().map_or(round.at, |own| own.runner.pos);
            round.tells(What::Tagged, round.whose(was), Some(round.whose(next)), tick);
            events.push(Event::Tagged { seat: u32::from(next), by: Some(u32::from(was)), players: round.bits() });
        }
    }
}

fn ends(round: &mut Round, events: &mut Vec<Event>) {
    round.over = Some(0);
    // Who was it last is of no matter beside the table, but who went is why it is over.
    round.news.retain(|news| news.what == What::Left);
    events.push(Event::TagOver { players: round.bits() });
}

/// The nearest of some seats, and of two as near the lower one.
fn nearest(seats: impl Iterator<Item = (f32, u8)>) -> Option<u8> {
    let mut best: Option<(f32, u8)> = None;
    for (off, seat) in seats {
        if best.is_none_or(|(least, lowest)| off < least || off == least && seat < lowest) {
            best = Some((off, seat));
        }
    }
    best.map(|(_, seat)| seat)
}
