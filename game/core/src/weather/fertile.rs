//! What stays in the ground long after: goodness where scraps rotted, a hard floor where fires burned on clay, freshness after a god's rain.
//!
//! Nobody decides where a garden is. Heaps at the edge of a home rot into the soil, so years later that is where most grows, whoever
//! lives there by then. Under an old hearth clay is baked: nothing grows on it, but it holds water like a bowl.

use super::{
    days::unit,
    island::{around, Island},
};

/// How much goodness one unit of rotted scraps leaves, the share the cells around get of it, and the most the ground takes.
const FEEDS: f32 = 0.004;
const AROUND: f32 = 0.35;
const MOST: f32 = 1.5;
/// What is left a day later: of goodness half is gone in about two years, and on sand sooner.
const LASTS: f32 = 0.9975;
const SAND: f32 = 0.004;
/// Freshness is gone after about three weeks.
const DRIES: f32 = 0.92;
/// How fast a fire of a thousand degrees bakes the clay below it in a day, and how slowly frost and roots break it up again.
const BAKES: f32 = 0.06;
const BREAKS: f32 = 0.999;

pub(super) fn fades(l: &mut Island) {
    for i in l.order.iter().map(|i| *i as usize) {
        l.rich[i] *= LASTS - SAND * l.sandy[i] * l.sandy[i] - 0.004 * l.flow[i].min(2.0);
        l.fresh[i] *= DRIES;
        l.baked[i] *= BREAKS;
    }
}

impl Island {
    /// So many units of scraps, or about as many kilograms of a dead animal, have rotted here.
    pub fn feed(&mut self, i: usize, units: f32) {
        let mut give = |j: usize, much: f32| {
            if self.is_land(j) {
                self.rich[j] += much * FEEDS * (1.0 - self.rich[j] / MOST).max(0.0);
            }
        };
        give(i, units);
        around(i).for_each(|(j, ..)| give(j, units * AROUND));
    }

    /// A fire of so many degrees burned here for this part of a day.
    pub fn bake(&mut self, i: usize, heat: f32, day: f32) {
        let clay = unit(1.2 - 1.8 * self.sandy[i]) * if self.soil[i] > 0.05 { 1.0 } else { 0.0 };
        self.baked[i] = (self.baked[i] + BAKES * clay * day * unit((heat - 500.0) / 500.0)).min(1.0);
    }

    /// How much faster things grow here than in plain ground that is just as wet.
    pub fn vigour(&self, i: usize) -> f32 {
        (1.0 + 0.5 * self.rich[i] + 4.0 * self.fresh[i]) * (1.0 - self.baked[i])
    }
}
