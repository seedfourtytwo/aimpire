//! Hunting. Whoever swings or thrusts something may hit an animal that is near enough.
//!
//! Nothing here says what a weapon is: how good a blow is follows from the thing, in `craft/doings.rs`. Small animals fall to a
//! poor blow, large ones seldom even to a good one. What falls lies there as real meat, fat, hide and bone, and feeds whoever is near.

use super::{
    body::{far, STILLS},
    ground, heaps,
    life::How,
    Goal, People, What,
};
use crate::{
    beasts::{remains::MEAT, KINDS},
    craft::{doings, Thing},
    land::Land,
    maths::pow,
};

/// Stands for hunting animals in [`super::ground::Ground::shut`].
pub const HERDS: usize = 101;
/// How far a leap and an arm reach, in metres.
const REACH: f32 = 3.0;
/// How much of an animal's sight it takes to notice somebody who creeps up, against somebody who just walks by.
const CREEPS: f32 = 0.6;
/// Kilograms of meat for one unit of food, and how much of that one belly holds.
const MEAL: f32 = 1.5;
const FULL: f32 = 2.0;
/// How far from it they come to eat, in metres.
const SHARES: f32 = 8.0;
/// Kilograms.
const WORTH_TELLING: f32 = 15.0;

/// Swinging and thrusting, by their place in `craft/doings.rs`.
pub fn strikes(doing: usize) -> bool {
    doing == 3 || doing == 4
}

/// How likely a blow brings down an animal of this weight. `good` is what the blow would bring in food from roots and small prey.
pub fn falls(good: f32, kg: f32) -> f32 {
    let blow = 0.3 * good * good;
    blow / (blow + pow(kg, 0.8))
}

impl People {
    /// Where people are, and how much of its sight an animal needs to notice them.
    pub(super) fn seen(&self) -> Vec<[f32; 3]> {
        let creeps = |goal: &Goal| matches!(goal, Goal::Walk { then, .. } | Goal::Do { then, .. } if strikes(then.doing()));
        self.bodies.iter().map(|b| [b.at[0], b.at[1], if creeps(&b.goal) { CREEPS } else { 1.0 }]).collect()
    }

    /// The nearest animal in reach may be hit. If it falls, everybody of the tribe near it eats. Returns whether one fell.
    pub(super) fn hit(&mut self, i: usize, step: u64, thing: &Thing, doing: usize, land: &mut Land) -> bool {
        let (at, tribe, who) = (self.bodies[i].at, self.bodies[i].tribe, self.bodies[i].id);
        if self.ground.shut.contains(&HERDS) {
            return false;
        }
        let away = |x: f32, z: f32| far([x, z], at);
        let near = land.beasts.all.iter().filter(|b| away(b.x, b.z) < REACH && !land.beasts.held.contains(&b.id));
        let Some((id, kind, kg, spot)) = near.min_by(|a, b| away(a.x, a.z).total_cmp(&away(b.x, b.z))).map(|b| (b.id, b.kind, b.kg, [b.x, b.z])) else {
            return false;
        };
        if self.luck.unit() > falls(doings::outcome(thing, doing)[1].max(0.0), kg) {
            land.beasts.alarm(spot[0], spot[1], false);
            // It lives, and may turn on whoever struck it.
            let (often, hard) = KINDS[kind as usize].fights;
            if self.luck.unit() < often {
                let force = hard * (0.5 + self.luck.unit());
                self.hurt(step, i, force, How::Mauled, false);
                self.scare(i, spot, step);
                self.minds.pain(who, doing);
            }
            return false;
        }
        land.beasts.hunted(id);
        self.eat(i, spot, land);
        // Small prey is nothing to talk about.
        if kg > WORTH_TELLING {
            self.tell(step, tribe, What::Caught { who, kind });
        }
        true
    }

    /// The hungriest first, as long as there is meat. They like `i` for it, who struck the blow.
    fn eat(&mut self, i: usize, spot: [f32; 2], land: &mut Land) {
        let Some(dead) = land.beasts.remains.iter_mut().rev().find(|r| far([r.x, r.z], spot) < 0.1) else {
            return;
        };
        let tribe = self.bodies[i].tribe;
        let mut there: Vec<usize> = (0..self.bodies.len()).filter(|j| self.bodies[*j].tribe == tribe && far(self.bodies[*j].at, spot) < SHARES).collect();
        there.sort_by(|a, b| self.bodies[*b].wants[1].total_cmp(&self.bodies[*a].wants[1]).then(a.cmp(b)));
        let mut bones = 0.0;
        for j in there {
            let kg = dead.kg(MEAT);
            let food = (kg / MEAL).min(FULL).min(self.bodies[j].wants[1] / STILLS);
            if food <= 0.01 {
                continue;
            }
            dead.of[MEAT] = dead.of[MEAT].scale(f64::from(1.0 - food * MEAL / kg));
            self.bodies[j].feel([0.0, food, 0.0]);
            bones += food;
            self.bond(i, j, super::bonds::Tie::Help, super::bonds::FED);
        }
        self.throw_away(i, land, ground::cell(spot), Some(heaps::BONES), bones);
    }
}
