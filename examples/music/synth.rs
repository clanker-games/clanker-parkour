//! What the music is made with: a tape that goes round, voices that give a note as samples,
//! drums, and effects. A [`Tape`] is as long as its song, and what goes past its end goes on
//! at its start, so a song loops with the ring of its last bar under its first.

use std::f32::consts::{PI, TAU};

/// Samples a second while a song is made. It is written at half of that.
pub const RATE: f32 = 44_100.0;

/// Noise that is the same every time.
pub struct Dice(u32);

impl Dice {
    pub fn new(seed: u32) -> Dice {
        Dice(seed.wrapping_mul(0x9e37_79b9) | 1)
    }

    /// From −1 to 1.
    pub fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / u32::MAX as f32 * 2.0 - 1.0
    }

    pub fn within(&mut self, by: f32) -> f32 {
        self.next() * by
    }
}

/// The pitch of a note by its number, 69 the A of 440 Hz.
pub fn hz(note: f32) -> f32 {
    440.0 * 2f32.powf((note - 69.0) / 12.0)
}

fn count(seconds: f32) -> usize {
    (seconds * RATE) as usize
}

/// A filter whose pitch may move on every sample.
#[derive(Default, Clone, Copy)]
pub struct Filter {
    a: f32,
    b: f32,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Pass {
    Low,
    Band,
    High,
}

impl Filter {
    pub fn next(&mut self, x: f32, hz: f32, q: f32, pass: Pass) -> f32 {
        let g = (PI * (hz / RATE).clamp(0.0002, 0.46)).tan();
        let k = 1.0 / q;
        let a1 = 1.0 / (1.0 + g * (g + k));
        let v3 = x - self.b;
        let v1 = a1 * self.a + g * a1 * v3;
        let v2 = self.b + g * v1;
        (self.a, self.b) = (2.0 * v1 - self.a, 2.0 * v2 - self.b);
        match pass {
            Pass::Low => v2,
            Pass::Band => k * v1,
            Pass::High => x - k * v1 - v2,
        }
    }
}

/// The corner a saw or a pulse has at `t` of its round, taken off so that it does not ring.
fn corner(t: f32, dt: f32) -> f32 {
    if t < dt {
        let t = t / dt;
        t + t - t * t - 1.0
    } else if t > 1.0 - dt {
        let t = (t - 1.0) / dt;
        t * t + t + t + 1.0
    } else {
        0.0
    }
}

pub fn saw(phase: f32, dt: f32) -> f32 {
    2.0 * phase - 1.0 - corner(phase, dt)
}

pub fn pulse(phase: f32, dt: f32, duty: f32) -> f32 {
    let flat = if phase < duty { 1.0 } else { -1.0 };
    flat + corner(phase, dt) - corner((phase - duty).rem_euclid(1.0), dt)
}

/// How a note comes and goes: seconds to come, to fall to `hold`, and to go once let go.
#[derive(Clone, Copy)]
pub struct Shape {
    pub come: f32,
    pub fall: f32,
    pub hold: f32,
    pub go: f32,
}

impl Shape {
    pub const fn new(come: f32, fall: f32, hold: f32, go: f32) -> Shape {
        Shape { come, fall, hold, go }
    }

    pub fn at(&self, t: f32, long: f32) -> f32 {
        let on = |t: f32| {
            if t < self.come {
                t / self.come
            } else {
                self.hold + (1.0 - self.hold) * (-(t - self.come) / self.fall).exp()
            }
        };
        if t < long { on(t) } else { on(long) * (-(t - long) / self.go * 3.0).exp() * (1.0 - (t - long) / (self.go * 2.0)).max(0.0) }
    }

