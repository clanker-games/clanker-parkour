//! The pale runner who shows a run that was made, beside whoever tries the same: a body held
//! by the same [`Gait`] as a player's, that a [`Track`] moves in place of buttons. It is in
//! its racer's own `Seat`, meets nothing, and no move reads it.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::fall::Limp;
use crate::figure::Joints;
use crate::gait::Gait;
use crate::pose::Style;
use crate::runner::{Mode, Moves, Place, Runner};
use crate::track::Track;

/// One pale runner.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pale {
    /// Whose run it is, and its time, which find it among a race's.
    pub who: u32,
    pub steps: u32,
    gait: Gait,
    stride: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    limp: Option<Box<Limp>>,
}

impl Pale {
    /// On the mark.
    pub fn new(who: u32, steps: u32, track: &Track, place: Place<'_>) -> Option<Pale> {
        let runner = track.runner(0, place)?;
        Some(Pale { who, steps, gait: Gait::new(&runner, place), stride: 0.0, limp: None })
    }

    /// The same who runs as they did.
    pub fn in_style(mut self, style: Style) -> Pale {
        self.gait.style = style;
        self
    }

    pub fn style(&self) -> Style {
        self.gait.style
    }

    fn runner(&self, track: &Track, step: u32, place: Place<'_>) -> Option<Runner> {
        let mut runner = track.runner(step, place)?;
        runner.stride = self.stride;
        runner.limp.clone_from(&self.limp);
        Some(runner)
    }

    /// Goes on to `step` of its run, which it is asked for one after another.
    pub fn step(&mut self, track: &Track, step: u32, place: Place<'_>, moves: &Moves) {
        let Some(runner) = track.runner(step, place) else {
            return;
        };
        let speed = runner.vel.length();
        // As fast as each move has limbs go.
        let by = match runner.mode {
            Mode::Hang { .. } | Mode::Swing { .. } => speed.min(24.0) * DT * 0.8,
            Mode::Slide { .. } | Mode::Crawl { .. } => speed * DT * 0.1,
            _ => speed * DT * 0.26,
        };
        self.stride = crate::runner::wrapped(self.stride + by);
        match (runner.mode, &mut self.limp) {
            (Mode::Down { .. }, Some(limp)) => limp.goes_on(place, moves.gravity),
            (Mode::Down { .. }, limp) => {
                let came = track.came(step).unwrap_or(runner.vel);
                *limp = Some(Box::new(Limp::thrown(runner.pos, runner.heading, came)));
            }
            (_, limp) => *limp = None,
        }
        if let Some(mut runner) = self.runner(track, step, place) {
            runner.lost = runner.is_lost(place, moves);
            self.gait.step(&runner, place);
        }
    }

    /// Its body at `step`, the one it was last brought to, and where it is.
    pub fn joints(&self, track: &Track, step: u32, place: Place<'_>) -> Option<(Joints, Vec3)> {
        let runner = self.runner(track, step, place)?;
        Some((Joints::of(&self.gait.shown, &self.gait.frame(&runner)), runner.pos))
    }
}
