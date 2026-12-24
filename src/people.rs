//! The runners' bodies as shapes: a part for each bone, made by code, and each in every
//! color it comes in. `cargo run -q --example shapes` writes them to
//! `assets/people.mesh`, and a test fails when the file is not what [`text`] gives.
//!
//! Each part is in a frame of its own: x ahead, y to the right and z up, from the joint
//! it hangs by. [`crate::figure`] puts them on the joints of a pose, and
//! [`crate::look`] says which of them someone has on.

use engine::prelude::*;

use crate::look::{CARGOS, HOODIE, JERSEY, PUFFER, Piece, SHORTS, STRIPED, TEE, TIGHTS, TRACK, VEST, WHITE as WHITE_CLOTH, name};
use crate::pose::{BALL, FOREARM, SHIN, SPINE, THIGH, UPPER_ARM};
use crate::shapes::{Paint, Shape, Skin, rings, written};

// What the keys of a shape here stand for: its own color, that a little darker, a trim that
// goes with it, and what is dark on any.
const OWN: char = '1';
const DARKER: char = '2';
const TRIM: char = '4';
const DARK: char = '5';

/// A color of the palette, the turn of its hue and how much lighter it is.
type Tone = (char, i32, i32);

/// As `COLORS`, `SKINS` and `DYES` of `src/look.rs` have them.
const CLOTH: [Tone; 12] = [
    ('O', 0, 1), ('B', 0, 6), ('L', 26, 8), ('B', 67, 7), ('3', 0, 0), ('w', 0, 4), ('r', 0, -4), ('V', 0, 0),
    ('c', 0, -5), ('B', 8, -22), ('S', -4, -14), ('I', 0, -6),
];
const SKIN: [Tone; 6] = [('n', -4, 0), ('m', -4, 6), ('m', -6, -4), ('l', -5, -5), ('l', -5, -21), ('k', -4, -20)];
const DYE: [Tone; 8] = [('b', 0, -8), ('p', 4, -8), ('W', -8, -4), ('O', -6, -12), ('3', 4, 10), ('K', 0, 6), ('w', 0, 6), ('B', 62, 0)];
const GHOST: Tone = ('w', 4, 34);

/// The keys' paints for something of `tone`: white has a dark trim, and all else a white one.
fn paints(tone: Tone, white: bool) -> Vec<Paint> {
    let (key, hue, light) = tone;
    let trim = if white { ('c', 0, -5) } else { ('V', 0, 0) };
    vec![(OWN, key, hue, light), (DARKER, key, hue, light - 15), (TRIM, trim.0, trim.1, trim.2), (DARK, 'b', 0, -8)]
}

/// A slice through a part: how high, how far ahead its middle is, and how deep and wide
/// it is to each side.
type Slice = (f32, f32, f32, f32);

/// A ring of eight corners, a box with its edges cut off.
fn ring((z, ahead, deep, wide): Slice) -> Vec<Vec3> {
    const ROUND: [(f32, f32); 8] = [
        (1.0, 0.5), (0.55, 1.0), (-0.55, 1.0), (-1.0, 0.5), (-1.0, -0.5), (-0.55, -1.0), (0.55, -1.0), (1.0, -0.5),
    ];
    ROUND.map(|(x, y)| vec3(ahead + x * deep, y * wide, z)).to_vec()
}

/// A part from its lowest slice up, `skin` its key by the band it goes up from: 0 is the
/// bottom and the last the top.
fn shell(slices: &[Slice], skin: impl Fn(usize) -> char) -> Shape {
    let (low, high) = (slices[0], slices[slices.len() - 1]);
    let all: Vec<Vec<Vec3>> = slices.iter().copied().map(ring).collect();
    let end = |(z, ahead, deep, _): Slice, out: f32| vec3(ahead, 0.0, z + out * deep.min(1.0) * 0.25);
    rings("", end(low, -1.0), &all, end(high, 1.0), |band, _| -> Skin { (skin(band), 0) })
}

/// The same shape somewhere else.
fn moved(mut shape: Shape, by: impl Fn(Vec3) -> Vec3) -> Shape {
    for corner in &mut shape.corners {
        *corner = by(*corner);
    }
    shape
}

