//! The ledges the game found, drawn where they are: what a runner can hold, and
//! what for. It is the town's own list, so what is not marked is not a ledge.

use engine::prelude::*;

use crate::ledge::Ledge;
use crate::town::Town;

/// How far from the runner ledges are marked, in units.
const REACH: f32 = 260.0;

const CLIMB: Color = Color::hex(0x4d_e0_6a);
const HANG: Color = Color::hex(0x4a_b8_ff);
const LOW: Color = Color::hex(0xff_c8_3a);
const HELD: Color = Color::hex(0xff_ff_ff);

/// To hang from and climb over, to hang from alone, or too low to hang from.
fn color(ledge: &Ledge) -> Color {
    match (ledge.hang, ledge.stand) {
        (true, true) => CLIMB,
        (true, false) => HANG,
        _ => LOW,
    }
}

pub fn draw(d: &mut DrawList, town: &Town, from: Vec3, held: Option<u32>) {
    for id in town.ledges.near(from.ground(), REACH) {
        let ledge = town.ledges.get(id).expect("near gives ledges");
        let color = if held == Some(id) { HELD } else { color(ledge) };
        let way = ledge.b - ledge.a;
        let level = way.ground();
        let slope = trig::atan2(way.z, level.length());
        let turn = Turn3::about_z(level.angle()) * Turn3::about(vec3(0.0, 1.0, 0.0), -slope);
        let middle = (ledge.a + ledge.b) * 0.5 + (ledge.out * 0.2).at_height(0.2);
        d.block(middle, vec3(ledge.length, 0.8, 0.8), color)
            .orient(turn)
            .no_shadow()
            .shine(1.0)
            .tag("ledge", id);
    }
}

/// What the colors mean.
pub fn key(d: &mut DrawList) {
    d.rect(Rect::new(4.0, 4.0, 142.0, 53.0), Color::rgba(24, 26, 36, 170)).tag("hud", 0);
    for (row, (color, said)) in
        [(CLIMB, "HANG AND CLIMB"), (HANG, "HANG ONLY"), (LOW, "LOW, CLIMB OVER")].into_iter().enumerate()
    {
        let y = 20.0 + 12.0 * row as f32;
        d.rect(Rect::new(8.0, y + 2.0, 12.0, 4.0), color).tag("hud", 0);
        d.text(vec2(24.0, y), said, color).tag("hud", 0);
    }
}
