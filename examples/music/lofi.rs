//! Slow and warm: an electric piano, a lazy beat, a round bass and a vibraphone, off an old
//! tape. In F, at 78 beats a minute, 24 bars.

use crate::drums::Drum;
use crate::score::{Time, chord, tune};
use crate::synth::{self, Dice, Pass, Tape, bar, tines};

/// A bar each: the bass, then the piano's hands.
const FIRST: [(&str, &str); 8] = [
    ("G2", "F3 Bb3 D4 A4"),
    ("C2", "E3 Bb3 D4 A4"),
    ("F2", "E3 A3 C4 G4"),
    ("D2", "F#3 C4 F4 Bb4"),
    ("G2", "F3 Bb3 D4 A4"),
    ("C2", "E3 Bb3 D4 G4"),
    ("F2", "E3 A3 C4 G4"),
    ("D2", "F3 C4 E4 A4"),
];
const SECOND: [(&str, &str); 8] = [
    ("Bb1", "D3 A3 C4 F4"),
    ("A2", "G3 C4 E4 G4"),
    ("G2", "F3 Bb3 D4 A4"),
    ("F2", "E3 A3 C4 G4"),
    ("Bb1", "D3 A3 C4 F4"),
    ("A2", "G3 C#4 F4 A4"),
    ("D2", "F3 C4 E4 A4"),
    ("C2", "Bb3 D4 F4 A4"),
];