/// A box by its middle and its size, one key all over.
fn lump(at: Vec3, size: Vec3, key: char) -> Shape {
    let half = size * 0.5;
    let corners: Vec<Vec3> = (0..8)
        .map(|k| {
            let sign = |bit: u32| if k >> bit & 1 == 1 { 1.0 } else { -1.0 };
            at + vec3(half.x * sign(0), half.y * sign(1), half.z * sign(2))
        })
        .collect();
    let sides = [[0, 2, 3, 1], [4, 5, 7, 6], [0, 1, 5, 4], [2, 6, 7, 3], [0, 4, 6, 2], [1, 3, 7, 5]];
    let faces = sides.into_iter().flat_map(|[a, b, c, d]| [([a, b, c], (key, 0)), ([a, c, d], (key, 0))]).collect();
    Shape { name: "", corners, faces, paints: Vec::new() }
}

/// A rough ball of six sides, all its own color.
fn ball(at: Vec3, wide: f32) -> Shape {
    let ring = |z: f32, out: f32| -> Vec<Vec3> {
        (0..6).map(|k| at + (Vec2::from_angle(std::f32::consts::TAU * k as f32 / 6.0) * (out * wide)).at_height(z * wide)).collect()
    };
    let end = vec3(0.0, 0.0, 0.95 * wide);
    rings("", at - end, &[ring(-0.42, 0.92), ring(0.5, 0.9)], at + end, |_, _| (OWN, 0))
}

/// Shapes as one part.
fn part(name: &'static str, paints: &[Paint], shapes: &[Shape]) -> Shape {
    let mut whole = Shape { name, corners: Vec::new(), faces: Vec::new(), paints: paints.to_vec() };
    for shape in shapes {
        let from = whole.corners.len();
        let tidy = |x: f32| (x * 100.0).round() / 100.0 + 0.0;
        whole.corners.extend(shape.corners.iter().map(|c| vec3(tidy(c.x), tidy(c.y), tidy(c.z))));
        whole.faces.extend(shape.faces.iter().map(|&(at, skin)| (at.map(|k| k + from), skin)));
    }
    whole
}

/// The same shapes in each of `tones`, by the names of a piece.
fn each(all: &mut Vec<Shape>, piece: Piece, shape: usize, tones: &[Tone], shapes: Vec<Shape>) {
    for (color, &tone) in tones.iter().enumerate() {
        let white = tones.len() == CLOTH.len() && color == WHITE_CLOTH;
        all.push(part(name(piece, shape, color), &paints(tone, white), &shapes));
    }
}

