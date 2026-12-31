//! People and animals off their feet: they hang from the hand, fly, tumble, float and come to rest like any other body.

use crate::{
    beasts::KINDS,
    land::Land,
    maths,
    meet::{Being, Flung, Meetings},
    things::Things,
    STEPS_PER_SECOND,
};
use rapier3d::prelude::*;

/// A sudden stop of this many metres a second bruises nobody, and this many more take all of a healthy body's strength.
/// So a fall from a low hand is safe, one from a tall tree breaks bones, and one from the clouds kills.
const SAFE: f32 = 8.0;
const DEADLY: f32 = 9.0;

/// Slower than this, in metres a second, whoever touches the ground can stop themselves.
const BRACE: f32 = 3.5;

/// Half the length of an animal's body in metres.
pub fn long(kg: f32) -> f32 {
    maths::pow(kg / 60.0, 1.0 / 3.0).clamp(0.25, 1.6) * 0.8
}

impl Things {
    /// Take hold of an animal. People do the same for people.
    pub(crate) fn hold_beast(land: &mut Land, id: u32) {
        if let Some(b) = land.beasts.all.iter().find(|b| b.id == id) {
            let half = long(b.kg);
            let at = [b.x, land.height(b.x, b.z) + half, b.z];
            land.meet.fling(Flung {
                held: true,
                god: true,
                ..Flung::new(Being::Beast(id), at, half)
            });
        }
    }

    /// Give everybody who is off their feet a body, and take it from those who are not.
    pub(crate) fn embody(&mut self, meet: &Meetings) {
        for i in (0..self.flying.len()).rev() {
            if meet.flung(self.flying[i].0).is_none() {
                let (_, body) = self.flying.remove(i);
                self.physics.remove_body(body);
            }
        }
        for f in &meet.flung {
            if self.flying.iter().any(|(who, _)| *who == f.who) {
                continue;
            }
            let round = f.half * 0.4;
            let [x, y, z] = f.at;
            let [u, v, w] = f.speed;
            let body = RigidBodyBuilder::dynamic().translation(Vector::new(x, y, z)).linvel(Vector::new(u, v, w));
            // A little spin, so a body that is knocked over tumbles.
            let body = body.angvel(Vector::new(w, 0.0, -u) * 0.5).angular_damping(1.5).linear_damping(0.05).ccd_enabled(true);
            let shape = ColliderBuilder::capsule_y(f.half - round, round).density(950.0).friction(0.9).restitution(0.15);
            let (body, _) = self.physics.insert(body, shape);
            self.flying.push((f.who, body));
        }
    }

    pub(crate) fn speeds(&self) -> Vec<Vector> {
        self.flying.iter().map(|(_, b)| self.physics.bodies[*b].linvel()).collect()
    }

    /// Water carries them, and a hand holds them by the scruff, upright.
    pub(crate) fn buoy(&mut self, land: &Land) {
        for (who, body) in &self.flying {
            let held = land.meet.flung(*who).is_some_and(|f| f.held);
            let b = &mut self.physics.bodies[*body];
            let at = b.translation();
            if held {
                let up = b.rotation() * Vector::Y;
                b.set_angvel(b.angvel() * 0.9 + up.cross(Vector::Y) * 0.9, true);
            } else if b.linvel().length() < BRACE && at.y - land.height(at.x, at.z) < half(*who, land) {
                // On the ground and not too fast: they dig in their heels instead of rolling down the hill.
                b.set_linvel(b.linvel() * 0.9, true);
                b.set_angvel(b.angvel() * 0.8, true);
            } else if at.y < water(land, at.x, at.z) {
                let v = b.linvel() * 0.93 + Vector::new(0.0, 0.35, 0.0);
                b.set_linvel(v, true);
            }
        }
    }

    /// Write down where everybody is after a step, and what they hit on the way.
    pub(crate) fn land_them(&mut self, before: &[Vector], land: &mut Land) {
        let pull = self.physics.gravity / STEPS_PER_SECOND as f32;
        for ((who, body), was) in self.flying.iter().zip(before) {
            let Some(f) = land.meet.flung.iter_mut().find(|f| f.who == *who) else { continue };
            let b = &self.physics.bodies[*body];
            let (at, turn, speed) = (b.translation(), b.rotation(), b.linvel());
            f.at = [at.x, at.y, at.z];
            f.turn = [turn.x, turn.y, turn.z, turn.w];
            f.speed = [speed.x, speed.y, speed.z];
            if f.held {
                f.still = 0;
                continue;
            }
            f.hurt += (((speed - was - pull).length() - SAFE) / DEADLY).max(0.0);
            f.still = if speed.length() < 0.9 { f.still + 1 } else { 0 };
        }
        self.settle_beasts(land);
    }

    /// Animals go on with their lives once they lie still. People see to people.
    fn settle_beasts(&mut self, land: &mut Land) {
        for i in (0..land.meet.flung.len()).rev() {
            let f = land.meet.flung[i].clone();
            let Being::Beast(id) = f.who else { continue };
            let Some(b) = land.beasts.all.iter_mut().find(|b| b.id == id) else {
                land.meet.flung.remove(i);
                continue;
            };
            (b.x, b.z) = (f.at[0], f.at[2]);
            // A light body falls softer: a hare walks away from what breaks an ox.
            let tough = maths::pow(60.0 / KINDS[b.kind as usize].kg, 0.3);
            if f.hurt > 0.8 * tough {
                land.beasts.kill(id);
            }
            if f.landed() || f.hurt > 0.8 * tough {
                land.meet.flung.remove(i);
            }
        }
        land.beasts.held = land.meet.flung.iter().filter_map(|f| if let Being::Beast(id) = f.who { Some(id) } else { None }).collect();
    }
}

/// How far above the ground the middle of a body is while it still touches it.
fn half(who: Being, land: &Land) -> f32 {
    land.meet.flung(who).map_or(0.0, |f| f.half + 0.15)
}

/// How high water stands at a spot, in metres. Below the ground where it is dry.
fn water(land: &Land, x: f32, z: f32) -> f32 {
    let (ground, pool) = (land.height(x, z), land.island.pool[crate::beasts::cell(x, z)] * crate::land::TALL);
    if ground < 0.0 {
        0.0
    } else {
        ground + pool
    }
}
