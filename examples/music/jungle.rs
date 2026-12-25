//! Fast and light on its feet: a broken beat, a bass that rolls under it, wide chords and a
//! plucked tune. In E minor, at 174 beats a minute, 48 bars.

use crate::drums::Drum;
use crate::score::{Time, chord, tune};
use crate::synth::{self, Dice, Filter, Pass, Saws, Shape, Tape, bar, tines};

/// Two bars each.
const CHORDS: [(&str, &str); 4] = [("E1", "G3 B3 D4 F#4"), ("C1", "G3 B3 D4 E4"), ("A1", "G3 B3 C4 E4"), ("B1", "A3 D4 F#4 B4")];

const TUNE: &str = "r/1 B4/1 E5/1 G5/1 | F#5/1.5 D5/.5 E5/2 | r/1 B4/1 E5/1 G5/1 | A5/1.5 G5/.5 E5/2 |
    r/1 C5/1 E5/1 G5/1 | B5/1.5 A5/.5 G5/2 | F#5/1.5 E5/.5 D5/1 A4/1 | B4/3 r/1";
const OVER: &str = "E5/2 D5/1 B4/1 | r/.5 D5/.5 E5/1 F#5/2 | G5/2 F#5/1 E5/1 | r/.5 D5/.5 E5/1 B4/2 |
    C5/2 E5/1 G5/1 | A5/1.5 G5/.5 E5/2 | F#5/2 A5/1 D5/1 | E5/1 F#5/1 B4/2";

