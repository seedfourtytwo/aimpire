//! What comes seldom and changes the course of things. None of it is scheduled: each grows out of what the land is like by then.
//!
//! - Years: the sea far out stays a little warmer or colder for a year or two, so mild winters and hard ones come in a row.
//! - A veil: ash from an open mountain hides the sun for months, and there is a year without a summer.
//! - Sickness: where one sort of plant stands thick, an illness can run through all of it and pass over the other sort.
//! - Sea ice: hard frost that lasts closes a strait. Then it is ground to walk on, for people, for prey and for whoever hunts.

use super::{
    days::freezes,
    island::{around, Island, SIDE},
};

/// How restless the far sea is, how much of its warmth or cold stays from day to day, and how many degrees it makes at most, roughly.
const STIRS: f32 = 0.06;
const KEEPS: f32 = 0.9967;
const DEGREES: f32 = 5.0;
/// How much of the sun a mountain hides with each day it is open, and how much of the veil is left a day later.
const VEILS: f32 = 0.012;
const CLEARS: f32 = 0.986;
/// Degrees that a full veil would take away.
const DIMS: f32 = 12.0;

/// Changes the sky that `sky` in `days.rs` has made today.
pub(super) fn years(l: &mut Island) {
    let (temper, swing) = (l.dials.temper, l.chance.unit() - 0.5);
    let s = &mut l.sky;
    s.sea = s.sea * KEEPS + swing * STIRS * temper;
    s.veil *= CLEARS;
    s.charge *= 0.5;
    if l.below.open > 0 {
        s.veil += VEILS;
    }
    s.heat += s.sea * DEGREES - s.veil * DIMS;
    s.sun *= 1.0 - 0.8 * s.veil;
}

/// How likely an illness starts on a day where woods of one sort cover everything, and how likely it takes one neighbour in a day.
const STARTS: f32 = 0.006;
const TAKES: f32 = 0.035;
/// How much of the leaves die in a day, days an ill stand stays ill, and days until what grew again can fall ill.
const KILLS: f32 = 0.07;
const LASTS: f32 = 20.0;
const SAFE: f32 = 260.0;
const DENSE: f32 = 0.55;

/// An illness of one sort of tree leaves the others alone.
fn sort(l: &Island, i: usize) -> Option<usize> {
    l.wood(i)
}

/// `ill` is 1 on the day a stand falls ill and sinks to 0; then it is below 0 for as long as what grows there is safe.
pub(super) fn sickness(l: &mut Island) {
    if l.order.is_empty() {
        return;
    }
    let at = l.order[(l.chance.unit() * l.order.len() as f32) as usize] as usize;
    let thick = l.wood(at).is_some() && l.plant[at] > DENSE && around(at).filter(|n| l.plant[n.0] > DENSE && sort(l, n.0) == sort(l, at)).count() >= 6;
    if l.chance.unit() < STARTS && thick && l.ill[at] == 0.0 && l.sky.heat > 8.0 {
        l.ill[at] = 1.0;
    }
    if l.ill.iter().all(|v| *v == 0.0) {
        return;
    }
    let warm = ((l.sky.heat - 4.0) / 12.0).clamp(0.0, 1.0);
    let mut next = vec![];
    for k in 0..l.order.len() {
        let i = l.order[k] as usize;
        if l.ill[i] < 0.0 {
            l.ill[i] = (l.ill[i] + 1.0 / SAFE).min(0.0);
        } else if l.ill[i] > 0.0 {
            l.dead[i] += l.plant[i] * KILLS;
            l.plant[i] *= 1.0 - KILLS;
            l.fell(i, KILLS);
            l.ill[i] -= 1.0 / LASTS;
            if l.ill[i] <= 0.0 {
                l.ill[i] = -1.0;
            }
            for (j, ..) in around(i) {
                if l.is_land(j) && l.ill[j] == 0.0 && sort(l, j) == sort(l, i) && l.chance.unit() < TAKES * l.plant[j] * warm {
                    next.push(j);
                }
            }
        }
    }
    next.into_iter().for_each(|j| l.ill[j] = 1.0);
}

/// Ice on the sea from this many metres on carries whoever walks there.
pub const CARRIES: f32 = 0.12;

/// The sea freezes from the shore outwards, shallow water first, because deep water brings up warmth from below.
pub(super) fn sea_ice(l: &mut Island) {
    let had = l.ice.clone();
    for i in 0..SIDE * SIDE {
        if l.is_land(i) {
            continue;
        }
        let beside = around(i).any(|(j, ..)| had[j] > 0.03);
        let deep = 1.0 - l.rock[i];
        l.ice[i] = if beside || had[i] > 0.0 { freezes(had[i], l.sky.heat, true, (1.8 / deep).min(1.3)) } else { 0.0 };
    }
}

impl Island {
    /// Whether somebody can walk here over the frozen sea.
    pub fn carries(&self, i: usize) -> bool {
        !self.is_land(i) && self.ice[i] > CARRIES
    }
}