/// From the foot of the neck down to over the hips.
fn chest(top: usize) -> Vec<Shape> {
    let low = -SPINE + 0.35;
    let (wide, bare) = match top {
        TEE | JERSEY => (1.06, false),
        VEST => (0.92, true),
        _ => (1.0, false),
    };
    let edge = if matches!(top, TEE | STRIPED | JERSEY) { TRIM } else { DARKER };
    // What is under rolls of down shows only as the line between them.
    let thin = if top == PUFFER { 0.86 } else { 1.0 };
    let mut shapes = vec![shell(
        &[
            (low - 0.25, 0.0, 1.46, 1.86),
            (low + 0.3, 0.0, 1.42, 1.8),
            (-3.1, 0.05, 1.22, 1.6),
            (-1.9, 0.12, 1.42, 1.92 * wide),
            (-0.95, 0.05, 1.32, 2.06 * wide),
            (-0.35, -0.08, 1.0, if bare { 1.5 } else { 1.86 * wide }),
            (0.12, -0.1, 0.62, 0.72),
        ]
        .map(|(z, ahead, deep, wide)| (z, ahead, deep * thin, wide * thin)),
        // The hem and the collar are its trim.
        |band| if band <= 1 || band == 7 || top == PUFFER { edge } else { OWN },
    )];
    match top {
        // A small pack on the back.
        TEE => {
            shapes.push(moved(
                shell(&[(-3.3, 0.0, 0.5, 0.85), (-2.9, 0.0, 0.72, 1.05), (-1.3, 0.0, 0.68, 1.0), (-0.9, 0.05, 0.4, 0.7)], |_| DARK),
                |at| at + vec3(-1.6, 0.0, 0.0),
            ));
            shapes.push(lump(vec3(-2.35, 0.0, -2.4), vec3(0.25, 1.2, 0.7), TRIM));
        }
        // A stripe over the chest and round the back.
        STRIPED => shapes.push(shell(&[(-2.35, 0.1, 1.4, 1.86), (-1.75, 0.12, 1.5, 1.99)], |_| TRIM)),
        // A hood that lies on the back, and a pocket before.
        HOODIE => {
            shapes.push(moved(
                shell(&[(-1.7, 0.0, 0.35, 0.7), (-1.0, 0.0, 0.62, 1.35), (0.0, 0.0, 0.72, 1.3), (0.45, 0.1, 0.4, 0.9)], |_| OWN),
                |at| at + vec3(-1.35, 0.0, 0.0),
            ));
            shapes.push(lump(vec3(1.18, 0.0, -3.0), vec3(0.5, 1.9, 1.1), DARKER));
        }
        // Rolls of down over one another, a dark line between, and a collar that stands.
        PUFFER => {
            for (k, wide) in [1.86, 1.84, 1.98, 2.14].into_iter().enumerate() {
                let z = low + 0.2 + 1.0 * k as f32;
                shapes.push(shell(&[(z - 0.35, 0.04, 1.42, wide - 0.16), (z + 0.12, 0.06, 1.72, wide + 0.12), (z + 0.6, 0.04, 1.44, wide - 0.14)], |_| OWN));
            }
            shapes.push(shell(&[(-0.6, -0.06, 1.0, 1.24), (0.1, -0.02, 1.06, 1.18), (0.75, 0.0, 0.98, 1.06)], |_| DARKER));
            shapes.push(lump(vec3(1.68, 0.0, -2.6), vec3(0.24, 0.3, 3.7), TRIM));
        }
        // A one before and behind, and a stripe on each shoulder.
        JERSEY => {
            for side in [-1.0, 1.0] {
                shapes.push(lump(vec3(side * 1.34 + 0.08, 0.0, -2.2), vec3(0.24, 0.5, 1.7), TRIM));
                shapes.push(lump(vec3(side * 1.34 + 0.08, -0.34 * side, -1.6), vec3(0.24, 0.5, 0.42), TRIM));
                shapes.push(lump(vec3(side * 1.34 + 0.08, 0.0, -3.05), vec3(0.24, 1.2, 0.36), TRIM));
            }
        }
        _ => {}
    }
    shapes
}

fn hips() -> Vec<Shape> {
    let slices = [(-1.15, 0.0, 0.85, 1.0), (-0.7, -0.05, 1.3, 1.78), (0.0, -0.08, 1.28, 1.72), (0.5, 0.0, 1.05, 1.4)];
    vec![shell(&slices, |_| OWN)]
}

/// From the foot of the neck up.
fn head() -> Vec<Shape> {
    let mut shapes = vec![
        shell(&[(-0.4, -0.05, 0.6, 0.62), (0.9, 0.05, 0.58, 0.6)], |_| OWN),
        // A chin, cheeks, a brow and the round of the skull.
        shell(
            &[(0.55, 0.42, 0.72, 0.6), (1.05, 0.2, 1.12, 0.98), (1.95, 0.05, 1.3, 1.2), (2.75, -0.02, 1.32, 1.18), (3.3, -0.1, 0.95, 0.85)],
            |_| OWN,
        ),
        lump(vec3(1.4, 0.0, 1.72), vec3(0.36, 0.34, 0.5), OWN),
    ];
    for side in [-0.52, 0.52] {
        shapes.push(lump(vec3(1.26, side, 2.12), vec3(0.2, 0.3, 0.36), DARK));
        shapes.push(lump(vec3(0.0, side * 2.4, 1.85), vec3(0.4, 0.22, 0.6), OWN));
    }
    shapes
}

