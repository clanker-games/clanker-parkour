//! A car at night by the sea, forty years ago: saws, a bass that never stops, a snare in a big
//! room and a lead that slides. In A minor, at 104 beats a minute, 32 bars.

use crate::drums::Drum;
use crate::score::{Time, chord, hits, tune};
use crate::synth::{self, Dice, Line, Note, Pass, Saws, Shape, Tape};

const DRIVE: [(&str, &str); 4] = [("A1", "A3 C4 E4 A4"), ("F1", "A3 C4 F4 G4"), ("C2", "G3 C4 E4 G4"), ("G1", "G3 B3 D4 G4")];
const BRIDGE: [(&str, &str); 4] = [("D2", "A3 D4 F4 A4"), ("F1", "A3 C4 F4 A4"), ("A1", "A3 C4 E4 B4"), ("E2", "G#3 B3 E4 G#4")];

const TUNE: &str = "A4/1.5 C5/.5 E5/2 | D5/1.5 C5/.5 A4/2 | G4/1.5 C5/.5 E5/1 G5/1 | F5/.5 E5/.5 D5/2 r/1 |
    A5/1.5 G5/.5 E5/2 | F5/1.5 E5/.5 C5/2 | E5/1 D5/.5 C5/.5 D5/1 E5/1 | B4/3 r/1";
const AGAIN: &str = "A5/1.5 C6/.5 B5/1 A5/1 | G5/1 F5/1 C5/2 | E5/1.5 G5/.5 C6/2 | B5/1 A5/.5 G5/.5 D5/2 |
    A5/1.5 B5/.5 C6/1 E6/1 | D6/1.5 C6/.5 A5/2 | G5/1 A5/.5 G5/.5 E5/1 C5/1 | D5/2 B4/2";