pub fn song() -> Tape {
    let time = Time { bpm: 174.0, swing: 0.53, bars: 48 };
    let mut dice = Dice::new(37);
    let beat = time.beat();
    let still = |at: usize| (24..32).contains(&at);

    let pad = Saws { shape: Shape::new(0.35, 2.0, 0.85, 0.6), voices: 5, apart: 0.2, low: 750.0, opens: 0.0, shuts: 1.0, q: 0.6, under: 0.0 };
    let (mut pads, mut keys, mut bass) = (time.tape(), time.tape(), time.tape());
    for two in 0..time.bars / 2 {
        let (at, from) = (two * 2, two as f32 * 8.0);
        let (root, hands) = CHORDS[two % 4];
        let (root, hands) = (chord(root)[0], chord(hands));
        for note in &hands {
            pads.lay(time.at(from) - 0.05, &pad.note(*note, 8.0 * beat, &mut dice), 0.12);
        }
        // Chords that are struck off the beat, and long ones where the drums are away.
        let touches: &[(f32, f32, f32)] = if still(at) { &[(0.0, 5.0, 0.55), (5.5, 2.0, 0.35)] } else { &[(0.0, 0.7, 0.8), (1.5, 0.5, 0.6), (3.5, 1.2, 0.7), (6.5, 0.5, 0.55)] };
        if at >= 8 {
            for &(on, long, hard) in touches {
                for note in &hands {
                    keys.lay(time.at(from + on) + dice.within(0.004), &tines(*note + 12.0, long * beat, hard), 0.12);
                }
            }
        }
        if still(at) && at < 30 {
            bass.lay(time.at(from), &rolls(root + 12.0, 7.0 * beat, 0.0, &mut dice), 0.4);
            continue;
        }
        let line: &[(f32, f32, f32)] = if two % 2 == 0 {
            &[(0.0, 1.4, 0.0), (2.0, 0.45, 0.0), (2.5, 0.45, 7.0), (3.5, 0.45, 12.0), (4.5, 1.4, 0.0), (6.5, 0.45, 7.0), (7.0, 0.9, 0.0)]
        } else {
            &[(0.0, 1.4, 0.0), (2.5, 0.9, 0.0), (4.0, 0.45, 12.0), (4.5, 0.45, 7.0), (5.5, 1.3, 0.0), (7.0, 0.45, -5.0), (7.5, 0.45, 0.0)]
        };
        for &(on, long, up) in line {
            let growl = if at >= 32 { 1.0 } else { 0.5 };
            bass.lay(time.at(from + on), &rolls(root + 12.0 + up, long * beat, growl, &mut dice), 0.62);
        }
    }
    pads.chorus(0.003, 0.4, 0.6).sweep(900.0, 5000.0, 3.0, 0.6).filter(220.0, 0.7, Pass::High);
    keys.chorus(0.0015, 0.8, 0.4).delay(beat * 1.5, 0.35, 2600.0, 0.35);

    let mut plucks = time.tape();
    for (bars, text, level) in [(8, TUNE, 0.8), (16, OVER, 0.85), (24, TUNE, 0.6), (32, OVER, 0.9), (40, TUNE, 0.9)] {
        for note in tune(bars as f32 * 4.0, text) {
            let mut samples = bar(note.note, 0.34 + 0.06 * note.long, 0.9);
            for (x, y) in samples.iter_mut().zip(synth::string(note.note, 1.2, 0.55, 1.4, &mut dice)) {
                *x = *x * 0.7 + y * 0.4;
            }
            plucks.lay(time.at(note.at), &samples, 0.32 * level * note.hard);
        }
    }
    plucks.delay(beat * 1.5, 0.45, 3400.0, 0.45);

    let kick = Drum::new(2, &mut dice, |dice| synth::kick(190.0, 54.0, 0.075, 0.5, dice));
    let snare = Drum::new(4, &mut dice, |dice| synth::snare(214.0, 0.8, 0.07, 0.5, dice));
    let ghost = Drum::new(4, &mut dice, |dice| synth::snare(236.0, 0.3, 0.035, 0.3, dice));
    let hat = Drum::new(6, &mut dice, |dice| synth::hat(0.018, 0.9, dice));
    let ride = Drum::new(3, &mut dice, |dice| synth::hat(0.13, 0.8, dice));
    let shaker = Drum::new(5, &mut dice, |dice| synth::shaker(0.022, dice));
    let mut drums = time.tape();
    let mut beats = Vec::new();
    for at in 0..time.bars {
        if still(at) {
            // Only what keeps time, and at the end a roll that brings it all back.
            if at >= 28 {
                shaker.play(&mut drums, &time, at, "o.o.o.o.o.o.o.o.", (0.2, 0.001), &mut dice);
            }
            if at == 30 {
                snare.play(&mut drums, &time, at, "o---o---o---o---", (0.25, 0.0), &mut dice);
            }
            if at == 31 {
                snare.play(&mut drums, &time, at, "o-o-o-o-oooo----", (0.34, 0.0), &mut dice);
            }
            continue;
        }
        let fill = at % 8 == 7;
        let steps = [("x---------x-----", "----x-------x---", "-------.-.-----."), ("x--o------x-----", "----x-------x---", ".------.-..---.-")][at % 2];
        let (low, high, soft) = if fill { ("x---------x-----", "----x--x--x-x-xo", ".------.--------") } else { steps };
        kick.play(&mut drums, &time, at, low, (0.95, 0.0), &mut dice);
        beats.extend(crate::score::hits(at as f32 * 4.0, low).iter().map(|(beat, _)| time.at(*beat)));
        beats.extend(crate::score::hits(at as f32 * 4.0, high).iter().map(|(beat, _)| time.at(*beat)));
        snare.play(&mut drums, &time, at, high, (0.62, 0.0), &mut dice);
        ghost.play(&mut drums, &time, at, soft, (0.75, 0.001), &mut dice);
        hat.play(&mut drums, &time, at, "x-o-x-o.x-o-x.o-", (0.26, 0.001), &mut dice);
        shaker.play(&mut drums, &time, at, ".o.o.o.o.o.o.o.o", (0.16, 0.001), &mut dice);
        if (16..24).contains(&at) || at >= 40 {
            ride.play(&mut drums, &time, at, "x---x---x---x---", (0.13, 0.001), &mut dice);
        }
    }
    drums.drive(1.5).room(0.12, 6000.0, 0.14, 1.0);

    let mut all = time.tape();
    all.mix(&pads, 0.75);
    all.mix(&keys, 0.6);
    all.mix(&plucks, 0.72);
    all.room(0.6, 4600.0, 0.3, 1.0).duck(&beats, 0.35, 0.16);
    bass.duck(&beats, 0.45, 0.1);
    all.mix(&bass, 0.6);
    all.mix(&drums, 0.66);
    all.glue(0.3, 2.5).drive(1.15);
    all
}

/// The bass: a sine for its weight, and over it two saws that beat against one another, which
/// is what a small speaker plays of it.
fn rolls(note: f32, long: f32, growl: f32, dice: &mut Dice) -> Vec<f32> {
    let mid = Saws { shape: Shape::new(0.006, 1.0, 0.9, 0.03), voices: 3, apart: 0.34, low: 260.0 + 200.0 * growl, opens: 500.0 * growl, shuts: 0.2, q: 1.3, under: 0.0 };
    let shape = mid.shape;
    let (f, mut thin) = (synth::hz(note), Filter::default());
    let mut out = mid.note(note, long, dice);
    for (n, x) in out.iter_mut().enumerate() {
        let t = n as f32 / synth::RATE;
        let sub = (std::f32::consts::TAU * f * t).sin() * shape.at(t, long);
        *x = sub * 0.75 + thin.next(*x, 110.0, 0.7, Pass::High) * 0.8;
    }
    out
}
