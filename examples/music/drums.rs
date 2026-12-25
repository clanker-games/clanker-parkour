//! A set of drums, each made once a few ways so that no two hits in a row are the same.

use crate::score::{Time, hits};
use crate::synth::{Dice, Tape};

pub struct Drum {
    ways: Vec<Vec<f32>>,
}

impl Drum {
    pub fn new(ways: usize, dice: &mut Dice, mut make: impl FnMut(&mut Dice) -> Vec<f32>) -> Drum {
        Drum { ways: (0..ways).map(|_| make(dice)).collect() }
    }

    /// Plays a line of steps from a bar on, at a level and as loose as that many seconds off.
    pub fn play(&self, tape: &mut Tape, time: &Time, bar: usize, steps: &str, (level, loose): (f32, f32), dice: &mut Dice) {
        for (k, (beat, hard)) in hits(bar as f32 * 4.0, steps).into_iter().enumerate() {
            let way = &self.ways[(k * 7 + bar * 3) % self.ways.len()];
            let at = time.at(beat) + dice.within(loose) + loose;
            tape.lay(at, way, level * hard * (1.0 + dice.within(0.08)));
        }
    }
}
