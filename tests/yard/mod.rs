//! A yard of boxes to try a move in, and what a player holds to do it.
#![allow(dead_code)]

use engine::prelude::*;
use parkour::Tuning;
use parkour::geom::Solids;
use parkour::ledge::Ledges;
use parkour::runner::{Did, Mode, Moves, Place, RUNNER, Runner, Want};

pub const NORTH: Vec2 = vec2(0.0, -1.0);
pub const SOUTH: Vec2 = vec2(0.0, 1.0);
pub const EAST: Vec2 = vec2(1.0, 0.0);

pub struct Yard {
    pub solids: Solids,
    pub ledges: Ledges,
    pub moves: Moves,
}

impl Yard {
    /// Boxes on a wide ground, each its middle on the ground and its size.
    pub fn of(boxes: &[(Vec2, Vec3)]) -> Yard {
        let mut solids = Solids::new();
        solids.add_block(vec3(0.0, 0.0, -5.0), vec3(900.0, 900.0, 10.0), 0.0);
        for (at, size) in boxes {
            solids.add_block(at.at_height(size.z / 2.0), *size, 0.0);
        }
        Yard::with(solids)
    }

    pub fn with(mut solids: Solids) -> Yard {
        solids.finish();
        let ledges = Ledges::find(&solids, &RUNNER);
        Yard { solids, ledges, moves: Tuning::default().moves }
    }

    pub fn step(&self, runner: &mut Runner, want: Want) -> Vec<Did> {
        let mut did = Vec::new();
        let place = Place { solids: &self.solids, ledges: &self.ledges, wet: |at| at.x > 400.0 && at.z < parkour::areas::WATER - 2.0 };
        runner.step(place, &self.moves, want, &mut did);
        assert!(runner.pos.is_finite());
        did
    }

    /// Steps `count` times with the same thing held.
    pub fn hold(&self, runner: &mut Runner, want: Want, count: u32) -> Vec<Did> {
        (0..count).flat_map(|_| self.step(runner, want)).collect()
    }
}

pub fn go(way: Vec2) -> Want {
    Want { go: way, ..Want::default() }
}

pub fn jump(way: Vec2) -> Want {
    Want { go: way, jump: true, drop: false, sprint: false }
}

pub fn drop_with(way: Vec2) -> Want {
    Want { go: way, jump: false, drop: true, sprint: false }
}

pub fn stands(at: Vec3, way: Vec2) -> Runner {
    Runner::new(at, way.angle())
}

pub fn hangs(runner: &Runner) -> bool {
    matches!(runner.mode, Mode::Hang { .. })
}