    fn samples(&self, long: f32) -> usize {
        count(long + self.go * 2.0)
    }
}

/// Saws a little apart from one another through a filter that opens and shuts.
#[derive(Clone, Copy)]
pub struct Saws {
    pub shape: Shape,
    pub voices: usize,
    /// How far apart the outer ones are, in semitones.
    pub apart: f32,
    pub low: f32,
    /// How far over that the filter opens at first, and the seconds it takes to shut.
    pub opens: f32,
    pub shuts: f32,
    pub q: f32,
    /// The part of an octave lower, as a pulse.
    pub under: f32,
}

impl Saws {
    pub fn note(&self, note: f32, long: f32, dice: &mut Dice) -> Vec<f32> {
        let mut phases: Vec<f32> = (0..self.voices).map(|_| dice.next() * 0.5 + 0.5).collect();
        let steps: Vec<f32> = (0..self.voices)
            .map(|k| {
                let at = if self.voices == 1 { 0.0 } else { k as f32 / (self.voices - 1) as f32 - 0.5 };
                hz(note + at * self.apart) / RATE
            })
            .collect();
        let (mut under, step_under) = (0.0f32, hz(note - 12.0) / RATE);
        let mut filters = [Filter::default(); 2];
        let level = 1.0 / (self.voices as f32).sqrt();
        (0..self.shape.samples(long))
            .map(|n| {
                let t = n as f32 / RATE;
                let mut x = 0.0;
                for (phase, step) in phases.iter_mut().zip(&steps) {
                    x += saw(*phase, *step) * level;
                    *phase = (*phase + step).fract();
                }
                x += pulse(under, step_under, 0.5) * self.under;
                under = (under + step_under).fract();
                let cut = self.low + self.opens * (-t / self.shuts).exp();
                let x = filters[0].next(x, cut, self.q, Pass::Low);
                filters[1].next(x, cut * 1.4, 0.6, Pass::Low) * self.shape.at(t, long)
            })
            .collect()
    }
}

/// An electric piano: a sine bent by another, and the bright knock of the hammer.
pub fn tines(note: f32, long: f32, hard: f32) -> Vec<f32> {
    let f = hz(note);
    let shape = Shape::new(0.003, 1.5 * (261.0 / f).powf(0.35), 0.0, 0.22);
    (0..shape.samples(long))
        .map(|n| {
            let t = n as f32 / RATE;
            let w = TAU * f * t;
            let bend = (0.35 + 1.1 * hard) * (-t / 0.55).exp() + 0.12;
            let body = (w + bend * (w * 1.0).sin()).sin();
            let bark = 0.22 * hard * (-t / 0.09).exp() * (w * 7.0).sin() * (-f / 1400.0).exp();
            let tine = 0.1 * hard * (-t / 0.035).exp() * (w * 14.1).sin() * (-f / 700.0).exp();
            (body * 0.8 + bark + tine) * shape.at(t, long) * (0.45 + 0.55 * hard)
        })
        .collect()
}

/// A bar that is struck and hums: a vibraphone, or with a longer ring a bell.
pub fn bar(note: f32, ring: f32, bright: f32) -> Vec<f32> {
    let f = hz(note);
    (0..count(ring * 5.0))
        .map(|n| {
            let t = n as f32 / RATE;
            let one = |ratio: f32, level: f32, last: f32| {
                if f * ratio > 15_000.0 { 0.0 } else { level * (TAU * f * ratio * t).sin() * (-t / (ring * last)).exp() }
            };
            let sway = 1.0 + 0.16 * (TAU * 5.2 * t).sin();
            let end = (1.0 - t / (ring * 5.0)).min(1.0);
            (one(1.0, 0.8, 1.0) * sway + one(3.98, 0.26 * bright, 0.28) + one(9.6, 0.1 * bright, 0.08)) * (t / 0.002).min(1.0) * end
        })
        .collect()
}

/// A string that is plucked: noise that goes round and loses its edge.
pub fn string(note: f32, long: f32, bright: f32, last: f32, dice: &mut Dice) -> Vec<f32> {
    let round = RATE / hz(note);
    let whole = (round - 0.5).floor().max(2.0) as usize;
    let part = round - 0.5 - whole as f32;
    let mut line = vec![0.0; whole + 1];
    let mut soft = 0.0;
    for x in &mut line {
        soft += (dice.next() - soft) * bright;
        *x = soft;
    }
    let mean = line.iter().sum::<f32>() / line.len() as f32;
    let peak = line.iter().fold(0.0f32, |peak, x| peak.max((x - mean).abs())).max(1e-6);
    for x in &mut line {
        *x = (*x - mean) / peak;
    }
    let keep = 0.001f32.powf(1.0 / (last * hz(note)));
    let (mut at, mut was) = (0, 0.0);
    let go = 0.05;
    (0..count(long + go * 2.0))
        .map(|n| {
            let t = n as f32 / RATE;
            let next = (at + 1) % line.len();
            // Between two samples, so that it is in tune.
            let now = line[next] * (1.0 - part) + line[at] * part;
            let out = now;
            line[at] = keep * 0.5 * (now + was);
            was = now;
            at = next;
            if t < long { out } else { out * (-(t - long) / go * 4.0).exp() }
        })
        .collect()
}

/// One note of a line that glides: when it begins, how long it is, its number and how hard.
#[derive(Clone, Copy, Debug)]
pub struct Note {
    pub at: f32,
    pub long: f32,
    pub note: f32,
    pub hard: f32,
}

/// A voice that sings a line, one note at a time, and slides from one to the next.
#[derive(Clone, Copy)]
pub struct Line {
    pub shape: Shape,
    /// How it sounds: a share of saw, of pulse and of sine, and the width of the pulse.
    pub mix: (f32, f32, f32),
    pub duty: f32,
    pub glide: f32,
    /// How far it shakes, in semitones, how often, and the seconds until it does.
    pub shake: (f32, f32, f32),
    pub low: f32,
    pub opens: f32,
    pub q: f32,
    /// The breath in it.
    pub air: f32,
}

impl Line {
    /// The samples of `notes`, whose times are seconds from the first sample.
    pub fn sing(&self, notes: &[Note], dice: &mut Dice) -> Vec<f32> {
        let end = notes.iter().map(|note| note.at + note.long).fold(0.0, f32::max) + self.shape.go * 2.0;
        let mut out = vec![0.0; count(end)];
        let (mut phase, mut apart) = (0.0f32, 0.37f32);
        let Some(first) = notes.first() else {
            return out;
        };
        let mut pitch = first.note;
        let (mut filter, mut breath, mut on) = (Filter::default(), Filter::default(), 0usize);
        let mut level = 0.0f32;
        for (n, out) in out.iter_mut().enumerate() {
            let t = n as f32 / RATE;
            while on + 1 < notes.len() && notes[on + 1].at <= t {
                on += 1;
            }
            let now = notes[on];
            if t < now.at {
                continue;
            }
            let since = t - now.at;
            pitch += (now.note - pitch) * (1.0 - (-1.0 / (self.glide.max(0.0005) * RATE)).exp());
            let shakes = ((since - self.shake.2) / 0.25).clamp(0.0, 1.0) * self.shake.0;
            let f = hz(pitch + shakes * (TAU * self.shake.1 * t).sin());
            let (step, step_apart) = (f / RATE, f * 1.004 / RATE);
            phase = (phase + step).fract();
            apart = (apart + step_apart).fract();
            let x = self.mix.0 * 0.5 * (saw(phase, step) + saw(apart, step_apart))
                + self.mix.1 * pulse(phase, step, self.duty)
                + self.mix.2 * (TAU * phase).sin();
            let to = self.shape.at(since, now.long) * now.hard;
            // Never quicker than a few thousandths of a second, so that no note clicks.
            level += (to - level) * 0.012;
            let noise = breath.next(dice.next(), f * 2.0, 1.5, Pass::Band) * self.air;
            let cut = self.low + self.opens * level;
            *out = filter.next(x + noise, cut, self.q, Pass::Low) * level;
        }
        out
    }
}

// The drums.

pub fn kick(from: f32, to: f32, long: f32, click: f32, dice: &mut Dice) -> Vec<f32> {
    let mut phase = 0.0;
    let mut filter = Filter::default();
    (0..count(long * 5.0))
        .map(|n| {
            let t = n as f32 / RATE;
            phase += (to + (from - to) * (-t / 0.022).exp()) / RATE;
            let edge = filter.next(dice.next(), 3200.0, 0.8, Pass::Band) * (-t / 0.003).exp() * click;
            ((TAU * phase).sin() * 1.5 * (-t / long).exp()).tanh() + edge
        })
        .collect()
}

/// `tone` its pitch, `body` how much of that there is, `long` how long its rattle lasts.
pub fn snare(tone: f32, body: f32, long: f32, bright: f32, dice: &mut Dice) -> Vec<f32> {
    let (mut low, mut high) = (Filter::default(), Filter::default());
    (0..count((long * 6.0).max(0.25)))
        .map(|n| {
            let t = n as f32 / RATE;
            let drop = 1.0 + 0.5 * (-t / 0.012).exp();
            let skin = ((TAU * tone * drop * t).sin() + 0.6 * (TAU * tone * 1.78 * t).sin()) * (-t / 0.055).exp() * body;
            let noise = dice.next();
            let wires = low.next(noise, 1900.0, 0.6, Pass::Band) * 1.3 + high.next(noise, 5200.0, 0.7, Pass::High) * bright;
            skin + wires * (-t / long).exp() * (t / 0.0006).min(1.0)
        })
        .collect()
}

/// Six pulses out of tune with one another, and noise, both high.
pub fn hat(long: f32, bright: f32, dice: &mut Dice) -> Vec<f32> {
    const RATIOS: [f32; 6] = [1.0, 1.342, 1.2312, 1.6532, 1.9523, 2.1523];
    let mut phases = [0.0f32; 6];
    let (mut one, mut two) = (Filter::default(), Filter::default());
    (0..count(long * 6.0))
        .map(|n| {
            let t = n as f32 / RATE;
            let mut x = 0.0;
            for (phase, ratio) in phases.iter_mut().zip(RATIOS) {
                let step = 3100.0 * ratio / RATE;
                *phase = (*phase + step).fract();
                x += pulse(*phase, step, 0.5) / 6.0;
            }
            let x = x * 0.7 + dice.next() * 0.6;
            let x = one.next(x, 6200.0, 0.8, Pass::High);
            two.next(x, 5000.0 + 9000.0 * bright, 0.7, Pass::Low) * (-t / long).exp()
        })
        .collect()
}

pub fn clap(long: f32, dice: &mut Dice) -> Vec<f32> {
    let mut filter = Filter::default();
    (0..count(long * 6.0 + 0.04))
        .map(|n| {
            let t = n as f32 / RATE;
            let hands: f32 = [0.0, 0.011, 0.022].iter().map(|at| if t >= *at { (-(t - at) / 0.004).exp() } else { 0.0 }).sum();
            let room = if t > 0.03 { (-(t - 0.03) / long).exp() } else { 0.0 };
            filter.next(dice.next(), 1500.0, 1.1, Pass::Band) * (hands + room) * 1.6
        })
        .collect()
}

/// The stick on the edge of the drum.
pub fn rim(tone: f32) -> Vec<f32> {
    (0..count(0.12))
        .map(|n| {
            let t = n as f32 / RATE;
            ((TAU * tone * t).sin() + 0.7 * (TAU * tone * 2.7 * t).sin()) * (-t / 0.012).exp()
        })
        .collect()
}

pub fn shaker(long: f32, dice: &mut Dice) -> Vec<f32> {
    let mut filter = Filter::default();
    (0..count(long * 5.0))
        .map(|n| {
            let t = n as f32 / RATE;
            filter.next(dice.next(), 6500.0, 1.2, Pass::Band) * (t / (long * 0.6)).min(1.0) * (-t / long).exp()
        })
        .collect()
}

pub fn tom(tone: f32, dice: &mut Dice) -> Vec<f32> {
    let mut phase = 0.0;
    let mut filter = Filter::default();
    (0..count(0.7))
        .map(|n| {
            let t = n as f32 / RATE;
            phase += tone * (1.0 + 0.6 * (-t / 0.03).exp()) / RATE;
            (TAU * phase).sin() * (-t / 0.16).exp() + filter.next(dice.next(), 900.0, 0.7, Pass::Band) * 0.4 * (-t / 0.03).exp()
        })
        .collect()
}

/// The noise of a game of old: one of so many steps, held for a while each.
pub fn hiss(step: f32, long: f32, dice: &mut Dice) -> Vec<f32> {
    let (mut held, mut left) = (0.0, 0.0);
    (0..count(long * 4.0))
        .map(|n| {
            if left <= 0.0 {
                held = if dice.next() > 0.0 { 1.0 } else { -1.0 };
                left += RATE / step;
            }
            left -= 1.0;
            // Sixteen levels, as it had.
            let level = (-(n as f32) / RATE / long).exp();
            held * (level * 15.0).round() / 15.0
        })
        .collect()
}

/// As long as its song, and round again.
#[derive(Clone)]
pub struct Tape {
    pub samples: Vec<f32>,
}

impl Tape {
    pub fn new(seconds: f32) -> Tape {
        // An even count, as it is written at half the rate.
        Tape { samples: vec![0.0; count(seconds) / 2 * 2] }
    }