/// Hair by its place in `HAIRS`, all of it or what shows under a hat.
fn hair(style: usize, under: bool) -> Vec<Shape> {
    // Behind and over the ears, all but the face.
    let back = |low: f32, fat: f32| {
        shell(&[(low, -0.55, 0.72 * fat, 1.0 * fat), (1.9, -0.42, 1.06 * fat, 1.24 * fat), (2.6, -0.28, 1.25 * fat, 1.26 * fat)], |_| OWN)
    };
    let crown = || shell(&[(2.35, -0.16, 1.42, 1.3), (3.1, -0.18, 1.32, 1.2), (3.6, -0.25, 0.8, 0.75)], |_| OWN);
    let mut shapes = Vec::new();
    match style {
        // Up at the front.
        0 => {
            shapes.push(back(1.0, if under { 0.97 } else { 1.0 }));
            if !under {
                shapes.push(shell(&[(2.5, -0.05, 1.38, 1.26), (3.35, 0.05, 1.42, 1.2), (3.85, 0.25, 0.95, 0.85)], |_| OWN));
            }
        }
        1 => {
            shapes.push(back(1.15, 0.97));
            if !under {
                shapes.push(shell(&[(2.45, -0.1, 1.36, 1.24), (3.1, -0.12, 1.24, 1.12), (3.5, -0.18, 0.74, 0.68)], |_| OWN));
            }
        }
        // Tied high, or low where a hat is over it.
        2 => {
            shapes.push(back(0.95, if under { 0.97 } else { 1.02 }));
            if under {
                shapes.push(lump(vec3(-1.5, 0.0, 1.35), vec3(0.5, 0.7, 0.55), TRIM));
                shapes.push(shell(&[(-1.5, -2.0, 0.2, 0.22), (-0.3, -2.12, 0.46, 0.5), (0.8, -2.0, 0.46, 0.5), (1.5, -1.8, 0.32, 0.34)], |_| OWN));
            } else {
                shapes.push(crown());
                shapes.push(lump(vec3(-1.62, 0.0, 3.0), vec3(0.55, 0.75, 0.6), TRIM));
                shapes.push(shell(
                    &[(-0.6, -2.45, 0.2, 0.22), (0.8, -2.62, 0.5, 0.52), (2.4, -2.45, 0.52, 0.56), (3.3, -2.05, 0.38, 0.4)],
                    |_| OWN,
                ));
            }
        }
        3 => {
            shapes.push(back(0.9, 1.0));
            // Round heads of it, wide of the ears and over the brow.
            let balls: &[(f32, f32, f32, f32)] = &[
                (-1.0, 1.25, 1.5, 0.85), (-1.0, -1.25, 1.5, 0.85), (-1.7, 0.0, 1.6, 0.95), (-0.35, 1.5, 2.5, 0.85), (-0.35, -1.5, 2.5, 0.85), (-1.6, 0.0, 2.9, 1.1),
                (0.75, 0.62, 3.15, 0.85), (0.75, -0.62, 3.15, 0.85), (-0.5, 0.85, 3.45, 1.05), (-0.5, -0.85, 3.45, 1.05), (0.1, 0.0, 3.6, 1.0),
            ];
            for &(x, y, z, wide) in balls.iter().take(if under { 3 } else { balls.len() }) {
                shapes.push(ball(vec3(x, y, z), wide));
            }
        }
        _ => {
            // Down to the chin at the sides.
            shapes.push(shell(&[(0.1, -0.62, 0.9, 1.32), (0.6, -0.5, 1.12, 1.5), (1.9, -0.4, 1.16, 1.42), (2.6, -0.28, 1.25, 1.3)], |_| OWN));
            if !under {
                shapes.push(crown());
                shapes.push(shell(&[(2.55, 0.62, 0.86, 1.1), (3.1, 0.4, 0.95, 1.1)], |_| OWN));
            }
        }
    }
    shapes
}

