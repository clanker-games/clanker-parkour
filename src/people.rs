//! The four runners' bodies as shapes: a part for each bone, made by code. `cargo run
//! -q --example shapes` writes them to `assets/people.mesh`, and a test fails when the
//! file is not what [`text`] gives.
//!
//! Each part is in a frame of its own: x ahead, y to the right and z up, from the joint
//! it hangs by. [`crate::figure`] puts them on the joints of a pose. The four are told
//! apart from behind and far off by more than a shirt: by what is on their heads, their
//! sleeves and their legs.

use engine::prelude::*;

use crate::pose::{BALL, FOREARM, SHIN, SPINE, THIGH, UPPER_ARM};
use crate::shapes::{Paint, Shape, Skin, rings, written};

/// The names of a person's parts.
#[derive(Clone, Copy, Debug)]
pub struct Parts {
    pub chest: &'static str,
    pub hips: &'static str,
    pub head: &'static str,
    pub upper_arm: &'static str,
    pub forearm: &'static str,
    pub hand: &'static str,
    pub thigh: &'static str,
    pub shin: &'static str,
    pub shoe: &'static str,
}

/// The four, by seat.
pub const PEOPLE: [Parts; 4] = [
    Parts {
        chest: "chest_0", hips: "hips_0", head: "head_0", upper_arm: "upper_arm_0", forearm: "forearm_0", hand: "hand_0",
        thigh: "thigh_0", shin: "shin_0", shoe: "shoe_0",
    },
    Parts {
        chest: "chest_1", hips: "hips_1", head: "head_1", upper_arm: "upper_arm_1", forearm: "forearm_1", hand: "hand_1",
        thigh: "thigh_1", shin: "shin_1", shoe: "shoe_1",
    },
    Parts {
        chest: "chest_2", hips: "hips_2", head: "head_2", upper_arm: "upper_arm_2", forearm: "forearm_2", hand: "hand_2",
        thigh: "thigh_2", shin: "shin_2", shoe: "shoe_2",
    },
    Parts {
        chest: "chest_3", hips: "hips_3", head: "head_3", upper_arm: "upper_arm_3", forearm: "forearm_3", hand: "hand_3",
        thigh: "thigh_3", shin: "shin_3", shoe: "shoe_3",
    },
];

/// How long a sleeve or a leg of trousers is.
#[derive(Clone, Copy, PartialEq)]
enum Cut {
    None,
    Short,
    Long,
}

/// What is on a head.
#[derive(Clone, Copy, PartialEq)]
enum Top {
    /// Short hair with a band round it.
    Band,
    /// A cap worn backward.
    Cap,
    /// Hair tied high, its tail down behind.
    Tail,
    /// A knitted hat with a bobble.
    Hat,
}

struct Person {
    sleeve: Cut,
    leg: Cut,
    top: Top,
    /// A hood down on the back.
    hood: bool,
    /// How wide the shoulders are, 1 for most.
    wide: f32,
    paints: [Paint; 7],
}

// What the keys of a shape here stand for: skin, shirt, a trim of it, trousers, hair,
// what is on the head, and shoes.
const SKIN: char = '1';
const SHIRT: char = '2';
const TRIM: char = '4';
const LEGS: char = '5';
const HAIR: char = '6';
const TOP: char = '7';
const SHOE: char = '8';