    fn seconds(&self) -> f32 {
        self.samples.len() as f32 / RATE
    }

    /// Lays samples down from a second on, which may be before its start.
    pub fn lay(&mut self, at: f32, samples: &[f32], level: f32) {
        let long = self.samples.len();
        let from = (at * RATE).round().rem_euclid(long as f32) as usize;
        for (n, x) in samples.iter().enumerate() {
            self.samples[(from + n) % long] += x * level;
        }
    }

    pub fn mix(&mut self, other: &Tape, level: f32) {
        for (x, y) in self.samples.iter_mut().zip(&other.samples) {
            *x += y * level;
        }
    }

    /// Runs what has a memory over it twice, and keeps the second time round: by then what
    /// rings at its end rings on at its start.
    fn round(&mut self, mut each: impl FnMut(f32, f32) -> f32) -> &mut Tape {
        for x in &self.samples {
            each(*x, 0.0);
        }
        for n in 0..self.samples.len() {
            self.samples[n] = each(self.samples[n], n as f32 / RATE);
        }
        self
    }

    pub fn filter(&mut self, hz: f32, q: f32, pass: Pass) -> &mut Tape {
        let mut filter = Filter::default();
        self.round(|x, _| filter.next(x, hz, q, pass))
    }

    /// A filter that goes up and down, `rounds` times in the song.
    pub fn sweep(&mut self, from: f32, to: f32, rounds: f32, q: f32) -> &mut Tape {
        let long = self.seconds();
        let mut filter = Filter::default();
        self.round(|x, t| {
            let share = 0.5 - 0.5 * (TAU * rounds * t / long).cos();
            filter.next(x, from * (to / from).powf(share), q, Pass::Low)
        })
    }