/// A hat by its place in `HATS`, none of them left out.
fn hat(kind: usize) -> Vec<Shape> {
    match kind {
        0 => vec![shell(&[(2.4, -0.06, 1.48, 1.38), (2.85, -0.06, 1.48, 1.38)], |_| OWN)],
        1 => vec![
            shell(&[(2.4, -0.04, 1.44, 1.34), (3.05, -0.05, 1.4, 1.3), (3.65, -0.12, 0.85, 0.8)], |_| OWN),
            // Its peak is behind.
            moved(shell(&[(0.0, -1.75, 0.95, 0.95), (0.2, -1.7, 0.95, 0.95)], |_| OWN), |at| vec3(at.x, at.y, at.z + 2.45 + (at.x + 1.2) * 0.25)),
        ],
        2 => vec![
            shell(&[(2.2, -0.05, 1.5, 1.4), (2.75, -0.05, 1.52, 1.42)], |_| DARKER),
            shell(&[(2.7, -0.05, 1.42, 1.32), (3.4, -0.15, 1.25, 1.15), (3.95, -0.3, 0.6, 0.55)], |_| OWN),
            moved(shell(&[(-0.4, 0.0, 0.25, 0.25), (0.0, 0.0, 0.5, 0.5), (0.4, 0.0, 0.25, 0.25)], |_| DARKER), |at| at + vec3(-0.35, 0.0, 4.35)),
        ],
        3 => {
            let mut shapes = Vec::new();
            for side in [-1.0, 1.0] {
                // A cup on each ear.
                shapes.push(moved(shell(&[(-0.75, 0.0, 0.42, 0.24), (-0.35, 0.0, 0.72, 0.36), (0.35, 0.0, 0.72, 0.36), (0.75, 0.0, 0.42, 0.24)], |_| OWN), |at| {
                    at + vec3(0.0, side * 1.52, 1.9)
                }));
                shapes.push(lump(vec3(0.0, side * 1.92, 1.9), vec3(0.6, 0.14, 0.7), DARKER));
                shapes.push(lump(vec3(-0.1, side * 1.5, 3.0), vec3(0.36, 0.26, 1.4), DARKER));
                shapes.push(lump(vec3(-0.1, side * 1.05, 3.92), vec3(0.36, 0.95, 0.3), DARKER));
            }
            shapes.push(lump(vec3(-0.1, 0.0, 4.12), vec3(0.4, 1.7, 0.3), DARKER));
            shapes
        }
        _ => {
            // A skater's, low behind, with a line round it and slots.
            let mut shapes = vec![
                shell(&[(1.75, -0.7, 0.9, 1.45), (2.4, -0.1, 1.6, 1.52), (3.2, -0.12, 1.5, 1.42), (3.95, -0.2, 0.9, 0.84)], |_| OWN),
                shell(&[(2.28, -0.08, 1.64, 1.56), (2.5, -0.08, 1.66, 1.58)], |_| DARKER),
            ];
            for y in [-0.55, 0.0, 0.55] {
                shapes.push(lump(vec3(0.72, y, 3.72), vec3(0.8, 0.22, 0.3), DARK));
            }
            for side in [-1.0, 1.0] {
                shapes.push(lump(vec3(0.1, side * 1.24, 1.4), vec3(0.24, 0.14, 1.9), DARK));
            }
            shapes
        }
    }
}

/// A limb that hangs from its joint, `long` to the next, with slices by the share of it
/// they are at.
fn limb(long: f32, slices: &[Slice]) -> Vec<Shape> {
    vec![shell(&along(long, slices), |_| OWN)]
}

fn along(long: f32, slices: &[Slice]) -> Vec<Slice> {
    slices.iter().rev().map(|&(share, ahead, deep, wide)| (-share * long, ahead, deep, wide)).collect()
}

/// Cloth on a limb down to `end` of it: a little wider than what is in it, and open there.
fn cloth(long: f32, slices: &[Slice], end: f32) -> Vec<Shape> {
    let within = |share: f32| {
        let k = (1..slices.len()).find(|&k| slices[k].0 >= share).unwrap_or(slices.len() - 1);
        let (a, b) = (slices[k - 1], slices[k]);
        let t = ((share - a.0) / (b.0 - a.0)).clamp(0.0, 1.0);
        let mix = |a: f32, b: f32| a + (b - a) * t;
        (-share * long, mix(a.1, b.1), mix(a.2, b.2) + 0.16, mix(a.3, b.3) + 0.16)
    };
    let mut worn: Vec<Slice> = vec![within(end)];
    worn.extend(slices.iter().rev().filter(|slice| slice.0 < end - 0.05).map(|slice| within(slice.0)));
    vec![shell(&worn, |_| OWN)]
}

/// Cloth that hangs wider than a limb is, most at its end.
fn loose(slices: [Slice; 5], by: f32) -> [Slice; 5] {
    slices.map(|(share, ahead, deep, wide)| (share, ahead, deep + by + by * 1.2 * share.max(0.0), wide + by + by * 1.2 * share.max(0.0)))
}

