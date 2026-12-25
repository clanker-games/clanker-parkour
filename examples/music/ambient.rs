//! High up, with no hurry and no beat: slow chords that run into one another, a bell now and
//! then, and air. In D, 20 bars of four at 64 beats a minute.

use crate::score::{Time, chord, tune};
use crate::synth::{self, Dice, Filter, Pass, Saws, Shape, Tape, bar, tines};

/// Two bars each.
const CHORDS: [(&str, &str); 10] = [
    ("D2", "A3 D4 E4 F#4 A4"),
    ("G2", "G3 B3 D4 F#4 A4"),
    ("B1", "F#3 B3 D4 E4 A4"),
    ("A1", "A3 B3 D4 E4 G4"),
    ("D2", "A3 C#4 E4 F#4 A4"),
    ("G1", "G3 B3 C#4 F#4 B4"),
    ("E2", "G3 B3 D4 F#4 B4"),
    ("F#2", "A3 C#4 E4 F#4 C#5"),
    ("G2", "G3 B3 D4 F#4 D5"),
    ("A1", "A3 B3 D4 E4 C#5"),
];

/// Bells far apart, each bar four beats.
const BELLS: &str = "r/1 A5/3 | r/2.5 F#5/1.5 | r/1 D6/1.5 B5/1.5 | r/4 | r/.5 F#5/1 E5/1 D5/1.5 | r/4 | r/2 E5/.5 G5/.5 B5/1 | r/3 A5/1 |
    r/1 C#6/1 A5/1 F#5/1 | r/4 | r/1.5 B5/2.5 | r/2 C#6/.5 B5/1.5 | r/1 G5/1 B5/1 D6/1 | r/4 | r/2 C#6/2 | r/1 A5/1 F#5/2 |
    r/1 D6/1 B5/2 | r/3 G5/1 | r/1 E5/1 A5/1 B5/1 | r/2 C#6/2";

pub fn song() -> Tape {
    let time = Time { bpm: 64.0, swing: 0.5, bars: 20 };
    let mut dice = Dice::new(53);
    let beat = time.beat();
    let glass = Saws { shape: Shape::new(1.9, 6.0, 0.8, 1.9), voices: 6, apart: 0.18, low: 820.0, opens: 0.0, shuts: 1.0, q: 0.6, under: 0.0 };
    let (mut pads, mut low, mut keys) = (time.tape(), time.tape(), time.tape());
    for (k, (root, hands)) in CHORDS.into_iter().enumerate() {
        let from = k as f32 * 8.0;
        for note in chord(hands) {
            pads.lay(time.at(from) - 1.0, &glass.note(note, 8.0 * beat, &mut dice), 0.13);
            // The same an octave up, hardly there, later.
            pads.lay(time.at(from) + 0.8, &glass.note(note + 12.0, 6.0 * beat, &mut dice), 0.028);
        }
        let root = chord(root)[0];
        let deep = Shape::new(1.2, 6.0, 0.85, 1.6);
        let hz = synth::hz(root + 12.0);
        let long = 8.0 * beat;
        let samples: Vec<f32> = (0..((long + 3.2) * synth::RATE) as usize)
            .map(|n| {
                let t = n as f32 / synth::RATE;
                let w = std::f32::consts::TAU * hz * t;
                ((w * 0.5).sin() * 0.5 + w.sin() * 0.7 + (w * 2.0).sin() * 0.14) * deep.at(t, long)
            })
            .collect();
        low.lay(time.at(from) - 0.6, &samples, 0.24);
        // A slow run up through the chord.
        for (n, note) in chord(hands).into_iter().enumerate() {
            let on = from + 2.0 + n as f32 * 0.75;
            keys.lay(time.at(on) + dice.within(0.02), &tines(note + 12.0, 3.0, 0.3), 0.16);
        }
    }
    pads.chorus(0.004, 0.23, 0.7).sweep(900.0, 3600.0, 5.0, 0.6).filter(160.0, 0.7, Pass::High);
    keys.delay(beat * 1.5, 0.5, 2200.0, 0.6);

    let mut bells = time.tape();
    for note in tune(0.0, BELLS) {
        bells.lay(time.at(note.at) + dice.within(0.02), &bar(note.note, 1.1, 0.35), 0.2 + dice.within(0.04));
    }
    bells.delay(beat * 0.75, 0.55, 2600.0, 0.6);

    // Air, that comes and goes.
    let mut air = time.tape();
    let long = air.samples.len() as f32;
    let mut filter = Filter::default();
    for (n, x) in air.samples.iter_mut().enumerate() {
        let turn = std::f32::consts::TAU * n as f32 / long;
        let swell = 0.5 - 0.5 * (turn * 5.0).cos();
        *x = filter.next(dice.next(), 500.0 + 700.0 * swell, 0.8, Pass::Band) * (0.25 + 0.75 * swell);
    }

    let mut all = time.tape();
    all.mix(&pads, 1.0);
    all.mix(&keys, 0.7);
    all.mix(&bells, 0.55);
    all.mix(&air, 0.028);
    all.room(0.95, 3400.0, 0.75, 0.6);
    all.mix(&low, 0.7);
    all.glue(0.2, 2.0);
    all
}
