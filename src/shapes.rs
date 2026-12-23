//! The town's shapes that are no box, as code. `cargo run -q --example shapes`
//! writes them to `assets/town.mesh`, and a test fails when the file is not what
//! [`text`] gives. The town takes them from the assets, as it would any mesh.

use engine::prelude::*;

/// A round tower's sides, its radius and its height.
pub const TOWER: (usize, f32, f32) = (16, 24.0, 124.0);
/// The ring round a tower: its radius and how thick it is.
pub const RING: (f32, f32) = (25.6, 1.4);
/// A pitched roof, from its foot: length, width with the eaves, and rise.
pub const ROOF: (f32, f32, f32) = (76.0, 58.0, 18.0);
/// A water tank: its sides, radius and height, with a cone for a lid.
pub const TANK: (usize, f32, f32) = (12, 9.0, 16.0);

struct Shape {
    name: &'static str,
    corners: Vec<Vec3>,
    faces: Vec<([usize; 3], char)>,
}

/// An upright shape of `sides` sides, its top drawn up to a point `lid` over it.
fn round(name: &'static str, sides: usize, radius: f32, height: f32, lid: f32, keys: [char; 2]) -> Shape {
    let mut corners = vec![vec3(0.0, 0.0, 0.0), vec3(0.0, 0.0, height + lid)];
    for k in 0..sides {
        let at = Vec2::from_angle(std::f32::consts::TAU * (k as f32 + 0.5) / sides as f32) * radius;
        // To a hundredth, as the file has it.
        let at = vec2((at.x * 100.0).round() / 100.0, (at.y * 100.0).round() / 100.0);
        corners.extend([at.at_height(0.0), at.at_height(height)]);
    }
    let mut faces = Vec::new();
    for k in 0..sides {
        let (a, b) = (2 + 2 * k, 2 + 2 * ((k + 1) % sides));
        faces.extend([
            ([0, b, a], keys[0]),
            ([1, a + 1, b + 1], keys[1]),
            ([a, b, b + 1], keys[0]),
            ([a, b + 1, a + 1], keys[0]),
        ]);
    }
    Shape { name, corners, faces }
}

fn roof() -> Shape {
    let (x, y, z) = (ROOF.0 / 2.0, ROOF.1 / 2.0, ROOF.2);
    let corners = vec![
        vec3(-x, -y, 0.0), vec3(x, -y, 0.0), vec3(x, y, 0.0), vec3(-x, y, 0.0),
        vec3(-x, 0.0, z), vec3(x, 0.0, z),
    ];
    let faces = vec![
        ([0, 1, 2], 'r'), ([0, 2, 3], 'r'),
        ([0, 1, 5], 'r'), ([0, 5, 4], 'r'),
        ([3, 2, 5], 'r'), ([3, 5, 4], 'r'),
        ([0, 3, 4], 'm'), ([1, 2, 5], 'm'),
    ];
    Shape { name: "roof", corners, faces }
}

fn all() -> Vec<Shape> {
    vec![
        round("tower", TOWER.0, TOWER.1, TOWER.2, 0.0, ['m', 'h']),
        round("ring", TOWER.0, RING.0, RING.1, 0.0, ['h', 'h']),
        roof(),
        round("tank", TANK.0, TANK.1, TANK.2, 5.0, ['w', 'w']),
    ]
}

/// The mesh file.
pub fn text() -> String {
    let mut out = String::from(
        "# The town's shapes that are no box, each a solid of a scene. Written by\n\
         # `cargo run -q --example shapes` from src/shapes.rs: change that.\n",
    );
    for shape in all() {
        out += &format!("\nsolid {}\n", shape.name);
        for (index, at) in shape.corners.iter().enumerate() {
            out += &format!("corner c{index} {} {} {}\n", at.x, at.y, at.z);
        }
        for ([a, b, c], key) in shape.faces {
            out += &format!("triangle c{a} c{b} c{c} {key}\n");
        }
    }
    out
}