    pub fn drive(&mut self, by: f32) -> &mut Tape {
        for x in &mut self.samples {
            *x = (*x * by).tanh() / by.tanh();
        }
        self
    }

    /// Down and up again as it is played, `depth` of it, `each` times a second.
    pub fn sway(&mut self, depth: f32, each: f32) -> &mut Tape {
        // A whole number of times in the song, so that its end meets its start.
        let long = self.seconds();
        let turns = (each * long).round().max(1.0);
        for (n, x) in self.samples.iter_mut().enumerate() {
            let t = n as f32 / RATE / long;
            *x *= 1.0 - depth * (0.5 + 0.5 * (TAU * turns * t).sin());
        }
        self
    }

    /// Itself again after `seconds`, and again, each `back` of the one before and duller.
    pub fn delay(&mut self, seconds: f32, back: f32, dull: f32, wet: f32) -> &mut Tape {
        let mut line = vec![0.0; count(seconds).max(1)];
        let (mut at, mut filter, mut thin) = (0, Filter::default(), Filter::default());
        self.round(|x, _| {
            let out = line[at];
            let kept = filter.next(out, dull, 0.7, Pass::Low);
            line[at] = x + thin.next(kept, 180.0, 0.7, Pass::High) * back;
            at = (at + 1) % line.len();
            x + out * wet
        })
    }

