//! The game hall of forty years ago: two pulses, a triangle and noise, and nothing more. In C,
//! at 150 beats a minute, 40 bars.

use crate::drums::Drum;
use crate::score::{Time, chord, hits, tune};
use crate::synth::{Dice, Note, Pass, RATE, Tape, hiss, hz, pulse};

const FIRST: [(&str, &str); 8] = [
    ("C3", "C5 E5 G5"),
    ("G2", "B4 D5 G5"),
    ("A2", "C5 E5 A5"),
    ("F2", "C5 F5 A5"),
    ("C3", "C5 E5 G5"),
    ("G2", "B4 D5 G5"),
    ("F2", "C5 F5 A5"),
    ("G2", "B4 D5 G5"),
];
const SECOND: [(&str, &str); 8] = [
    ("A2", "C5 E5 A5"),
    ("E2", "B4 E5 G5"),
    ("F2", "C5 F5 A5"),
    ("C3", "C5 E5 G5"),
    ("D3", "D5 F5 A5"),
    ("G2", "B4 D5 G5"),
    ("Ab2", "C5 Eb5 Ab5"),
    ("Bb2", "D5 F5 Bb5"),
];

const TUNE: &str = "E5/.5 G5/.5 C6/1 B5/.5 G5/.5 E5/1 | D5/.5 G5/.5 B5/1 A5/.5 G5/.5 D5/1 | C5/.5 E5/.5 A5/1 G5/.5 E5/.5 C5/1 | F5/.5 A5/.5 C6/1 A5/.5 G5/.5 F5/1 |
    E5/.5 G5/.5 C6/1 D6/.5 C6/.5 G5/1 | D6/.5 B5/.5 G5/1 A5/.5 B5/.5 D6/1 | C6/.5 A5/.5 F5/1 A5/.5 C6/.5 A5/1 | G5/.5 A5/.5 B5/1 G5/1 r/1";
const AWAY: &str = "A5/1.5 E5/.5 A5/.5 B5/.5 C6/1 | B5/1.5 G5/.5 E5/2 | A5/1.5 F5/.5 A5/.5 C6/.5 D6/1 | E6/1.5 D6/.5 C6/2 |
    D6/1 C6/.5 A5/.5 F5/1 A5/1 | G5/1 B5/1 D6/2 | Eb6/1 C6/.5 Ab5/.5 C6/1 Eb6/1 | D6/1 F6/1 D6/1 Bb5/1";
const LAST: &str = "C6/.25 r/.25 C6/.25 r/.25 G5/.5 C6/.5 E6/1 D6/.5 C6/.5 | B5/.25 r/.25 B5/.25 r/.25 G5/.5 B5/.5 D6/1 C6/.5 B5/.5 | A5/.25 r/.25 A5/.25 r/.25 E5/.5 A5/.5 C6/1 B5/.5 A5/.5 | A5/.5 C6/.5 F6/1 E6/.5 D6/.5 C6/1 |
    C6/.25 r/.25 C6/.25 r/.25 G5/.5 C6/.5 E6/1 G6/1 | F6/.5 D6/.5 B5/1 D6/.5 F6/.5 D6/1 | C6/.5 A5/.5 F5/.5 A5/.5 C6/.5 F6/.5 E6/.5 D6/.5 | C6/1 G5/.5 G5/.5 C6/1 r/1";

/// A pulse at one of sixteen levels, which falls a step at a time.
fn beep(note: f32, long: f32, duty: f32, falls: f32, shakes: bool) -> Vec<f32> {
    let mut phase = 0.0f32;
    (0..(long * RATE) as usize)
        .map(|n| {
            let t = n as f32 / RATE;
            // It moved once a picture, sixty times a second.
            let tick = (t * 60.0).floor() / 60.0;
            let shake = if shakes && t > 0.18 { 0.16 * (std::f32::consts::TAU * 6.0 * tick).sin() } else { 0.0 };
            let step = hz(note + shake) / RATE;
            phase = (phase + step).fract();
            let level = ((0.25 + 0.75 * (-tick / falls).exp()) * 15.0).round() / 15.0;
            let end = ((long - t) / 0.004).min(1.0) * (t / 0.001).min(1.0);
            pulse(phase, step, duty) * level * end
        })
        .collect()
}

