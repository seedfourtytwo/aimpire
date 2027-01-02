//! The god's hands on the ground itself: pulled up or pressed down, a little with each touch. Everything else follows by the laws that are
//! there: water runs to where it is low now, the sea comes in or falls back, feet find a way or lose it.
//!
//! Ground that is moved stays strained. Who moves much of it brings on an earthquake.

use super::{days, island::Island};
use crate::land::{Land, GAP, SIDE, TALL};

/// Metres around the spot that move, and metres the middle moves with one touch.
const WIDE: f32 = 5.0;
const MOVES: f32 = 0.22;
/// How high and how deep a god can go, in metres.
const TOP: f32 = 22.0;
const BOTTOM: f32 = -4.0;
/// How much strain one touch leaves. At 0.35 the ground may let go.
const STRAINS: f32 = 0.004;
/// How often the water runs on before the next step, in the sweeps of a day.
const RUNS: usize = 2;

pub(super) fn mould(land: &mut Land, at: [f32; 2], up: bool) {
    let l = &mut land.island;
    for i in 0..SIDE * SIDE {
        let [a, b] = [i % SIDE, i / SIDE].map(|v| v as f32 * GAP - Land::reach());
        let near = 1.0 - ((a - at[0]) * (a - at[0]) + (b - at[1]) * (b - at[1])).sqrt() / WIDE;
        // The rim stays sea, or the land would end like a table.
        let rim = i % SIDE == 0 || i / SIDE == 0 || i % SIDE == SIDE - 1 || i / SIDE == SIDE - 1;
        if near <= 0.0 || rim {
            continue;
        }
        let moves = MOVES / TALL * near * near * (3.0 - 2.0 * near);
        if up {
            raise(l, i, moves);
        } else {
            dig(l, i, moves);
        }
    }
    l.below.strain += STRAINS;
    l.sort();
    days::runs(l, RUNS);
    land.reshape();
}

/// The rock comes up with everything that stands on it. What was the floor of the sea is wet sand at first.
pub(super) fn raise(l: &mut Island, i: usize, by: f32) {
    let was = l.is_land(i);
    l.rock[i] = (l.rock[i] + by).min((TOP / TALL).max(l.rock[i]));
    if !was && l.is_land(i) {
        l.soil[i] = l.soil[i].max(0.15);
        l.sandy[i] = 0.9;
        l.damp[i] = l.soil[i] * 0.5;
        l.ice[i] = 0.0;
    }
}

/// Soil goes first, and what grew in it with it; then rock. Below the sea's edge the sea comes in.
pub(super) fn dig(l: &mut Island, i: usize, by: f32) {
    let soil = by.min(l.soil[i]);
    let left = 1.0 - soil / l.soil[i].max(1e-3);
    for list in [&mut l.plant, &mut l.dead, &mut l.damp] {
        list[i] *= left;
    }
    l.soil[i] -= soil;
    l.rock[i] = (l.rock[i] - (by - soil)).max((BOTTOM / TALL).min(l.rock[i]));
    if !l.is_land(i) {
        for list in [
            &mut l.soil,
            &mut l.damp,
            &mut l.deep,
            &mut l.pool,
            &mut l.snow,
            &mut l.plant,
            &mut l.tall,
            &mut l.dead,
            &mut l.ash,
            &mut l.fire,
            &mut l.lava,
            &mut l.flow,
            &mut l.ill,
            &mut l.rich,
            &mut l.baked,
            &mut l.fresh,
        ] {
            list[i] = 0.0;
        }
    }
}
