//! Getting something to burn, to sit beside it. On the fire at home if there is one, with fire brought from elsewhere, or by rubbing.
//! A fire is a real one in `fires/`: it needs feeding, goes out in the rain, and stays behind when a tribe moves on.

use super::{
    body::far,
    ground::{cell, middle, RANGE},
    life::What,
    Busy, Goal, People, BURNS,
};
use crate::{
    craft::{kindle, Thing},
    fires::CLOSE,
    land::{Land, SIDE},
    weather::island::around,
};

/// A fire this near to a home is the fire at home, in metres.
pub const HOME: f32 = 7.0;
/// Smoke is seen from this far. For fire people walk further than for food.
const SEEN: f32 = 44.0;

pub(super) enum Lit {
    /// It burns here, or not: how much it gives.
    Here(f32),
    /// It burns in the hand, and has to be brought to this cell.
    Carry(usize),
}

/// Whether a wildfire or lava can be reached from this cell without standing in it.
fn wild(land: &Land, i: usize) -> bool {
    let l = &land.island;
    let hot = |j: usize| l.fire[j] > 0.0 || l.lava[j] > 0.6;
    l.is_land(i) && !hot(i) && around(i).any(|(j, ..)| hot(j))
}

/// How dry the air and the ground are for rubbing, 0 to 1.
fn dry(land: &Land, i: usize) -> f32 {
    let l = &land.island;
    let damp = (l.damp[i] / l.soil[i].max(0.05)).clamp(0.0, 1.0);
    let bad = l.sky.rain * 8.0 + l.pool[i] * 6.0 + l.snow[i] * 4.0;
    (1.15 - 0.45 * damp - bad).clamp(0.0, 1.0)
}

/// How well burning goes at a cell: at a fire, or a little, by rubbing.
pub(super) fn at(land: &Land, i: usize) -> f32 {
    let [x, z] = middle(i);
    if !land.island.is_land(i) {
        0.0
    } else if land.fires.nearest(x, z).is_some_and(|f| f.1 < CLOSE) || wild(land, i) {
        1.0
    } else {
        0.2 * dry(land, i)
    }
}

/// Where to go to burn something: the fire at home, the nearest one in sight, or home to try without.
pub(super) fn seek(land: &Land, home: [f32; 2], from: [f32; 2]) -> usize {
    let near = land.fires.nearest(home[0], home[1]).filter(|f| f.1 < SEEN).map(|(f, away)| (cell([f.x, f.z]), away));
    if let Some((i, away)) = near {
        if away < HOME {
            return i;
        }
    }
    let wilds = (0..SIDE * SIDE).filter(|i| wild(land, *i)).map(|i| (i, far(middle(i), home))).filter(|w| w.1 < SEEN);
    let any = wilds.chain(near).min_by(|a, b| a.1.total_cmp(&b.1));
    any.map_or(if far(from, home) < HOME * 0.5 { cell(from) } else { cell(home) }, |a| a.0)
}

impl People {
    /// Somebody wants this to burn, where they stand.
    pub(super) fn set_alight(&mut self, i: usize, step: u64, thing: &Thing, land: &mut Land) -> Lit {
        let (id, [x, z], home) = (self.bodies[i].id, self.bodies[i].at, self.home(i));
        let had = land.fires.nearest(home[0], home[1]).is_some_and(|f| f.1 < HOME);
        if let Some(f) = land.fires.held(id) {
            f.held = None;
            land.fires.tally.carried += 1;
            if !had {
                self.tell(step, self.bodies[i].tribe, What::Lit { who: id, rubbed: false });
            }
            return Lit::Here(1.0);
        }
        let fuel = kindle::fuel(thing);
        let here = cell([x, z]);
        let burning = land.fires.nearest(x, z).is_some_and(|f| f.1 < CLOSE);
        if burning || wild(land, here) {
            if far([x, z], home) < HOME {
                land.fires.feed(x + 0.8, z, fuel);
                return Lit::Here(1.0);
            }
            land.fires.light(x, z, fuel, Some(id));
            return Lit::Carry(cell(home));
        }
        let close = kindle::rub(thing, dry(land, here));
        if close < 1.0 {
            // Rubbing warms the hands at least.
            return Lit::Here(0.15 * close);
        }
        land.fires.feed(x + 0.8, z, fuel);
        land.fires.tally.rubbed += 1;
        if !had {
            self.tell(step, self.bodies[i].tribe, What::Lit { who: id, rubbed: true });
        }
        Lit::Here(1.0)
    }

    /// Fire falls to the ground when whoever carried it stops, and each home knows whether one burns there.
    pub(super) fn mind_fires(&mut self, step: u64, land: &mut Land) {
        for f in &mut land.fires.all {
            let Some(who) = f.held else { continue };
            let body = self.bodies.iter().find(|b| b.id == who);
            let brings = |g: &Goal| matches!(g, Goal::Walk { then: Busy::Try(p), .. } | Goal::Do { then: Busy::Try(p), .. } if p.doing == BURNS);
            if !body.is_some_and(|b| brings(&b.goal)) {
                f.held = None;
            }
        }
        for t in 0..self.tribes.len() {
            let [x, z] = self.tribes[t].home;
            let burns = land.fires.nearest(x, z).is_some_and(|f| f.1 < RANGE);
            if self.tribes[t].place.fire && !burns {
                self.tell(step, t as u8, What::Dark);
            }
            self.tribes[t].place.fire = burns;
        }
    }
}