pub fn song() -> Tape {
    let time = Time { bpm: 104.0, swing: 0.5, bars: 32 };
    let mut dice = Dice::new(23);
    let beat = time.beat();
    let chords = |at: usize| if (16..24).contains(&at) { BRIDGE[(at - 16) / 2] } else { DRIVE[at % 8 / 2] };

    let pad = Saws { shape: Shape::new(0.22, 2.0, 0.8, 0.5), voices: 5, apart: 0.24, low: 900.0, opens: 700.0, shuts: 1.2, q: 0.7, under: 0.0 };
    let low = Saws { shape: Shape::new(0.003, 0.16, 0.35, 0.04), voices: 2, apart: 0.1, low: 190.0, opens: 1500.0, shuts: 0.075, q: 1.6, under: 0.5 };
    let pick = Saws { shape: Shape::new(0.002, 0.12, 0.1, 0.09), voices: 2, apart: 0.14, low: 700.0, opens: 3600.0, shuts: 0.07, q: 1.1, under: 0.2 };
    let (mut pads, mut bass, mut runs) = (time.tape(), time.tape(), time.tape());
    for at in 0..time.bars {
        let from = at as f32 * 4.0;
        let (root, hands) = chords(at);
        let (root, hands) = (chord(root)[0], chord(hands));
        if at % 2 == 0 {
            for note in &hands {
                pads.lay(time.at(from) - 0.03, &pad.note(*note, 8.0 * beat - 0.1, &mut dice), 0.13);
            }
        }
        // Eighths, with a leap up at the end of each half.
        let quiet = (16..20).contains(&at);
        for k in 0..8 {
            if quiet && k % 4 != 0 {
                continue;
            }
            let up = if k % 4 == 3 { 12.0 } else { 0.0 };
            let hard = if k % 2 == 0 { 1.0 } else { 0.8 };
            let long = if quiet { 1.8 } else { 0.4 };
            bass.lay(time.at(from + k as f32 * 0.5), &low.note(root + up + if root < 33.0 { 12.0 } else { 0.0 }, long * beat, &mut dice), 0.5 * hard);
        }
        // Up and down the chord in sixteenths.
        if at >= 4 {
            const WAY: [usize; 16] = [0, 1, 2, 3, 2, 1, 2, 3, 0, 1, 2, 3, 2, 3, 2, 1];
            for (k, way) in WAY.into_iter().enumerate() {
                let note = hands[way] + 12.0;
                let hard = if k % 4 == 0 { 1.0 } else { 0.7 };
                runs.lay(time.at(from + k as f32 * 0.25), &pick.note(note, 0.2 * beat, &mut dice), 0.17 * hard);
            }
        }
    }
    pads.chorus(0.003, 0.5, 0.6).filter(170.0, 0.7, Pass::High);
    runs.sweep(1500.0, 7000.0, 2.0, 0.8).delay(beat * 0.75, 0.42, 3200.0, 0.4);
    bass.drive(1.4);

    let sings = Line { shape: Shape::new(0.02, 0.9, 0.7, 0.16), mix: (0.75, 0.3, 0.0), duty: 0.35, glide: 0.028, shake: (0.22, 5.4, 0.28), low: 900.0, opens: 3000.0, q: 0.9, air: 0.0 };
    let mut lead = time.tape();
    for (from, text, level) in [(32.0, TUNE, 0.3), (96.0, AGAIN, 0.27)] {
        let notes: Vec<Note> = tune(from, text).iter().map(|note| Note { at: (note.at - from) * beat, long: note.long * beat * 0.96, ..*note }).collect();
        lead.lay(time.at(from), &sings.sing(&notes, &mut dice), level);
    }
    lead.delay(beat * 0.75, 0.4, 2800.0, 0.35).chorus(0.002, 0.7, 0.3);

    let kick = Drum::new(2, &mut dice, |dice| synth::kick(150.0, 50.0, 0.12, 0.4, dice));
    let snare = Drum::new(3, &mut dice, |dice| synth::snare(196.0, 0.7, 0.13, 0.4, dice));
    let hat = Drum::new(4, &mut dice, |dice| synth::hat(0.02, 0.7, dice));
    let open = Drum::new(2, &mut dice, |dice| synth::hat(0.12, 0.6, dice));
    let toms = [220.0, 165.0, 120.0].map(|tone| Drum::new(2, &mut dice, |dice| synth::tom(tone, dice)));
    let (mut drums, mut big, mut beats) = (time.tape(), time.tape(), Vec::new());
    for at in 0..time.bars {
        let quiet = (16..20).contains(&at);
        let steps = if quiet { "x---------------" } else { "x---x---x---x---" };
        kick.play(&mut drums, &time, at, steps, (0.9, 0.0), &mut dice);
        beats.extend(hits(at as f32 * 4.0, steps).iter().map(|(beat, _)| time.at(*beat)));
        if !quiet {
            snare.play(&mut big, &time, at, "----x-------x---", (0.55, 0.0), &mut dice);
        }
        if at >= 2 && !quiet {
            hat.play(&mut drums, &time, at, "x.o.x.o.x.o.x.o.", (0.2, 0.0), &mut dice);
            open.play(&mut drums, &time, at, "--o---o---o---o-", (0.16, 0.0), &mut dice);
        }
        if at % 8 == 7 {
            for (drum, steps) in toms.iter().zip(["--------xx------", "----------xx----", "------------x-x-"]) {
                drum.play(&mut big, &time, at, steps, (0.5, 0.0), &mut dice);
            }
        }
    }
    big.room(0.4, 5200.0, 0.75, 1.0);

    let mut all = time.tape();
    all.mix(&pads, 0.8);
    all.mix(&bass, 0.62);
    all.duck(&beats, 0.55, 0.3);
    runs.duck(&beats, 0.25, 0.25);
    all.mix(&runs, 0.62);
    all.mix(&lead, 0.9);
    all.room(0.55, 4200.0, 0.22, 1.0);
    all.mix(&drums, 0.62);
    all.mix(&big, 0.62);
    all.glue(0.28, 2.5).drive(1.15);
    all
}
