//! Writes the radio's music, `assets/radio_*.wav`, from the songs in this folder: one for each
//! station, made of nothing but what is in `synth.rs`. `cargo run -q --release --example music`
//! makes them all, `-- lofi funk` some of them. What it prints is how long each is and what
//! it weighs; hear them with `cargo sim sound --page`.

// The math library's own sines are fine here: the files are what the game has, and they are
// written once and the same for everyone.
#![allow(clippy::disallowed_methods)]

mod ambient;
mod chip;
mod drums;
mod funk;
mod jungle;
mod lofi;
mod night;
mod score;
mod synth;

use synth::Tape;

/// A song: the station's sound, what makes it, and how loud it is written, in decibels. One
/// that is full is heard as louder than one that is not at the same number.
type Song = (&'static str, fn() -> Tape, f32);

const SONGS: [Song; 6] = [
    ("lofi", lofi::song, -23.0),
    ("night", night::song, -23.0),
    ("jungle", jungle::song, -23.0),
    ("funk", funk::song, -23.0),
    ("ambient", ambient::song, -24.0),
    ("chip", chip::song, -24.0),
];

fn main() {
    let wanted: Vec<String> = std::env::args().skip(1).collect();
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/");
    std::thread::scope(|all| {
        for (name, song, loud) in SONGS {
            if !wanted.is_empty() && !wanted.iter().any(|one| one == name) {
                continue;
            }
            all.spawn(move || {
                let tape = song();
                let seconds = tape.samples.len() as f32 / synth::RATE;
                let wav = tape.wav(loud, 0.8);
                let path = format!("{folder}radio_{name}.wav");
                std::fs::write(&path, &wav).unwrap_or_else(|why| panic!("{path}: {why}"));
                println!("{name:8} {seconds:6.2} s  {:4.1} MB", wav.len() as f32 / 1e6);
            });
        }
    });
}
