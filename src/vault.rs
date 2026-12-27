//! Over what is low, at a run: a wall, a rail, a bench or a box, with a hand on it
//! and none of the speed lost.
//!
//! A press of jump near something low is a jump where the jump clears it, and a
//! vault where it would run into it, so a press is never a stumble. What is low
//! enough is gone over with no press too, unless the ground behind it is far down.
//! What is too deep to go over whole is gone up on, still running.

use engine::prelude::*;

use crate::runner::{Did, Mode, Moves, Place, RUNNER, Runner, Want, rise};

/// What a vault is asked for by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum By {
    /// A press of jump on the ground.
    Press,
    /// Nothing but the run at it.
    Itself,
    /// Coming at it through the air, where hands would have caught it.
    Air,
}

/// How far ahead a run looks for something low, in steps.
const AHEAD: f32 = 5.0;
/// How far off something low a press still means it, in units.
const NEAR: f32 = 16.0;
/// How far on from where something round begins its top is looked for.
const ROUND: f32 = 4.6;

/// Where one on a vault is after `gone` units of it, `edge` of them to the edge,
/// which is `top` high.
fn height(from: f32, edge: f32, top: f32, gone: f32) -> f32 {
    // As the body comes to the edge its legs are up, and over it so are the feet.
    let (near, over) = ((edge - RUNNER.body.radius - 0.4).max(0.01), edge + 1.0);
    let legs = (top - RUNNER.body.lift + 0.1).max(from);
    if gone < near {
        from + (legs - from) * (gone / near)
    } else {
        legs + (top - legs) * ((gone - near) / (over - near)).min(1.0)
    }
}

impl Runner {
    /// Starts over the nearest low thing in the way of `going`, if there is one.
    pub(crate) fn vault(
        &mut self, place: Place<'_>, moves: &Moves, want: Want, going: Vec2, by: By, did: &mut Vec<Did>,
    ) -> bool {
        let speed = going.length();
        let high = if by == By::Itself { moves.vault_self } else { moves.vault_height };
        if speed < moves.vault_speed || high <= RUNNER.body.lift || want.drop {
            return false;
        }
        let way = going * (1.0 / speed);
        if want.go.dot(way) < 0.7 {
            return false;
        }
        // Whether something `edge` ahead and `over` the feet is meant. The body is at
        // it before its middle is.
        let meant = |edge: f32, facing: f32, over: f32| {
            let steps = (edge - RUNNER.body.radius / facing).max(0.0) / (speed * DT);
            match by {
                By::Itself => steps <= AHEAD,
                // Before hands would have it, which would stop them.
                By::Air => steps <= AHEAD || edge <= moves.catch_out / facing + 1.0,
                By::Press => {
                    let time = steps * DT;
                    let up = rise(moves.jump_height, moves.gravity) * time - 0.5 * moves.gravity * time * time;
                    up + RUNNER.body.lift < over + 1.0
                }
            }
        };
        let mut best: Option<(f32, f32)> = None;
        for id in place.ledges.near(self.pos.ground(), NEAR) {
            let ledge = place.ledges.get(id).expect("near gives ledges");
            let facing = -way.dot(ledge.out);
            if facing < moves.catch_facing {
                continue;
            }
            // Where the way there meets the edge.
            let edge = (self.pos.ground() - ledge.a.ground()).dot(ledge.out) / facing;
            let along = (self.pos.ground() + way * edge - ledge.a.ground()).dot(ledge.along());
            let level = (ledge.b - ledge.a).ground().length();
            if edge < 0.0 || edge > NEAR || along < -1.0 || along > level + 1.0 {
                continue;
            }
            let top = ledge.at((along / level).clamp(0.0, 1.0) * ledge.length).z;
            let over = top - self.pos.z;
            if over <= RUNNER.body.lift || over > high || best.is_some_and(|(least, _)| edge >= least) {
                continue;
            }
            if meant(edge, facing, over) && !(by != By::Air && self.walks_up(place, way, edge + 0.3, facing, top)) {
                best = Some((edge, top));
            }
        }
        // What is round has no edge for a hand, a log say, and is as low. From the air
        // there is nothing on it to catch.
        let round = || {
            if by == By::Air {
                return None;
            }
            self.round(place, moves, way, high)
                .filter(|(edge, facing, top)| meant(*edge, *facing, top - self.pos.z) && !self.walks_up(place, way, edge + ROUND, *facing, *top))
        };
        let Some((edge, top)) = best.or_else(|| round().map(|(edge, _, top)| (edge, top))) else {
            return false;
        };
        let ends = [self.over(place, moves, way, edge, top, by), self.onto(place, way, edge, top)];
        for end in ends.into_iter().flatten() {
            let from = self.pos;
            let steps = (end / (speed * DT)).ceil() as u32;
            let free = (1..=steps).all(|step| {
                let gone = (speed * DT * step as f32).min(end);
                let at = (from.ground() + way * gone).at_height(height(from.z, edge, top, gone));
                place.solids.fits(&RUNNER.body, at)
            });
            if free {
                self.mode = Mode::Vault { from, way, speed, edge, top, end, step: 0 };
                self.vel = (way * speed).at_height(0.0);
                self.wall = None;
                self.jump_kept = 0;
                did.push(Did::Vaulted);
                return true;
            }
        }
        false
    }

