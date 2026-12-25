//! A tight band on a hot day: a slapped bass, a clavinet, a guitar that scratches, horns that
//! answer. In E, at 108 beats a minute, 32 bars.

use crate::drums::Drum;
use crate::score::{Time, chord, hits, tune};
use crate::synth::{self, Dice, Filter, Line, Note, Pass, Saws, Shape, Tape, string, tines};

/// Two bars, one on E and one on A.
const BASS: &str = "E2/.5 r/.25 E2/.25*.5 r/.25 G2/.25*.8 A2/.25*.8 Bb2/.25*.8 B2/.5 r/.25 D3/.25*.8 E3/.5 D3/.25*.8 B2/.25*.7 |
    A1/.5 r/.25 A1/.25*.5 r/.25 C#2/.25*.7 r/.25 E2/.25*.8 G2/.5 r/.25 E2/.25*.8 C#2/.25*.8 B1/.25*.7 A1/.25*.8 G2/.25*.7";
/// And four for the bridge.
const WALKS: &str = "C2/.75 C2/.25*.6 r/.5 G2/.5*.8 B2/.5 G2/.5*.7 E2/.5*.8 C2/.5*.7 | B1/.75 B1/.25*.6 r/.5 F#2/.5*.8 A2/.5 F#2/.5*.7 D2/.5*.8 B1/.5*.7 |
    A1/.75 A1/.25*.6 r/.5 E2/.5*.8 G2/.5 E2/.5*.7 C2/.5*.8 A1/.5*.7 | B1/.5 r/.25 B1/.25*.6 D#2/.5*.8 F#2/.5*.8 A2/.5 F#2/.25*.7 D#2/.25*.7 B1/.5*.8 D2/.5*.7";
const BRIDGE: [&str; 4] = ["E4 G4 B4 D5", "D4 F#4 A4 C#5", "C4 E4 G4 B4", "D#4 A4 D5 F#5"];

/// The horns: what they say in the second eight, over the bridge, and at the end.
const CALLS: &str = "r/4 | r/1.5 G4/.25 A4/.25 B4/.5 D5/.25 r/.25 B4/1 | r/4 | r/1.5 E5/.25 D5/.25 B4/.25 A4/.25 G4/.5 E4/1 |
    r/4 | r/1.5 G4/.25 A4/.25 B4/.5 D5/.25 r/.25 E5/1 | r/4 | r/.5 B4/.25 D5/.25 E5/.5 G5/.5 E5/.5 D5/.25 B4/.25 A4/.5 G4/.5";
const LONG: &str = "E5/1.5 D5/.5 B4/2 | D5/1.5 C#5/.5 A4/2 | C5/1.5 B4/.5 G4/1 A4/1 | B4/1 D#5/1 F#5/2 |
    G5/1.5 E5/.5 B4/2 | F#5/1.5 D5/.5 A4/2 | E5/1 D5/.5 C5/.5 B4/1 G4/1 | A4/1 B4/1 D#5/1 F#5/1";

/// A string that is slapped: the string, its snap on the neck, and a filter that shuts.
fn slap(note: f32, long: f32, hard: f32, dice: &mut Dice) -> Vec<f32> {
    let body = Saws { shape: Shape::new(0.002, 0.5, 0.4, 0.03), voices: 1, apart: 0.0, low: 240.0, opens: 1900.0 * hard, shuts: 0.07, q: 1.8, under: 0.35 };
    let mut out = body.note(note, long, dice);
    let twang = string(note + 12.0, long, 0.9, 1.0, dice);
    let mut edge = Filter::default();
    for (n, (x, y)) in out.iter_mut().zip(&twang).enumerate() {
        let t = n as f32 / synth::RATE;
        let snap = edge.next(dice.next(), 2600.0, 1.0, Pass::Band) * (-t / 0.004).exp() * hard;
        *x = (*x * 0.75 + y * 0.4 * hard + snap * 0.6) * (0.35 + 0.65 * hard);
    }
    out
}