fn people() -> [Person; 4] {
    [
        Person {
            sleeve: Cut::Short, leg: Cut::Long, top: Top::Band, hood: false, wide: 1.06,
            paints: [
                (SKIN, 'm', -6, -4), (SHIRT, 'O', 0, 1), (TRIM, 'V', 0, 0), (LEGS, 'c', 0, -5),
                (HAIR, 'p', 4, -8), (TOP, 'V', 0, 0), (SHOE, 'V', 0, 0),
            ],
        },
        Person {
            sleeve: Cut::Long, leg: Cut::Long, top: Top::Cap, hood: false, wide: 1.0,
            paints: [
                (SKIN, 'l', -5, -21), (SHIRT, 'B', 0, 6), (TRIM, 'V', 0, 0), (LEGS, 'S', -4, -14),
                (HAIR, 'b', 0, -8), (TOP, '3', 0, 0), (SHOE, 'O', 0, 0),
            ],
        },
        Person {
            sleeve: Cut::None, leg: Cut::Long, top: Top::Tail, hood: false, wide: 0.92,
            paints: [
                (SKIN, 'm', -4, 6), (SHIRT, 'L', 26, 8), (TRIM, 'L', 26, -6), (LEGS, 'b', 0, -3),
                (HAIR, 'W', -8, -4), (TOP, '3', 0, 0), (SHOE, '3', 0, 4),
            ],
        },
        Person {
            sleeve: Cut::Long, leg: Cut::Short, top: Top::Hat, hood: true, wide: 1.0,
            paints: [
                (SKIN, 'l', -5, -5), (SHIRT, 'B', 67, 7), (TRIM, 'B', 67, -9), (LEGS, 'I', 0, -6),
                (HAIR, 'b', 0, -8), (TOP, 'w', 0, 4), (SHOE, 'V', 0, 0),
            ],
        },
    ]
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

/// Shapes as one part.
fn part(name: &'static str, person: &Person, shapes: Vec<Shape>) -> Shape {
    let mut whole = Shape { name, corners: Vec::new(), faces: Vec::new(), paints: person.paints.to_vec() };
    for shape in shapes {
        let from = whole.corners.len();
        let tidy = |x: f32| (x * 100.0).round() / 100.0 + 0.0;
        whole.corners.extend(shape.corners.into_iter().map(|c| vec3(tidy(c.x), tidy(c.y), tidy(c.z))));
        whole.faces.extend(shape.faces.into_iter().map(|(at, skin)| (at.map(|k| k + from), skin)));
    }
    whole
}

/// From the foot of the neck down to over the hips.
fn chest(name: &'static str, person: &Person) -> Shape {
    let wide = person.wide;
    let low = -SPINE + 0.35;
    let bare = person.sleeve == Cut::None;
    let mut shapes = vec![shell(
        &[
            (low - 0.25, 0.0, 1.46, 1.86),
            (low + 0.3, 0.0, 1.42, 1.8),
            (-3.1, 0.05, 1.22, 1.6),
            (-1.9, 0.12, 1.42, 1.92 * wide),
            (-0.95, 0.05, 1.32, 2.06 * wide),
            (-0.35, -0.08, 1.0, if bare { 1.5 } else { 1.86 * wide }),
            (0.12, -0.1, 0.62, 0.72),
        ],
        // The hem and the collar are its trim.
        |band| if band <= 1 || band == 7 { TRIM } else { SHIRT },
    )];
    if person.hood {
        // A hood that lies on the back, and a pocket before.
        shapes.push(moved(
            shell(&[(-1.7, 0.0, 0.35, 0.7), (-1.0, 0.0, 0.62, 1.35), (0.0, 0.0, 0.72, 1.3), (0.45, 0.1, 0.4, 0.9)], |_| SHIRT),
            |at| at + vec3(-1.35, 0.0, 0.0),
        ));
        shapes.push(lump(vec3(1.18, 0.0, -3.0), vec3(0.5, 1.9, 1.1), TRIM));
    }
    if person.top == Top::Cap {
        // A stripe over the chest and round the back.
        shapes.push(shell(&[(-2.35, 0.1, 1.4, 1.86), (-1.75, 0.12, 1.5, 1.99)], |_| TRIM));
    }
    if person.top == Top::Band {
        // A small pack on the back.
        shapes.push(moved(
            shell(&[(-3.3, 0.0, 0.5, 0.85), (-2.9, 0.0, 0.72, 1.05), (-1.3, 0.0, 0.68, 1.0), (-0.9, 0.05, 0.4, 0.7)], |_| LEGS),
            |at| at + vec3(-1.6, 0.0, 0.0),
        ));
        shapes.push(lump(vec3(-2.35, 0.0, -2.4), vec3(0.25, 1.2, 0.7), TRIM));
    }
    part(name, person, shapes)
}

fn hips(name: &'static str, person: &Person) -> Shape {
    let slices = [(-1.15, 0.0, 0.85, 1.0), (-0.7, -0.05, 1.3, 1.78), (0.0, -0.08, 1.28, 1.72), (0.5, 0.0, 1.05, 1.4)];
    part(name, person, vec![shell(&slices, |_| LEGS)])
}

/// From the foot of the neck up.
fn head(name: &'static str, person: &Person) -> Shape {
    let mut shapes = vec![
        shell(&[(-0.4, -0.05, 0.6, 0.62), (0.9, 0.05, 0.58, 0.6)], |_| SKIN),
        // A chin, cheeks, a brow and the round of the skull.
        shell(
            &[(0.55, 0.42, 0.72, 0.6), (1.05, 0.2, 1.12, 0.98), (1.95, 0.05, 1.3, 1.2), (2.75, -0.02, 1.32, 1.18), (3.3, -0.1, 0.95, 0.85)],
            |_| SKIN,
        ),
        lump(vec3(1.4, 0.0, 1.72), vec3(0.36, 0.34, 0.5), SKIN),
    ];
    for side in [-0.52, 0.52] {
        shapes.push(lump(vec3(1.26, side, 2.12), vec3(0.2, 0.3, 0.36), HAIR));
        shapes.push(lump(vec3(0.0, side * 2.4, 1.85), vec3(0.4, 0.22, 0.6), SKIN));
    }
    // Hair behind and over the ears, all but the face.
    let back = |low: f32, fat: f32| {
        shell(&[(low, -0.55, 0.72 * fat, 1.0 * fat), (1.9, -0.42, 1.06 * fat, 1.24 * fat), (2.6, -0.28, 1.25 * fat, 1.26 * fat)], |_| HAIR)
    };
    match person.top {
        Top::Band => {
            shapes.push(back(1.0, 1.0));
            shapes.push(shell(&[(2.45, -0.04, 1.42, 1.32), (2.85, -0.04, 1.42, 1.32)], |_| TOP));
            // Short, and up at the front.
            shapes.push(shell(&[(2.8, -0.05, 1.38, 1.26), (3.35, 0.05, 1.42, 1.2), (3.85, 0.25, 0.95, 0.85)], |_| HAIR));
        }
        Top::Cap => {
            shapes.push(back(1.15, 0.98));
            shapes.push(shell(&[(2.4, -0.04, 1.44, 1.34), (3.05, -0.05, 1.4, 1.3), (3.65, -0.12, 0.85, 0.8)], |_| TOP));
            // Its peak is behind.
            shapes.push(moved(shell(&[(0.0, -1.75, 0.95, 0.95), (0.2, -1.7, 0.95, 0.95)], |_| TOP), |at| vec3(at.x, at.y, at.z + 2.45 + (at.x + 1.2) * 0.25)));
        }
        Top::Tail => {
            shapes.push(back(0.95, 1.02));
            shapes.push(shell(&[(2.35, -0.16, 1.42, 1.3), (3.1, -0.18, 1.32, 1.2), (3.6, -0.25, 0.8, 0.75)], |_| HAIR));
            shapes.push(lump(vec3(-1.62, 0.0, 3.0), vec3(0.55, 0.75, 0.6), TOP));
            shapes.push(shell(
                &[(-0.6, -2.45, 0.2, 0.22), (0.8, -2.62, 0.5, 0.52), (2.4, -2.45, 0.52, 0.56), (3.3, -2.05, 0.38, 0.4)],
                |_| HAIR,
            ));
        }
        Top::Hat => {
            shapes.push(back(1.1, 0.96));
            shapes.push(shell(&[(2.2, -0.05, 1.5, 1.4), (2.75, -0.05, 1.52, 1.42)], |_| TRIM));
            shapes.push(shell(&[(2.7, -0.05, 1.42, 1.32), (3.4, -0.15, 1.25, 1.15), (3.95, -0.3, 0.6, 0.55)], |_| TOP));
            shapes.push(moved(shell(&[(-0.4, 0.0, 0.25, 0.25), (0.0, 0.0, 0.5, 0.5), (0.4, 0.0, 0.25, 0.25)], |_| TRIM), |at| at + vec3(-0.35, 0.0, 4.35)));
        }
    }
    part(name, person, shapes)
}

/// A limb that hangs from its joint, `long` to the next, with slices by the share of it
/// they are at, and cloth on it down to `cloth` of it.
fn limb(name: &'static str, person: &Person, long: f32, slices: &[(f32, f32, f32, f32)], cloth: f32, keys: (char, char)) -> Shape {
    let at = |share: f32| -share * long;
    let mut bare: Vec<Slice> = slices.iter().rev().map(|&(share, ahead, deep, wide)| (at(share), ahead, deep, wide)).collect();
    if cloth >= 1.0 {
        return part(name, person, vec![shell(&bare, |_| keys.1)]);
    }
    let mut shapes = Vec::new();
    if cloth > 0.0 {
        // Cloth is a little wider than what is in it, and open at its end.
        let within = |share: f32| {
            let k = (1..slices.len()).find(|&k| slices[k].0 >= share).unwrap_or(slices.len() - 1);
            let (a, b) = (slices[k - 1], slices[k]);
            let t = ((share - a.0) / (b.0 - a.0)).clamp(0.0, 1.0);
            let mix = |a: f32, b: f32| a + (b - a) * t;
            (at(share), mix(a.1, b.1), mix(a.2, b.2) + 0.16, mix(a.3, b.3) + 0.16)
        };
        let mut worn: Vec<Slice> = vec![within(cloth)];
        worn.extend(slices.iter().rev().filter(|slice| slice.0 < cloth - 0.05).map(|slice| within(slice.0)));
        shapes.push(shell(&worn, |_| keys.1));
        // What is under it begins well inside.
        bare.retain(|slice| slice.0 < at(cloth * 0.4));
        let (_, ahead, deep, wide) = within(cloth * 0.4);
        bare.push((at(cloth * 0.4), ahead, deep - 0.25, wide - 0.25));
    }
    shapes.push(shell(&bare, |_| keys.0));
    part(name, person, shapes)
}

fn hand(name: &'static str, person: &Person) -> Shape {
    // Half closed, its thumb ahead.
    let palm = shell(&[(-1.3, 0.12, 0.42, 0.24), (-0.8, 0.05, 0.56, 0.32), (-0.1, 0.0, 0.4, 0.3), (0.2, 0.0, 0.34, 0.3)], |_| SKIN);
    let thumb = lump(vec3(0.55, 0.0, -0.45), vec3(0.4, 0.3, 0.62), SKIN);
    let mut shapes = vec![palm, thumb];
    if person.sleeve != Cut::Long {
        shapes.push(shell(&[(-0.05, 0.0, 0.46, 0.44), (0.4, 0.0, 0.48, 0.46)], |_| TRIM));
    }
    part(name, person, shapes)
}

fn shoe(name: &'static str, person: &Person) -> Shape {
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
    let sole = rings("", vec3(0.5, 0.0, low), &[round(outline(low, 0.06, 1.0)), round(outline(low + 0.34, 0.0, 1.0))], vec3(0.5, 0.0, low + 0.34), |_, _| (TOP, 0));
    // The upper goes in and up to the ankle.
    let upper = |z: f32, front: f32, back: f32, wide: f32| -> Vec<Vec3> {
        round(vec![vec3(front, wide * 0.55, z), vec3(front * 0.6 + back * 0.4, wide, z), vec3(front * 0.35 + back * 0.65, wide, z), vec3(back * 0.9, wide * 0.8, z), vec3(back, wide * 0.4, z)])
    };
    let body = rings(
        "",
        vec3(0.5, 0.0, low + 0.3),
        &[round(outline(low + 0.3, 0.12, 1.0)), upper(low + 0.72, 1.75, -0.95, 0.6), upper(0.2, 0.62, -0.78, 0.52)],
        vec3(-0.1, 0.0, 0.25),
        |_, _| (SHOE, 0),
    );
    let mut person_paints = person.paints;
    // A white sole, or a dark one under a white shoe.
    let white = person.paints[6].1 == 'V';
    person_paints[5] = (TOP, if white { 'c' } else { 'V' }, 0, 0);
    let mut whole = part(name, person, vec![sole, body]);
    whole.paints = person_paints.to_vec();
    whole
}

fn all() -> Vec<Shape> {
    let mut shapes = Vec::new();
    for (person, names) in people().iter().zip(PEOPLE) {
        let cloth = |cut: Cut, short: f32| match cut {
            Cut::None => 0.0,
            Cut::Short => short,
            Cut::Long => 1.0,
        };
        let upper_arm = [(-0.17, 0.0, 0.42, 0.36), (0.06, 0.0, 0.76, 0.6), (0.4, 0.02, 0.68, 0.58), (0.85, 0.0, 0.54, 0.5), (1.1, 0.0, 0.4, 0.38)];
        let forearm = [(-0.14, 0.0, 0.4, 0.38), (0.0, 0.0, 0.54, 0.5), (0.3, 0.05, 0.58, 0.51), (0.95, 0.0, 0.43, 0.38), (1.02, 0.0, 0.36, 0.32)];
        let thigh = [(-0.12, 0.0, 0.7, 0.6), (0.08, 0.0, 1.06, 0.88), (0.45, 0.08, 0.96, 0.82), (0.92, 0.05, 0.74, 0.68), (1.1, 0.0, 0.5, 0.5)];
        let shin = [(-0.1, 0.05, 0.5, 0.48), (0.03, 0.06, 0.78, 0.7), (0.3, -0.12, 0.84, 0.72), (0.85, 0.0, 0.52, 0.48), (1.0, 0.0, 0.5, 0.46)];
        let long = |slices: [(f32, f32, f32, f32); 5]| {
            // Cloth hangs wider than a leg does, most at its end.
            slices.map(|(share, ahead, deep, wide)| (share, ahead, deep + 0.1 + 0.12 * share.max(0.0), wide + 0.1 + 0.12 * share.max(0.0)))
        };
        shapes.push(chest(names.chest, person));
        shapes.push(hips(names.hips, person));
        shapes.push(head(names.head, person));
        shapes.push(limb(names.upper_arm, person, UPPER_ARM, &upper_arm, cloth(person.sleeve, 0.68), (SKIN, SHIRT)));
        shapes.push(limb(names.forearm, person, FOREARM, &forearm, if person.sleeve == Cut::Long { 1.0 } else { 0.0 }, (SKIN, SHIRT)));
        shapes.push(hand(names.hand, person));
        let loose = person.top != Top::Tail;
        shapes.push(limb(names.thigh, person, THIGH, &if loose { long(thigh) } else { thigh }, 1.0, (SKIN, LEGS)));
        let legs = if person.leg == Cut::Long { 1.0 } else { 0.22 };
        shapes.push(limb(names.shin, person, SHIN, &if loose && person.leg == Cut::Long { long(shin) } else { shin }, legs, (SKIN, LEGS)));
        shapes.push(shoe(names.shoe, person));
    }
    shapes
}

/// The mesh file.
pub fn text() -> String {
    let head = "# The runners' bodies, a part for each bone, each a solid of a scene. Written\n\
                # by `cargo run -q --example shapes` from src/people.rs: change that.\n";
    written(head, all())
}