const UPPER: [Slice; 5] = [(-0.17, 0.0, 0.42, 0.36), (0.06, 0.0, 0.76, 0.6), (0.4, 0.02, 0.68, 0.58), (0.85, 0.0, 0.54, 0.5), (1.1, 0.0, 0.4, 0.38)];
const FORE: [Slice; 5] = [(-0.14, 0.0, 0.4, 0.38), (0.0, 0.0, 0.54, 0.5), (0.3, 0.05, 0.58, 0.51), (0.95, 0.0, 0.43, 0.38), (1.02, 0.0, 0.36, 0.32)];
const UP: [Slice; 5] = [(-0.12, 0.0, 0.7, 0.6), (0.08, 0.0, 1.06, 0.88), (0.45, 0.08, 0.96, 0.82), (0.92, 0.05, 0.74, 0.68), (1.1, 0.0, 0.5, 0.5)];
const DOWN: [Slice; 5] = [(-0.1, 0.05, 0.5, 0.48), (0.03, 0.06, 0.78, 0.7), (0.3, -0.12, 0.84, 0.72), (0.85, 0.0, 0.52, 0.48), (1.0, 0.0, 0.5, 0.46)];

/// Rolls of down round an arm.
fn puffed(long: f32, count: usize, wide: f32) -> Vec<Shape> {
    let far = long / count as f32;
    let roll = |k: usize| {
        let z = -far * (k as f32 + 0.5);
        shell(&[(z - far * 0.56, 0.0, wide * 0.72, wide * 0.68), (z, 0.0, wide, wide * 0.94), (z + far * 0.56, 0.0, wide * 0.72, wide * 0.68)], |_| OWN)
    };
    (0..count).map(roll).collect()
}

fn thigh(legs: usize) -> Vec<Shape> {
    let mut shapes = limb(THIGH, &if legs == TIGHTS { UP } else { loose(UP, 0.1) });
    // Pockets, and stripes, on both sides, since one shape is both legs.
    for side in [-1.0, 1.0] {
        match legs {
            CARGOS => {
                shapes.push(lump(vec3(0.08, side * 1.02, -2.1), vec3(1.15, 0.34, 1.5), OWN));
                shapes.push(lump(vec3(0.08, side * 1.06, -1.5), vec3(1.25, 0.36, 0.42), DARKER));
            }
            TRACK => shapes.push(lump(vec3(0.05, side * 0.94, -1.75), vec3(0.42, 0.24, 3.3), TRIM)),
            _ => {}
        }
    }
    shapes
}

fn shin(legs: usize) -> Vec<Shape> {
    match legs {
        TIGHTS => limb(SHIN, &DOWN),
        SHORTS => cloth(SHIN, &DOWN, 0.22),
        _ => {
            let mut shapes = limb(SHIN, &loose(DOWN, 0.1));
            if legs == TRACK {
                for side in [-1.0, 1.0] {
                    shapes.push(lump(vec3(-0.05, side * 0.76, -1.6), vec3(0.4, 0.24, 2.9), TRIM));
                }
            }
            shapes
        }
    }
}

fn hand() -> Vec<Shape> {
    // Half closed, its thumb ahead.
    let palm = shell(&[(-1.3, 0.12, 0.42, 0.24), (-0.8, 0.05, 0.56, 0.32), (-0.1, 0.0, 0.4, 0.3), (0.2, 0.0, 0.34, 0.3)], |_| OWN);
    vec![palm, lump(vec3(0.55, 0.0, -0.45), vec3(0.4, 0.3, 0.62), OWN)]
}

fn shoe() -> Vec<Shape> {
    // From the ankle: the sole is flat, under heel and ball, and the toe turns up a little.
    let low = -BALL.1;
    let outline = |z: f32, less: f32, up: f32| -> Vec<Vec3> {
        [(2.35, 0.42, 0.22), (1.55, 0.78, 0.0), (0.2, 0.62, 0.0), (-0.75, 0.58, 0.0), (-1.05, 0.3, 0.05)]
            .into_iter()
            .map(|(x, y, lift)| vec3(x - if x > 0.0 { less } else { -less }, y - less * 0.6, z + lift * up))
            .collect()
    };
    let round = |half: Vec<Vec3>| -> Vec<Vec3> {
        let other: Vec<Vec3> = half.iter().rev().map(|at| vec3(at.x, -at.y, at.z)).collect();
        half.into_iter().chain(other).collect()
    };
    let sole = rings("", vec3(0.5, 0.0, low), &[round(outline(low, 0.06, 1.0)), round(outline(low + 0.34, 0.0, 1.0))], vec3(0.5, 0.0, low + 0.34), |_, _| (TRIM, 0));
    // The upper goes in and up to the ankle.
    let upper = |z: f32, front: f32, back: f32, wide: f32| -> Vec<Vec3> {
        round(vec![vec3(front, wide * 0.55, z), vec3(front * 0.6 + back * 0.4, wide, z), vec3(front * 0.35 + back * 0.65, wide, z), vec3(back * 0.9, wide * 0.8, z), vec3(back, wide * 0.4, z)])
    };
    let body = rings(
        "",
        vec3(0.5, 0.0, low + 0.3),
        &[round(outline(low + 0.3, 0.12, 1.0)), upper(low + 0.72, 1.75, -0.95, 0.6), upper(0.2, 0.62, -0.78, 0.52)],
        vec3(-0.1, 0.0, 0.25),
        |_, _| (OWN, 0),
    );
    vec![sole, body]
}

