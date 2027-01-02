//! What sort of plants grow where, and how old they are. `plant` says how much grows in a cell; here is what it is.
//!
//! Four sorts share each cell and crowd each other out: bushes, needle trees, leaf trees and trees with fruit. Every one does best on some
//! ground and in some light, old trees shade what wants to come up below them, and seeds come from the cells around. So a wood that was cut does
//! not simply come back: first bushes take the light, then needle trees, and leaf trees grow up in their shade again after years.
//! Nobody plants anything. Seeds of fruit go where whoever ate it goes.

use super::{
    days::unit,
    island::{around, Island, SIDE},
};
use crate::chance::Chance;

pub const SORTS: usize = 4;
pub const BUSH: usize = 0;
pub const NEEDLE: usize = 1;
pub const LEAF: usize = 2;
pub const FRUIT: usize = 3;

/// How fast one sort crowds out another on a warm day, for each step of difference in how well they do.
const CROWDS: f32 = 0.08;
/// What share of its seeds a cell has from the cells around, and the trace of every sort the wind brings from anywhere.
const SEEDS: f32 = 0.12;
const TRACE: f32 = 0.0005;
/// Warm days in which trees grow most of the way up.
const GROWS_UP: f32 = 90.0;
/// A cell is a wood if trees have more than this share of it.
const WOODED: f32 = 0.35;

/// What grows on fresh ground, before anybody came: woods as the soil has them, already tall.
pub(super) fn begin(l: &mut Island, chance: &mut Chance) {
    for i in 0..SIDE * SIDE {
        let sand = l.sandy[i];
        let some = [0.25, 0.1 + 0.8 * sand, 0.9 - 0.8 * sand, 0.08].map(|v: f32| v.max(0.02) * chance.between(0.5, 1.5));
        let all: f32 = some.iter().sum();
        l.sorts[i] = some.map(|v| v / all);
        l.tall[i] = 0.7;
    }
}

/// How well each sort does here: bushes want light and soon have had their time, needle trees light and poor or sandy soil, leaf trees wet soil and some shade when young, and
/// fruit trees goodness in the ground.
fn thrives(l: &Island, i: usize) -> [f32; SORTS] {
    let wet = unit(l.damp[i] / l.soil[i].max(0.05));
    let light = 1.0 - l.shade(i);
    let (sand, rich) = (l.sandy[i], l.rich[i].min(1.0) + l.fresh[i]);
    [
        0.1 + 0.9 * light * unit(1.0 - 1.7 * l.tall[i]),
        (0.3 + 0.55 * sand + 0.15 * unit(l.ash[i])) * (0.5 + 0.6 * light),
        (0.45 + 0.35 * wet + 0.2 * rich - 0.3 * sand) * (1.0 - 0.45 * light),
        (0.3 + 0.2 * wet + 0.5 * rich - 0.15 * sand) * (0.6 + 0.4 * light),
    ]
}

pub(super) fn woods(l: &mut Island) {
    let warm = unit((l.sky.heat - 4.0) / 12.0);
    if warm <= 0.0 {
        return;
    }
    let was = l.sorts.clone();
    for k in 0..l.order.len() {
        let i = l.order[k] as usize;
        let speed = warm * l.vigour(i).min(2.0);
        let mut near = [0.0; SORTS];
        for (j, ..) in around(i).filter(|(j, ..)| l.is_land(*j)) {
            (0..SORTS).for_each(|s| near[s] += was[j][s] * l.plant[j] / 8.0);
        }
        let does = thrives(l, i);
        let mut now = [0.0; SORTS];
        for s in 0..SORTS {
            now[s] = was[i][s] * (1.0 + CROWDS * speed * does[s]) + CROWDS * speed * does[s] * (SEEDS * near[s] + TRACE);
        }
        let all: f32 = now.iter().sum();
        l.sorts[i] = now.map(|v| v / all);
        // Where hardly anything grows, what there is is young.
        let most = unit(l.plant[i] * 2.0) * unit(l.soil[i] * 1.2);
        l.tall[i] += (most - l.tall[i]) * if most > l.tall[i] { speed / GROWS_UP } else { 0.02 };
    }
}

impl Island {
    /// How much light the trees of a cell keep from the ground, 0 to 1.
    pub fn shade(&self, i: usize) -> f32 {
        unit(self.plant[i] * 1.3) * (1.0 - self.sorts[i][BUSH]) * self.tall[i]
    }

    /// The sort of tree there is most of, if it is a wood at all.
    pub fn wood(&self, i: usize) -> Option<usize> {
        let sorts = &self.sorts[i];
        let most = (NEEDLE..SORTS).fold(NEEDLE, |a, b| if sorts[b] > sorts[a] { b } else { a });
        (1.0 - sorts[BUSH] > WOODED).then_some(most)
    }

    /// This share of the trees here is gone: cut, burnt, or carried away. What is left is younger, and there is light for bushes.
    pub fn fell(&mut self, i: usize, share: f32) {
        let sorts = &mut self.sorts[i];
        (NEEDLE..SORTS).for_each(|s| sorts[s] *= 1.0 - share);
        sorts[BUSH] = 1.0 - sorts[NEEDLE] - sorts[LEAF] - sorts[FRUIT];
        self.tall[i] *= 1.0 - share;
    }

    /// Seeds of fruit fall here, and a few come up.
    pub fn sow(&mut self, i: usize, much: f32) {
        if self.is_land(i) && self.pool[i] < 0.1 && self.soil[i] > 0.2 && self.snow[i] < 0.05 {
            let sorts = &mut self.sorts[i];
            sorts.iter_mut().for_each(|s| *s *= 1.0 - much);
            sorts[FRUIT] += much;
        }
    }
}
