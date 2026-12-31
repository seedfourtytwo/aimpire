//! Harm: stones, falls and lightning. Bodies do not care who meant what.

use super::{
    body::far,
    life::How,
    signs::{refuge, Act},
    Body, Goal, People,
};
use crate::{
    land::Land,
    meet::{Being, Flung},
    STEPS_PER_SECOND,
};

/// How near a blow or the hand frightens somebody, in metres.
const NEAR: f32 = 7.0;
/// Below this trust, people run from the hand.
const WARY: f32 = -0.25;

impl People {
    /// Feel what hit whom since the last turn, and follow those who are off their feet.
    pub(super) fn harm(&mut self, step: u64, land: &mut Land) {
        let blows = std::mem::take(&mut land.meet.blows);
        for i in 0..self.bodies.len() {
            let (id, at) = (self.bodies[i].id, self.bodies[i].at);
            if self.bodies[i].strength <= 0.0 || land.meet.flung(Being::Person(id)).is_some() {
                continue;
            }
            let worst = blows.iter().filter(|b| far(b.at, at) < b.wide).max_by(|a, b| a.force.total_cmp(&b.force));
            if let Some(b) = worst {
                self.hurt(step, i, b.force, How::Struck, b.god);
                let half = 0.85;
                let mut off = Flung::new(Being::Person(id), [at[0], land.height(at[0], at[1]) + half, at[1]], half);
                // Knocked over, not carried off: a body takes over only part of the speed of what hit it.
                off.speed = [b.speed[0] * 0.4, (b.speed[1].abs() * 0.15).min(2.5), b.speed[2] * 0.4];
                off.god = b.god;
                land.meet.fling(off);
            } else if let Some(b) = blows.iter().find(|b| far(b.at, at) < NEAR) {
                self.scare(i, b.at, step);
            }
        }
        for f in land.meet.flung.clone() {
            let Being::Person(id) = f.who else { continue };
            let Some(i) = self.bodies.iter().position(|b| b.id == id) else {
                land.meet.end(f.who);
                continue;
            };
            let b = &mut self.bodies[i];
            b.at = [f.at[0], f.at[2]];
            b.goal = Goal::Think;
            b.swims = land.height(b.at[0], b.at[1]) < -0.1;
            if f.hurt > 0.0 {
                land.meet.flung.iter_mut().filter(|o| o.who == f.who).for_each(|o| o.hurt = 0.0);
                self.hurt(step, i, f.hurt, How::Fell, f.god);
            }
            if f.landed() || self.bodies[i].strength <= 0.0 {
                land.meet.end(f.who);
            }
        }
        // Whoever fears the god runs from its hand.
        if let Some(hand) = land.meet.flung.iter().find(|f| f.held).map(|f| [f.at[0], f.at[2]]) {
            for i in 0..self.bodies.len() {
                if self.bodies[i].trust < WARY && far(self.bodies[i].at, hand) < NEAR && land.meet.flung(Being::Person(self.bodies[i].id)).is_none() {
                    self.scare(i, hand, step);
                }
            }
        }
    }

    /// Run away from a spot for a few seconds.
    fn scare(&mut self, i: usize, from: [f32; 2], step: u64) {
        let at = self.bodies[i].at;
        self.bodies[i].goal = Goal::Flee {
            cell: refuge(from, at),
            until: step + 3 * STEPS_PER_SECOND,
        };
    }

    fn hurt(&mut self, step: u64, i: usize, force: f32, how: How, god: bool) {
        let b: &mut Body = &mut self.bodies[i];
        if force <= 0.0 || b.strength <= 0.0 {
            return;
        }
        b.strength = (b.strength - force).max(0.0);
        b.harmed = Some((how, god));
        let (id, at, dead) = (b.id, b.at, b.strength <= 0.0);
        if god && (dead || force > 0.1) {
            self.sign(step, if dead { Act::Killed } else { Act::Hurt }, at, Some(id));
        }
    }
}
