//! How the music is written down: beats, drums as a line of steps, and tunes as words.

use crate::synth::{Note, Tape};

/// The time of a song: beats a minute, and how late the second of two sixteenths comes, half
/// for as even as they are written.
#[derive(Clone, Copy)]
pub struct Time {
    pub bpm: f32,
    pub swing: f32,
    pub bars: usize,
}

impl Time {
    pub fn beat(&self) -> f32 {
        60.0 / self.bpm
    }

    /// The second a beat of the song falls on.
    pub fn at(&self, beat: f32) -> f32 {
        let eighth = (beat * 2.0).floor() * 0.5;
        let share = (beat - eighth) * 2.0;
        let swung = if share < 0.5 { share * 2.0 * self.swing } else { self.swing + (share - 0.5) * 2.0 * (1.0 - self.swing) };
        (eighth + swung * 0.5) * self.beat()
    }

    pub fn tape(&self) -> Tape {
        Tape::new(self.bars as f32 * 4.0 * self.beat())
    }
}

/// The number of a note by its name, `C#4`, 60 the middle C.
pub fn number(name: &str) -> f32 {
    let mut letters = name.chars();
    let letter = letters.next().expect("a note has a letter");
    let mut note = match letter {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        'B' => 11,
        _ => panic!("no note `{name}`"),
    };
    let mut rest = letters.as_str();
    if let Some(on) = rest.strip_prefix('#') {
        (note, rest) = (note + 1, on);
    } else if let Some(on) = rest.strip_prefix('b') {
        (note, rest) = (note - 1, on);
    }
    let octave: i32 = rest.parse().unwrap_or_else(|_| panic!("no note `{name}`"));
    (note + 12 * (octave + 1)) as f32
}

/// The notes of a chord: `F3 Bb3 D4`.
pub fn chord(text: &str) -> Vec<f32> {
    text.split_whitespace().map(number).collect()
}

/// A tune from beat `from` on, in beats: `D5/.5 r/1 F5/2*.6`, each a note or a rest, how long,
/// and how hard. Bars are parted by `|`, and each has to be full.
pub fn tune(from: f32, text: &str) -> Vec<Note> {
    let mut notes = Vec::new();
    let mut at = from;
    for (k, bar) in text.split('|').enumerate() {
        let began = at;
        for word in bar.split_whitespace() {
            let (name, rest) = word.split_once('/').unwrap_or_else(|| panic!("`{word}` has no length"));
            let (long, hard) = rest.split_once('*').unwrap_or((rest, "1"));
            let read = |text: &str| -> f32 { text.parse().unwrap_or_else(|_| panic!("`{word}`: no number")) };
            let (long, hard) = (read(long), read(hard));
            if name != "r" {
                notes.push(Note { at, long, note: number(name), hard });
            }
            at += long;
        }
        assert!((at - began - 4.0).abs() < 1e-3, "bar {k} of a tune from beat {from} has {} beats: {bar}", at - began);
    }
    notes
}

/// A line of steps, sixteen to a bar: `x` is a hit, `o` a softer one, `.` hardly one.
pub fn hits(from: f32, text: &str) -> Vec<(f32, f32)> {
    assert!(text.len().is_multiple_of(16), "`{text}` is no whole bars");
    (text.chars().enumerate())
        .filter_map(|(k, step)| {
            let hard = match step {
                'x' => 1.0,
                'o' => 0.62,
                '.' => 0.28,
                _ => return None,
            };
            Some((from + k as f32 * 0.25, hard))
        })
        .collect()
}