    /// Copies whose delay goes to and fro, a little: more than one of it.
    pub fn chorus(&mut self, depth: f32, each: f32, wet: f32) -> &mut Tape {
        let long = self.seconds();
        let turns = (each * long).round().max(1.0);
        let mut line = vec![0.0; 4096];
        let mut at = 0usize;
        self.round(|x, t| {
            line[at % 4096] = x;
            let read = |phase: f32| {
                let back = (0.012 + depth * (TAU * (turns * t / long + phase)).sin()) * RATE;
                let (whole, part) = (back.floor(), back.fract());
                let one = |k: usize| line[(at + 4096 - whole as usize - k) % 4096];
                one(0) * (1.0 - part) + one(1) * part
            };
            let out = x + (read(0.0) + read(0.33) + read(0.66)) * wet / 3.0f32.sqrt();
            at = (at + 1) % 4096;
            out
        })
    }

    /// An old machine: the pitch wanders, slowly and a little fast.
    pub fn wow(&mut self, depth: f32) -> &mut Tape {
        let long = self.seconds();
        let (slow, fast) = ((0.55 * long).round(), (6.1 * long).round());
        let from = self.samples.clone();
        for (n, x) in self.samples.iter_mut().enumerate() {
            let t = n as f32 / RATE / long;
            let off = depth * RATE * ((TAU * slow * t).sin() + 0.06 * (TAU * fast * t).sin());
            let at = n as f32 + off;
            let whole = at.floor();
            let one = |k: f32| from[(whole + k).rem_euclid(from.len() as f32) as usize % from.len()];
            *x = one(0.0) + (one(1.0) - one(0.0)) * (at - whole);
        }
        self
    }