pub fn song() -> Tape {
    let time = Time { bpm: 78.0, swing: 0.6, bars: 24 };
    let mut dice = Dice::new(11);
    let bars: Vec<(&str, &str)> = FIRST.into_iter().chain(FIRST).chain(SECOND).collect();

    let (mut keys, mut bass) = (time.tape(), time.tape());
    for (k, (root, hands)) in bars.iter().enumerate() {
        let from = k as f32 * 4.0;
        // On the one, a push before the three, and now and then a touch at the end.
        let touches: &[(f32, f32, f32)] = match k % 4 {
            0 => &[(0.0, 1.5, 0.62), (1.75, 1.7, 0.42)],
            1 => &[(0.0, 2.2, 0.58), (2.5, 1.0, 0.36)],
            2 => &[(0.0, 1.5, 0.62), (1.75, 1.2, 0.4), (3.25, 0.6, 0.3)],
            _ => &[(0.0, 1.6, 0.6), (2.0, 0.6, 0.36), (2.75, 1.0, 0.44)],
        };
        for &(beat, long, hard) in touches {
            for (n, note) in chord(hands).into_iter().enumerate() {
                let late = 0.013 * n as f32 + dice.within(0.004);
                let samples = tines(note, long * time.beat(), hard + dice.within(0.05));
                keys.lay(time.at(from + beat) + late, &samples, 0.2);
            }
        }
        let root = synth::hz(chord(root)[0]);
        let fifth = root * 1.5;
        let next = synth::hz(chord(bars[(k + 1) % bars.len()].0)[0]);
        let line: &[(f32, f32, f32, f32)] = match k % 4 {
            0 => &[(0.0, 1.4, root, 1.0), (1.75, 0.7, root, 0.7), (2.75, 0.9, fifth, 0.75)],
            1 => &[(0.0, 1.6, root, 1.0), (2.5, 0.6, root * 2.0, 0.6), (3.5, 0.45, next * 1.06, 0.7)],
            2 => &[(0.0, 1.4, root, 1.0), (1.75, 1.0, root, 0.7), (3.0, 0.8, fifth, 0.7)],
            _ => &[(0.0, 1.2, root, 1.0), (1.75, 0.6, fifth, 0.7), (2.5, 0.6, root * 2.0, 0.65), (3.5, 0.45, next * 0.944, 0.75)],
        };
        for &(beat, long, hz, hard) in line {
            let note = 69.0 + 12.0 * (hz / 440.0).log2();
            let samples = tines(note, long * time.beat(), 0.12);
            bass.lay(time.at(from + beat) + 0.008, &samples, 1.5 * hard);
        }
    }
    keys.sway(0.22, 1.3).chorus(0.0016, 0.6, 0.35).filter(3400.0, 0.6, Pass::Low).filter(150.0, 0.6, Pass::High);
    bass.filter(520.0, 0.7, Pass::Low).drive(1.6);

    let mut tunes = tune(
        32.0,
        "r/.5 D5/.5 F5/.5 A5/1 G5/.5 F5/1 | E5/.5 D5/1 C5/.5 A4/2 | r/.5 C5/.5 E5/.5 G5/1 E5/.5 C5/1 | D5/.5 F5/.5 A5/.25 Bb5/.75 A5/1 F#5/1 |
         r/.5 D5/.5 F5/.5 Bb5/1 A5/.5 F5/1 | G5/.5 E5/.5 D5/1 E5/.5 C5/1.5 | A4/.5 C5/.5 D5/.5 E5/1.5 C5/1 | r/2 A4/.5 C5/.5 D5/1",
    );
    tunes.extend(tune(
        64.0,
        "F5/1.5 D5/.5 C5/2 | E5/1.5 C5/.5 G4/2 | r/.5 D5/.5 F5/1 A5/2 | G5/1.5 E5/.5 C5/2 |
         r/.5 D5/.5 F5/.5 A5/1.5 F5/1 | G5/1 F5/1 C#5/2 | E5/1.5 D5/.5 A4/1 C5/1 | D5/3 r/1",
    ));
    // Hardly there the first time round: a phrase in the fourth bar and the eighth.
    tunes.extend(tune(12.0, "r/2 F5/.5*.6 D5/.5*.6 C5/1*.6"));
    tunes.extend(tune(28.0, "r/1 A4/.5*.6 C5/.5*.6 E5/2*.6"));
    let mut vibes = time.tape();
    for note in &tunes {
        vibes.lay(time.at(note.at) + 0.012 + dice.within(0.008), &bar(note.note, 0.42 + 0.12 * note.long, 0.55), 0.3 * note.hard);
    }
    vibes.delay(time.beat() * 0.75, 0.32, 2200.0, 0.28).filter(4200.0, 0.6, Pass::Low);

    let kick = Drum::new(2, &mut dice, |dice| synth::kick(118.0, 48.0, 0.1, 0.12, dice));
    let snare = Drum::new(4, &mut dice, |dice| synth::snare(186.0, 0.5, 0.075, 0.22, dice));
    let rim = Drum::new(2, &mut dice, |_| synth::rim(820.0));
    let hat = Drum::new(5, &mut dice, |dice| synth::hat(0.022, 0.2, dice));
    let open = Drum::new(2, &mut dice, |dice| synth::hat(0.11, 0.15, dice));
    let mut drums = time.tape();
    let mut beats = Vec::new();
    for at in 0..time.bars {
        // The beat steps back for the last bar of each eight, and for the first of the third.
        let last = at % 8 == 7;
        let steps = if last { "x------x--------" } else if at % 2 == 0 { "x------x--o-----" } else { "x--o-----xo-----" };
        kick.play(&mut drums, &time, at, steps, (0.85, 0.002), &mut dice);
        beats.extend(crate::score::hits(at as f32 * 4.0, steps).iter().map(|(beat, _)| time.at(*beat)));
        snare.play(&mut drums, &time, at, if last { "----x-------x-.o" } else { "----x--.----x---" }, (0.5, 0.004), &mut dice);
        if at % 4 == 2 {
            rim.play(&mut drums, &time, at, "----------.---.-", (0.4, 0.004), &mut dice);
        }
        if at != 16 {
            hat.play(&mut drums, &time, at, if at % 2 == 0 { "x-o-x-o.x-o-x-o-" } else { "x-o-x-o-x.o-x---" }, (0.23, 0.005), &mut dice);
        }
        if at % 2 == 1 && !last {
            open.play(&mut drums, &time, at, "--------------o-", (0.2, 0.004), &mut dice);
        }
    }
    drums.drive(1.5).filter(6500.0, 0.6, Pass::Low).room(0.1, 3000.0, 0.12, 1.0);

    // The tape itself: a breath of noise, and dust on it.
    let mut dust = time.tape();
    let long = dust.samples.len();
    for x in &mut dust.samples {
        *x = dice.next() * 0.006;
    }
    for _ in 0..(long as f32 / synth::RATE * 5.0) as usize {
        let at = (dice.next() * 0.5 + 0.5) * long as f32 / synth::RATE;
        let hard = (dice.next() * 0.5 + 0.5).powi(3) * 0.09 + 0.01;
        let tick: Vec<f32> = (0..60).map(|n| dice.next() * (-(n as f32) / 14.0).exp()).collect();
        dust.lay(at, &tick, hard);
    }
    dust.filter(1800.0, 0.5, Pass::Band);

    let mut all = time.tape();
    all.mix(&keys, 1.5);
    all.mix(&vibes, 0.85);
    all.room(0.35, 2600.0, 0.32, 1.0).duck(&beats, 0.3, 0.32);
    all.mix(&bass, 0.27);
    all.mix(&drums, 0.62);
    all.wow(0.0009);
    all.mix(&dust, 0.8);
    all.filter(7000.0, 0.6, Pass::Low).glue(0.22, 2.5).drive(1.2);
    all
}