    /// Whether feet get to `top`, no more than `far` ahead, by themselves: nowhere on the way there is
    /// more than a step up as near as the body is wide. So stairs are run up, and not vaulted two
    /// at a time.
    fn walks_up(&self, place: Place<'_>, way: Vec2, far: f32, facing: f32, top: f32) -> bool {
        const EACH: f32 = 0.4;
        let high = |gone: f32| {
            let at = (self.pos.ground() + way * gone).at_height(top + 0.1);
            place.solids.floor(at, top + 0.1 - self.pos.z + RUNNER.body.lift).map(|hit| hit.at.z)
        };
        let wide = (RUNNER.body.radius / facing / EACH).ceil() as usize;
        let mut were = vec![self.pos.z];
        let mut gap = 0;
        let free = (1..=(far / EACH).ceil() as usize).all(|step| {
            // Feet go over a gap that is less than the body's half.
            let z = high((step as f32 * EACH).min(far));
            gap = if z.is_some() { 0 } else { gap + 1 };
            let z = z.unwrap_or(were[step - 1]);
            let free = gap as f32 * EACH < RUNNER.body.radius && z - were[step.saturating_sub(wide)] <= RUNNER.body.lift;
            were.push(z);
            free
        });
        // And does get up there: past the end or the corner of a box the way is level, and the box still in it.
        free && were.iter().any(|z| *z >= top - RUNNER.body.lift)
    }

    /// Something low and round ahead: how far it is, how squarely the way is at it, and
    /// how high its top.
    fn round(&self, place: Place<'_>, moves: &Moves, way: Vec2, high: f32) -> Option<(f32, f32, f32)> {
        let ray = |up: f32, far: f32| {
            let from = self.pos + vec3(0.0, 0.0, up);
            place.solids.ray(from, from + (way * far).at_height(0.0))
        };
        let hit = [3.6, 4.8, 6.4].into_iter().filter_map(|up| ray(up, NEAR)).reduce(|a, b| if b.share < a.share { b } else { a })?;
        let facing = -way.dot(hit.normal.ground().normalized());
        let edge = hit.share * NEAR;
        // Nothing higher stands there or just behind.
        if facing < moves.catch_facing || ray(high + 0.3, edge + 3.0).is_some() {
            return None;
        }
        let mut top = f32::NEG_INFINITY;
        for step in 0..12 {
            let at = (self.pos.ground() + way * (edge + 0.2 + (ROUND - 0.2) / 11.0 * step as f32)).at_height(self.pos.z + high + 0.2);
            if let Some(hit) = place.solids.ray(at, at - vec3(0.0, 0.0, high)) {
                top = top.max(hit.at.z);
            }
        }
        (top - self.pos.z > RUNNER.body.lift).then_some((edge, facing, top))
    }

    /// How far it is to the far side of something low, or none where it is too deep
    /// or, for one who did not ask, where the ground is too far down behind it.
    fn over(&self, place: Place<'_>, moves: &Moves, way: Vec2, edge: f32, top: f32, by: By) -> Option<f32> {
        let mut far = edge + 0.4;
        loop {
            let at = (self.pos.ground() + way * far).at_height(top + 1.5);
            if place.solids.floor(at, 3.0).is_none() {
                break;
            }
            far += 0.5;
            if far - edge > moves.vault_deep {
                return None;
            }
        }
        let end = far + RUNNER.body.radius + 0.4;
        if by != By::Press {
            let at = (self.pos.ground() + way * (end + 2.0)).at_height(top + 1.0);
            place.solids.floor(at, moves.vault_drop + 1.0)?;
        }
        Some(end)
    }

    /// How far it is to where one stands on top of it.
    fn onto(&self, place: Place<'_>, way: Vec2, edge: f32, top: f32) -> Option<f32> {
        let end = edge + RUNNER.body.radius + 0.6;
        let at = (self.pos.ground() + way * end).at_height(top + 1.5);
        // More than a rail: a rail is gone over, or not at all.
        let on = (self.pos.ground() + way * (end + 4.0)).at_height(top + 1.5);
        place.solids.floor(at, 3.0).and(place.solids.floor(on, 3.0)).map(|_| end)
    }

    pub(crate) fn on_vault(&mut self, place: Place<'_>, moves: &Moves, did: &mut Vec<Did>) {
        let Mode::Vault { from, way, speed, edge, top, end, step } = self.mode else {
            return;
        };
        let step = step + 1;
        let gone = (speed * DT * step as f32).min(end);
        let at = (from.ground() + way * gone).at_height(height(from.z, edge, top, gone));
        // What goes up at once is shown over a few steps.
        self.sunk = (self.sunk + (at.z - self.pos.z - 1.4).max(0.0)).clamp(0.0, moves.vault_height);
        self.pos = at;
        self.face(way, 0.3);
        self.vel = (way * speed).at_height(0.0);
        self.mode = Mode::Vault { from, way, speed, edge, top, end, step };
        if self.jump_kept > 0 {
            if gone >= edge - 1.0 {
                // Off the top of it.
                self.leave_vault(moves);
                self.jump_kept = 0;
                self.off_ground = moves.jump_late + 1;
                self.vel.z = rise(moves.jump_height, moves.gravity);
                did.push(Did::Jumped);
                return;
            }
            // A press for what is already on its way is no second one.
            self.jump_kept = 0;
        }
        if gone < end {
            return;
        }
        self.leave_vault(moves);
        if let Some(floor) = place.solids.floor(self.pos + vec3(0.0, 0.0, 1.6), 3.2)
            && place.solids.fits(&RUNNER.body, floor.at)
        {
            self.pos = floor.at;
            self.vel.z = 0.0;
            self.mode = Mode::Ground;
            self.off_ground = 0;
        }
    }

    fn leave_vault(&mut self, moves: &Moves) {
        self.mode = Mode::Air;
        self.vel.z = -moves.vault_down;
        // A press just after still finds the top of it under the feet.
        self.off_ground = 1;
    }
}