    /// A room: eight lines that feed one another, `size` from 0 to 1, `dull` in hertz.
    pub fn room(&mut self, size: f32, dull: f32, wet: f32, dry: f32) -> &mut Tape {
        const LINES: [f32; 8] = [0.0297, 0.0371, 0.0411, 0.0437, 0.0533, 0.0617, 0.0683, 0.0797];
        const SPREAD: [f32; 3] = [0.0051, 0.0077, 0.0123];
        let scale = 0.6 + size;
        let mut lines: Vec<Vec<f32>> = LINES.iter().map(|long| vec![0.0; count(long * scale)]).collect();
        let mut at = [0usize; 8];
        let mut filters = [Filter::default(); 8];
        let mut spread: Vec<Vec<f32>> = SPREAD.iter().map(|long| vec![0.0; count(*long)]).collect();
        let mut spread_at = [0usize; 3];
        let mut thin = Filter::default();
        let back = 0.72 + 0.26 * size;
        self.round(|dry_in, _| {
            let mut x = thin.next(dry_in, 220.0, 0.7, Pass::High);
            for (line, at) in spread.iter_mut().zip(&mut spread_at) {
                let was = line[*at];
                let to = x + was * 0.6;
                line[*at] = to;
                x = was - to * 0.6;
                *at = (*at + 1) % line.len();
            }
            let mut out = [0.0; 8];
            for k in 0..8 {
                out[k] = filters[k].next(lines[k][at[k]], dull, 0.6, Pass::Low);
            }
            let share = out.iter().sum::<f32>() * 0.25;
            for k in 0..8 {
                lines[k][at[k]] = x + (out[k] - share) * back;
                at[k] = (at[k] + 1) % lines[k].len();
            }
            let wide: f32 = out.iter().enumerate().map(|(k, x)| if k % 2 == 0 { *x } else { -x }).sum();
            dry_in * dry + wide * 0.35 * wet
        })
    }