fn all() -> Vec<Shape> {
    let mut all = Vec::new();
    let shapes = |piece: Piece| 0..piece.kinds().0;
    each(&mut all, Piece::Head, 0, &SKIN, head());
    each(&mut all, Piece::BareUpper, 0, &SKIN, limb(UPPER_ARM, &UPPER));
    each(&mut all, Piece::BareFore, 0, &SKIN, limb(FOREARM, &FORE));
    each(&mut all, Piece::Hand, 0, &SKIN, hand());
    each(&mut all, Piece::BareShin, 0, &SKIN, limb(SHIN, &DOWN));
    for style in shapes(Piece::Hair) {
        each(&mut all, Piece::Hair, style, &DYE, hair(style, false));
        each(&mut all, Piece::HairUnder, style, &DYE, hair(style, true));
    }
    for kind in shapes(Piece::Hat) {
        each(&mut all, Piece::Hat, kind, &CLOTH, hat(kind));
    }
    for top in shapes(Piece::Chest) {
        each(&mut all, Piece::Chest, top, &CLOTH, chest(top));
    }
    each(&mut all, Piece::Sleeve, 0, &CLOTH, cloth(UPPER_ARM, &UPPER, 0.68));
    each(&mut all, Piece::Sleeve, 1, &CLOTH, limb(UPPER_ARM, &UPPER.map(|(share, ahead, deep, wide)| (share, ahead, deep + 0.03, wide + 0.03))));
    each(&mut all, Piece::Sleeve, 2, &CLOTH, puffed(UPPER_ARM, 3, 1.02));
    each(&mut all, Piece::Forearm, 0, &CLOTH, limb(FOREARM, &FORE.map(|(share, ahead, deep, wide)| (share, ahead, deep + 0.03, wide + 0.03))));
    each(&mut all, Piece::Forearm, 1, &CLOTH, puffed(FOREARM, 3, 0.86));
    each(&mut all, Piece::Cuff, 0, &CLOTH, vec![shell(&[(-0.05, 0.0, 0.46, 0.44), (0.4, 0.0, 0.48, 0.46)], |_| OWN)]);
    each(&mut all, Piece::Hips, 0, &CLOTH, hips());
    for legs in shapes(Piece::Thigh) {
        each(&mut all, Piece::Thigh, legs, &CLOTH, thigh(legs));
        each(&mut all, Piece::Shin, legs, &CLOTH, shin(legs));
    }
    each(&mut all, Piece::Shoe, 0, &CLOTH, shoe());
    // The ghost is all of one color, whatever the keys say.
    let ghost: Vec<Paint> = [OWN, DARKER, TRIM, DARK].into_iter().map(|key| (key, GHOST.0, GHOST.1, GHOST.2)).collect();
    for (name, shapes) in [
        ("ghost_chest", chest(VEST)), ("ghost_hips", hips()), ("ghost_head", head()), ("ghost_upper", limb(UPPER_ARM, &UPPER)),
        ("ghost_fore", limb(FOREARM, &FORE)), ("ghost_hand", hand()), ("ghost_thigh", thigh(TIGHTS)), ("ghost_shin", shin(TIGHTS)), ("ghost_shoe", shoe()),
    ] {
        all.push(part(name, &ghost, &shapes));
    }
    all
}

/// The mesh file.
pub fn text() -> String {
    let head = "# The runners' bodies, a part for each bone, each a solid of a scene. Written\n\
                # by `cargo run -q --example shapes` from src/people.rs: change that.\n";
    written(head, all())
}