/// The triangle, in its thirty-two steps.
fn stairs(note: f32, long: f32, bends: f32) -> Vec<f32> {
    let mut phase = 0.0f32;
    (0..(long * RATE) as usize)
        .map(|n| {
            let t = n as f32 / RATE;
            phase = (phase + hz(note - bends * (t * 60.0).floor()) / RATE).fract();
            let up = if phase < 0.5 { phase * 4.0 - 1.0 } else { 3.0 - phase * 4.0 };
            (up * 7.5).round() / 7.5 * ((long - t) / 0.003).min(1.0) * (t / 0.001).min(1.0)
        })
        .collect()
}

pub fn song() -> Tape {
    let time = Time { bpm: 150.0, swing: 0.5, bars: 40 };
    let mut dice = Dice::new(67);
    let beat = time.beat();
    // First, first again with a second voice, away, first, last.
    let part = |at: usize| at / 8;
    let bars = |at: usize| if part(at) == 2 { SECOND[at % 8] } else { FIRST[at % 8] };

    let (mut lead, mut other, mut bass) = (time.tape(), time.tape(), time.tape());
    for (eight, text, duty) in [(0, TUNE, 0.5), (1, TUNE, 0.25), (2, AWAY, 0.25), (3, TUNE, 0.5), (4, LAST, 0.25)] {
        let notes = tune(eight as f32 * 32.0, text);
        for Note { at, long, note, hard } in notes {
            let samples = beep(note, long * beat * 0.92, duty, 0.35, long >= 1.0);
            lead.lay(time.at(at), &samples, 0.3 * hard);
            // Its own echo, as they did it: the same pulse a little later and softer.
            lead.lay(time.at(at) + beat * 0.75, &samples, 0.085 * hard);
        }
    }
    for at in 0..time.bars {
        let from = at as f32 * 4.0;
        let (root, hands) = bars(at);
        let (root, hands) = (chord(root)[0], chord(hands));
        // A chord on one voice: its notes one after another, quicker than one can hear apart.
        if part(at) != 0 {
            for k in 0..8 {
                if part(at) == 2 || k % 2 == 1 || part(at) == 4 {
                    let long = 0.42 * beat;
                    let each = 1.0 / 60.0 * 2.0;
                    for n in 0..(long / each) as usize {
                        let note = hands[n % 3];
                        other.lay(time.at(from + k as f32 * 0.5) + n as f32 * each, &beep(note, each, 0.125, 2.0, false), 0.14 * (1.0 - 0.05 * n as f32));
                    }
                }
            }
        } else {
            // Under the first eight, single notes up the chord.
            for k in 0..8 {
                other.lay(time.at(from + k as f32 * 0.5), &beep(hands[[0, 1, 2, 1][k % 4]] - 12.0, 0.4 * beat, 0.25, 0.12, false), 0.16);
            }
        }
        for k in 0..8 {
            let up = [0.0, 0.0, 12.0, 0.0, 7.0, 0.0, 12.0, 7.0][k];
            bass.lay(time.at(from + k as f32 * 0.5), &stairs(root + up, 0.4 * beat, 0.0), 0.42);
        }
    }

    let snare = Drum::new(3, &mut dice, |dice| hiss(9000.0, 0.06, dice));
    let hat = Drum::new(3, &mut dice, |dice| hiss(22_000.0, 0.014, dice));
    let crash = Drum::new(1, &mut dice, |dice| hiss(14_000.0, 0.25, dice));
    let mut drums = time.tape();
    for at in 0..time.bars {
        let fill = at % 8 == 7;
        // The kick is the triangle, falling.
        for (on, hard) in hits(at as f32 * 4.0, if part(at) == 2 { "x-------x-x-----" } else { "x-----x-x-------" }) {
            drums.lay(time.at(on), &stairs(52.0, 0.11, 3.6), 0.55 * hard);
        }
        snare.play(&mut drums, &time, at, if fill { "----x---x-x-xxxx" } else { "----x-------x---" }, (0.2, 0.0), &mut dice);
        hat.play(&mut drums, &time, at, "x-o-x-o-x-o-x-oo", (0.1, 0.0), &mut dice);
        if at % 8 == 0 {
            crash.play(&mut drums, &time, at, "x---------------", (0.13, 0.0), &mut dice);
        }
    }

    let mut all = time.tape();
    all.mix(&lead, 0.8);
    all.mix(&other, 0.8);
    all.mix(&bass, 0.95);
    all.mix(&drums, 0.9);
    // A small room, so that it is not bare in the ears.
    all.filter(9000.0, 0.6, Pass::Low).room(0.1, 5000.0, 0.1, 1.0).glue(0.3, 2.0);
    all
}