    /// Makes way at each of `times`, `depth` of it, and is back after some `seconds`.
    pub fn duck(&mut self, times: &[f32], depth: f32, seconds: f32) -> &mut Tape {
        let long = self.samples.len();
        let mut level = vec![1.0f32; long];
        for at in times {
            let from = (at * RATE).round().rem_euclid(long as f32) as usize;
            for n in 0..count(seconds) {
                let share = n as f32 / count(seconds) as f32;
                let to = 1.0 - depth * (1.0 - share * share * (3.0 - 2.0 * share)) * (n as f32 / 90.0).min(1.0);
                let place = &mut level[(from + n) % long];
                *place = place.min(to);
            }
        }
        for (x, level) in self.samples.iter_mut().zip(level) {
            *x *= level;
        }
        self
    }

    /// Holds the loud down, so that the whole sits together.
    pub fn glue(&mut self, over: f32, ratio: f32) -> &mut Tape {
        let mut level = 0.0f32;
        self.round(|x, _| {
            let now = x.abs();
            level += (now - level) * if now > level { 0.004 } else { 0.0002 };
            let gain = if level > over { (over / level).powf(1.0 - 1.0 / ratio) } else { 1.0 };
            x * gain
        })
    }

    /// How loud it is: the root of the mean square of what an ear hears most of, in decibels.
    pub fn loud(&self) -> f32 {
        let (mut low, mut high) = (Filter::default(), Filter::default());
        let sum: f64 = (self.samples.iter())
            .map(|x| {
                let x = low.next(high.next(*x, 250.0, 0.6, Pass::High), 7000.0, 0.7, Pass::Low);
                f64::from(x * x)
            })
            .sum();
        10.0 * (sum / self.samples.len() as f64).log10() as f32
    }

    /// At `loud`, with no sample past `most`, at half the rate as 16-bit samples of a WAV file.
    pub fn wav(mut self, loud: f32, most: f32) -> Vec<u8> {
        self.filter(28.0, 0.7, Pass::High);
        for _ in 0..3 {
            let by = 10f32.powf((loud - self.loud()) / 20.0);
            for x in &mut self.samples {
                let y = *x * by / most;
                // Straight up to three quarters, and round over from there.
                let over = (y.abs() - 0.75).max(0.0);
                *x = if over > 0.0 { y.signum() * (0.75 + 0.25 * (over / 0.25).tanh()) } else { y } * most;
            }
        }
        let long = self.samples.len();
        // What is over what the half rate holds is taken off first.
        const REACH: i32 = 48;
        let weights: Vec<f32> = (-REACH..=REACH)
            .map(|n| {
                let (x, cut) = (n as f32, 0.232);
                let sinc = if n == 0 { 2.0 * cut } else { (TAU * cut * x).sin() / (PI * x) };
                let at = (x + REACH as f32) / (2 * REACH) as f32;
                sinc * (0.42 - 0.5 * (TAU * at).cos() + 0.08 * (2.0 * TAU * at).cos())
            })
            .collect();
        let data: Vec<u8> = (0..long / 2)
            .flat_map(|n| {
                let x: f32 = (weights.iter().enumerate())
                    .map(|(k, weight)| weight * self.samples[(n * 2 + long + k - REACH as usize) % long])
                    .sum();
                ((x.clamp(-1.0, 1.0) * 32_767.0).round() as i16).to_le_bytes()
            })
            .collect();
        let rate = RATE as u32 / 2;
        let mut wav = Vec::with_capacity(data.len() + 44);
        wav.extend(b"RIFF");
        wav.extend((data.len() as u32 + 36).to_le_bytes());
        wav.extend(b"WAVEfmt ");
        wav.extend(16u32.to_le_bytes());
        wav.extend(1u16.to_le_bytes());
        wav.extend(1u16.to_le_bytes());
        wav.extend(rate.to_le_bytes());
        wav.extend((rate * 2).to_le_bytes());
        wav.extend(2u16.to_le_bytes());
        wav.extend(16u16.to_le_bytes());
        wav.extend(b"data");
        wav.extend((data.len() as u32).to_le_bytes());
        wav.extend(data);
        wav
    }
}