pub fn song() -> Tape {
    let time = Time { bpm: 108.0, swing: 0.55, bars: 32 };
    let mut dice = Dice::new(41);
    let beat = time.beat();
    let bridge = |at: usize| (16..24).contains(&at);

    let mut bass = time.tape();
    for at in (0..time.bars).step_by(2) {
        if !bridge(at) {
            for note in tune(at as f32 * 4.0, BASS) {
                bass.lay(time.at(note.at) + 0.004, &slap(note.note, note.long * beat * 0.85, note.hard, &mut dice), 0.6);
            }
        }
    }
    for from in [16, 20] {
        for note in tune(from as f32 * 4.0, WALKS) {
            bass.lay(time.at(note.at) + 0.004, &slap(note.note, note.long * beat * 0.9, note.hard * 0.9, &mut dice), 0.6);
        }
    }
    bass.drive(1.3);

    // The clavinet: two strings at a time, most of them shut off at once.
    let mut clav = time.tape();
    for at in 0..time.bars {
        if bridge(at) {
            continue;
        }
        let hands = if at % 2 == 0 { ["D4 G4", "E4 A4", "B3 E4"] } else { ["C#4 G4", "E4 A4", "B3 F#4"] };
        for (k, (on, hard)) in hits(at as f32 * 4.0, if at % 4 == 3 { "x-.x-.x-x.-x.x-x" } else { "x-.x-.xo-.x-.xo-" }).into_iter().enumerate() {
            let hand = chord(hands[[0, 0, 1, 0, 2, 0, 1][k % 7]]);
            let long = if hard > 0.9 { 0.2 } else { 0.035 };
            for note in hand {
                clav.lay(time.at(on) + dice.within(0.003), &string(note, long, 0.95, 0.9, &mut dice), 0.32 * (0.4 + 0.6 * hard));
            }
        }
    }
    clav.filter(1500.0, 0.7, Pass::Band).drive(2.2);

    // The guitar: chords scratched in sixteenths through a pedal that opens and shuts.
    let mut guitar = time.tape();
    for at in 4..time.bars {
        let hands = if bridge(at) { chord(BRIDGE[at % 4]) } else if at % 2 == 0 { chord("D4 G4 B4 E5") } else { chord("C#4 G4 B4 E5") };
        let steps = if bridge(at) { "----x-.-----x-.x" } else { "..x...x...x..x.." };
        for (on, hard) in hits(at as f32 * 4.0, steps) {
            let long = if hard > 0.9 { 0.11 } else { 0.014 };
            for (n, note) in hands.iter().enumerate() {
                guitar.lay(time.at(on) + 0.004 * n as f32, &string(*note, long, 0.8, 1.2, &mut dice), 0.16 * (0.35 + 0.65 * hard));
            }
        }
    }
    let mut wah = Filter::default();
    for (n, x) in guitar.samples.iter_mut().enumerate() {
        let on = n as f32 / synth::RATE / beat;
        let open = 0.5 - 0.5 * (std::f32::consts::TAU * on).cos();
        *x = *x * 0.35 + wah.next(*x, 600.0 + 1900.0 * open, 2.6, Pass::Band) * 1.3;
    }

    let mut keys = time.tape();
    for at in 16..24 {
        for note in chord(BRIDGE[at % 4]) {
            keys.lay(time.at(at as f32 * 4.0) + dice.within(0.005), &tines(note, 3.2 * beat, 0.6), 0.16);
        }
    }
    keys.sway(0.35, 5.2);

    // Two horns an octave apart, and a third between them where they hold.
    let horn = Line { shape: Shape::new(0.028, 0.3, 0.75, 0.05), mix: (0.9, 0.2, 0.0), duty: 0.3, glide: 0.006, shake: (0.18, 5.6, 0.3), low: 500.0, opens: 3400.0, q: 0.8, air: 0.05 };
    let mut horns = time.tape();
    for (from, text) in [(32.0, CALLS), (64.0, LONG), (96.0, CALLS)] {
        for (under, level) in [(0.0, 0.24), (-12.0, 0.2), (0.09, 0.14)] {
            let notes: Vec<Note> = (tune(from, text).iter())
                .map(|note| Note { at: time.at(note.at) - time.at(from), long: note.long * beat * 0.88, note: note.note + under, hard: note.hard })
                .collect();
            horns.lay(time.at(from) + 0.006 + dice.within(0.004), &horn.sing(&notes, &mut dice), level);
        }
    }

    let kick = Drum::new(3, &mut dice, |dice| synth::kick(140.0, 58.0, 0.07, 0.45, dice));
    let snare = Drum::new(4, &mut dice, |dice| synth::snare(224.0, 0.7, 0.065, 0.45, dice));
    let ghost = Drum::new(4, &mut dice, |dice| synth::snare(240.0, 0.25, 0.03, 0.2, dice));
    let hat = Drum::new(6, &mut dice, |dice| synth::hat(0.018, 0.7, dice));
    let open = Drum::new(2, &mut dice, |dice| synth::hat(0.09, 0.6, dice));
    let clap = Drum::new(3, &mut dice, |dice| synth::clap(0.06, dice));
    let mut drums = time.tape();
    let mut beats = Vec::new();
    for at in 0..time.bars {
        let fill = at % 8 == 7;
        let low = if fill { "x--o--x---------" } else if bridge(at) { "x------ox-------" } else { ["x--o--x---x-----", "x--o------x--o--"][at % 2] };
        kick.play(&mut drums, &time, at, low, (0.85, 0.001), &mut dice);
        beats.extend(hits(at as f32 * 4.0, low).iter().map(|(beat, _)| time.at(*beat)));
        snare.play(&mut drums, &time, at, if fill { "----x---x-xxx-xx" } else { "----x-------x---" }, (0.52, 0.002), &mut dice);
        ghost.play(&mut drums, &time, at, if fill { "-------.--------" } else { "-------.-.-.---." }, (0.7, 0.002), &mut dice);
        hat.play(&mut drums, &time, at, if at % 4 == 3 { "x.o.x.o.x.o.x---" } else { "x.o.x.o.x.o.x.o." }, (0.24, 0.002), &mut dice);
        if at % 4 == 3 && !fill {
            open.play(&mut drums, &time, at, "--------------x-", (0.2, 0.001), &mut dice);
        }
        if at >= 24 || (8..16).contains(&at) {
            clap.play(&mut drums, &time, at, "----x-------x---", (0.22, 0.003), &mut dice);
        }
    }
    drums.drive(1.4).room(0.08, 5000.0, 0.14, 1.0);

    let mut all = time.tape();
    all.mix(&clav, 0.36);
    all.mix(&guitar, 0.75);
    all.mix(&keys, 0.8);
    all.mix(&horns, 0.78);
    all.room(0.18, 4200.0, 0.2, 1.0).duck(&beats, 0.2, 0.14);
    all.mix(&bass, 0.58);
    all.mix(&drums, 0.68);
    all.glue(0.28, 2.5).drive(1.15);
    all
}
