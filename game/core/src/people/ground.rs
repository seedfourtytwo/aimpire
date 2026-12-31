//! What the land offers to a body: where each doing can be done, and how much people took there lately.

use super::{
    body::far,
    signs::{drawn, Spot},
    Tribe,
};
use crate::{
    chance::Chance,
    digest::Digest,
    land::{Land, GAP, SIDE},
};
use serde::{Deserialize, Serialize};

/// How far from home people go for something, in metres. For water they go further.
pub const RANGE: f32 = 10.0;
const TO_WATER: f32 = 26.0;
/// How far feet wear the ground around a home, in metres.
const CLEARING: f32 = 4.0;
/// How much of a cell's food one unit of food takes, and how much grows back in a day.
const TAKES: f32 = 0.2;
const GROWS: f32 = 0.12;

#[derive(Serialize, Deserialize)]
pub struct Ground {
    pub day: u32,
    /// How much of what a cell gives was taken, 0 to 1.
    pub taken: Vec<f32>,
}

pub fn middle(cell: usize) -> [f32; 2] {
    [cell % SIDE, cell / SIDE].map(|v| v as f32 * GAP - Land::reach())
}

pub fn cell(at: [f32; 2]) -> usize {
    let [x, z] = at.map(|v| (((v + Land::reach()) / GAP).round().max(0.0) as usize).min(SIDE - 1));
    z * SIDE + x
}

impl Ground {
    pub fn new(land: &Land) -> Self {
        Self {
            day: land.island.day,
            taken: vec![0.0; SIDE * SIDE],
        }
    }

    pub fn new_day(&mut self, land: &Land) {
        self.day = land.island.day;
        self.taken.iter_mut().for_each(|t| *t = (*t - GROWS).max(0.0));
    }

    /// How much a doing gives in this cell, 0 to 1. The doings are listed in `craft/doings.rs`.
    pub fn gives(&self, land: &Land, i: usize, doing: usize) -> f32 {
        let l = &land.island;
        if doing == 8 {
            return super::flame::at(land, i);
        }
        if !l.is_land(i) || l.lava[i] > 0.1 || l.fire[i] > 0.1 {
            return 0.0;
        }
        let left = 1.0 - self.taken[i];
        match doing {
            // Standing or running water; in damp ground a hole slowly fills; snow melts in the hand.
            0 if l.pool[i] > 0.03 || l.flow[i] > 0.05 || l.snow[i] > 0.05 => 1.0,
            0 => ((l.damp[i] / l.soil[i].max(0.05) - 0.1) * 1.5).clamp(0.0, 0.8),
            // Fish are at the shore and in deep pools.
            2 | 6 if l.is_shore(i) || l.pool[i] > 0.4 => left,
            2 | 6 => 0.0,
            // Small animals, roots and grubs are where something grows; fruit and eggs are up in the trees.
            3 | 4 => left * (0.25 + l.plant[i]).min(1.0),
            5 => left * (l.plant[i] * 1.2).min(1.0),
            _ => 1.0,
        }
    }

    /// What living somewhere does to the plants: feet wear a clearing around a home.
    pub fn tread(land: &mut Land, home: [f32; 2], people: usize) {
        for (i, plant) in land.island.plant.iter_mut().enumerate() {
            let away = far(middle(i), home);
            if away < CLEARING {
                *plant *= 1.0 - (0.03 * people as f32 * (1.2 - away / CLEARING)).clamp(0.0, 0.6);
            }
        }
    }

    /// Something was burnt, so somebody broke wood near home: a little of the thickest of a few cells.
    pub fn cut(land: &mut Land, home: [f32; 2], luck: &mut Chance) {
        let spots = [0; 4].map(|_| cell([0, 1].map(|k| home[k] + luck.between(-RANGE, RANGE))));
        let thickest = spots.into_iter().fold(spots[0], |a, b| if land.island.plant[b] > land.island.plant[a] { b } else { a });
        land.island.plant[thickest] = (land.island.plant[thickest] - 0.03).max(0.0);
    }

    pub fn take(&mut self, cell: usize, doing: usize, food: f32) {
        if (2..=6).contains(&doing) && food > 0.0 {
            self.taken[cell] = (self.taken[cell] + food * TAKES).min(1.0);
        }
    }

    /// Of a few places that come to mind, the one that looks best and is not too far.
    pub fn pick(&self, land: &Land, tribe: &Tribe, at: [f32; 2], doing: usize, luck: &mut Chance) -> Option<usize> {
        self.pick_around(land, tribe.home, &tribe.spots, at, doing, luck)
    }

    /// The same around any spot.
    pub fn pick_around(&self, land: &Land, around: [f32; 2], spots: &[Spot], at: [f32; 2], doing: usize, luck: &mut Chance) -> Option<usize> {
        let range = match doing {
            0 => TO_WATER,
            1 | 7 | 8 => 4.0,
            _ => RANGE,
        };
        let reach = (range / GAP) as i32;
        let middle_cell = cell(around);
        let (hx, hz) = ((middle_cell % SIDE) as i32, (middle_cell / SIDE) as i32);
        let mut best: Option<(usize, f32)> = None;
        for _ in 0..if doing == 0 { 40 } else { 12 } {
            let (dx, dz) = (luck.below(2 * reach as usize + 1) as i32 - reach, luck.below(2 * reach as usize + 1) as i32 - reach);
            let (x, z) = (hx + dx, hz + dz);
            if !(0..SIDE as i32).contains(&x) || !(0..SIDE as i32).contains(&z) {
                continue;
            }
            let i = z as usize * SIDE + x as usize;
            let gives = self.gives(land, i, doing);
            let good = gives - far(middle(i), at) * 0.015 + drawn(spots, middle(i));
            if gives > 0.05 && best.is_none_or(|b| good > b.1) {
                best = Some((i, good));
            }
        }
        best.map(|b| b.0)
    }

    pub fn digest(&self, digest: &mut Digest) {
        self.taken.iter().for_each(|t| digest.real(*t));
    }
}
