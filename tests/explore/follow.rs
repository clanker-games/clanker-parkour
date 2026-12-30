//! One who follows the dots of `src/guide.rs` through the game itself, by its buttons: along them
//! on foot, and up, down or over where they say so.

use engine::prelude::*;
use parkour::guide::Dot;
use parkour::net::{is_at, toward, walks};
use parkour::runner::{Mode, RUNNER};
use parkour::way::{By, Turn};
use parkour::{DROP, SEATS, SPRINT, Seat, World};

/// What one has in mind: a wall or a gap they are at, from which dot to which, and for how long.
#[derive(Clone, Copy, Debug, Default)]
pub struct Mind {
    at: Option<(Dot, Dot)>,
    on: u32,
    laid: u32,
    /// Where they last got on from, how long ago, and the dot they go to by itself when that is
    /// long: one who cut a corner stands beside a stair and not on it.
    still: (Vec3, u32),
    back: Option<Vec3>,
    /// How often dots were laid anew.
    pub again: u32,
}

impl Mind {
    /// The way they look and what they hold now, by the dots there are.
    fn holds(&mut self, seat: &Seat) -> Option<(f32, Input)> {
        let guide = seat.guide.as_ref()?;
        let runner = &seat.runner;
        if guide.laid < self.laid {
            (self.at, self.again) = (None, self.again + 1);
        }
        self.laid = guide.laid;
        let turn = |dot: Dot| Turn { at: dot.at, by: dot.by };
        // Over it, or not getting there.
        if self.at.is_some_and(|(from, to)| self.on > 60 * 25 || is_at(runner, from.at, turn(to), 6.0)) {
            self.at = None;
        }
        let own = guide.at as usize;
        let dots = &guide.dots;
        if self.at.is_none() {
            let is_past = (dots[own].at - runner.pos).ground().length() < 6.0 && (dots[own].at.z - runner.pos.z).abs() < 4.0;
            let next = (own + usize::from(is_past)..dots.len().min(own + 4)).find(|k| *k > 0 && dots[*k].by != By::Walk);
            if let Some(next) = next.filter(|next| (dots[next - 1].at - runner.pos).ground().length() < 3.5) {
                (self.at, self.on) = (Some((dots[next - 1], dots[next])), 0);
            }
        }
        self.on += 1;
        let far = (runner.pos - self.still.0).length() > 4.0;
        self.still = if far || self.at.is_some() { (runner.pos, 0) } else { (self.still.0, self.still.1 + 1) };
        if self.still.1 == 60 {
            self.back = Some(dots[own].at);
        }
        self.back = self.back.filter(|back| self.still.1 < 120 && (*back - runner.pos).ground().length() > 3.0);
        let sees = |to: Vec3| walks(&seat.town().solids, runner.pos, to, &RUNNER.body).is_some();
        let mut want = match self.at {
            Some((from, to)) => toward(seat.town(), runner, from.at, turn(to), self.on),
            None if self.back.is_some() => toward(seat.town(), runner, runner.pos, Turn { at: self.back.expect("a dot"), by: By::Walk }, self.on),
            None => {
                // At the next dot, or the one after it where that is on foot too, or the flag.
                let ahead = [own + 2, own + 1, own].into_iter().find(|k| *k < dots.len() && (own + 1..=*k).all(|k| dots[k].by == By::Walk) && (*k < own + 2 || sees(dots[*k].at))).unwrap_or(own);
                let to = Turn { at: dots[ahead].at, by: By::Walk };
                toward(seat.town(), runner, runner.pos, to, self.on)
            }
        };
        // Hands that caught what one only runs by or falls past.
        want.drop |= self.at.is_none_or(|(_, to)| to.by == By::Drop) && matches!(runner.mode, Mode::Hang { .. } | Mode::Swing { .. }) && self.on.is_multiple_of(10);
        let mut input = Input { a: want.jump, up: want.go.length() > 0.1, ..Input::NONE };
        input.actions |= if want.drop { DROP.bit() } else { 0 };
        Some((if input.up { want.go.angle() } else { seat.heading }, input))
    }
}

/// Follows the dots of seat 0 until they are gone, for so many steps at the most, and says after
/// how many that was. `each` is shown the world after every step.
pub fn follow(world: &mut World, mind: &mut Mind, sprints: bool, most: u32, mut each: impl FnMut(&World)) -> Option<u32> {
    for step in 0..most {
        let seat = world.seats[0].as_mut().expect("a player");
        let Some((heading, mut input)) = mind.holds(seat) else {
            return Some(step);
        };
        seat.heading = heading;
        if sprints && mind.at.is_none() {
            input.actions |= SPRINT.bit();
        }
        let mut inputs = [Input::NONE; SEATS];
        inputs[0] = input;
        world.step_players(&inputs, &mut Vec::new());
        each(world);
    }
    None
}
