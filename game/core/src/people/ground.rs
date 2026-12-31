//! What the land offers to a body: where each doing can be done, and how much people took there lately.

use super::{
    body::far,
    hunt,
    signs::{drawn, Spot},
    Tribe,
};
use crate::{
    chance::Chance,
    digest::Digest,
    land::{Land, GAP, SIDE},
    weather::island::around,
};
use serde::{Deserialize, Serialize};

/// Whatever a hungry body can pick up and eat raw: fruit, roots, grubs. Not a doing of its own.
pub const RAW: usize = 100;
/// How far from home people go for something, in metres. For water they go further.
pub const RANGE: f32 = 10.0;
const TO_WATER: f32 = 26.0;
/// How near a place an animal must be to draw whoever wants to strike something, in metres.
const PREY: f32 = 4.0;
/// How far feet wear the ground around a home, in metres.
const CLEARING: f32 = 4.0;
/// How much of a cell's food one unit of food takes, and how much grows back in a day.
const TAKES: f32 = 0.2;
const GROWS: f32 = 0.12;
/// Below the first nothing ripens and the ground is hard, above the second everything grows, in degrees over the day.
const HARD: f32 = 3.0;
const GROWING: f32 = 8.0;
/// How far the growing season follows the weather in one day.
const FOLLOWS: f32 = 0.12;
/// How far around it a god's growing reaches, in metres, and how much of it fades in a day.
const BLESSED: f32 = 7.0;
const FADES: f32 = 0.08;
/// How much is ripe in an ordinary winter, and how many spots a people lives off then.
const DEEP: f32 = 0.45;
const SPOTS: usize = 40;

#[derive(Serialize, Deserialize)]
pub struct Ground {
    pub day: u32,
    /// How much of what a cell gives was taken, 0 to 1.
    pub taken: Vec<f32>,
    /// How much is ripe and how soft the ground is, 0 in deep winter to 1. It lags behind the weather, as plants do.
    pub ripe: f32,
    /// Where the god made things grow it stays ripe for some days whatever the season, 0 to 1.
    pub bloom: Vec<f32>,
}

fn ripens(heat: f32) -> f32 {
    ((heat - HARD) / (GROWING - HARD)).clamp(0.0, 1.0)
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
            ripe: ripens(land.island.sky.heat),
            bloom: vec![0.0; SIDE * SIDE],
        }
    }

    pub fn new_day(&mut self, land: &Land) {
        self.day = land.island.day;
        self.ripe += (ripens(land.island.sky.heat) - self.ripe) * FOLLOWS;
        let grows = GROWS * (0.12 + 0.88 * self.ripe);
        self.taken.iter_mut().for_each(|t| *t = (*t - grows).max(0.0));
        self.bloom.iter_mut().for_each(|b| *b = (*b - FADES).max(0.0));
    }

    /// The god makes things grow here: what was picked bare hangs full again.
    pub fn bless(&mut self, at: [f32; 2]) {
        for i in (0..SIDE * SIDE).filter(|i| far(middle(*i), at) < BLESSED) {
            (self.bloom[i], self.taken[i]) = (1.0, 0.0);
        }
    }

    /// How much a doing gives in this cell, 0 to 1. The doings are listed in `craft/doings.rs`.
    pub fn gives(&self, land: &Land, i: usize, doing: usize) -> f32 {
        self.gives_when(land, i, doing, self.ripe)
    }

    /// The same if this much were ripe.
    fn gives_when(&self, land: &Land, i: usize, doing: usize, ripe: f32) -> f32 {
        let l = &land.island;
        if doing == 8 {
            return super::flame::at(land, i);
        }
        if !l.is_land(i) || l.lava[i] > 0.1 || l.fire[i] > 0.1 {
            return 0.0;
        }
        let left = 1.0 - self.taken[i];
        let ripe = ripe.max(self.bloom[i]);
        // In winter no fruit hangs, roots sit in hard ground and small animals sleep. Fish do not mind, nor do the herds.
        let (fruit, dug, small) = (ripe, 0.30 + 0.70 * ripe, 0.45 + 0.55 * ripe);
        let plenty = (2.0 * ripe - 1.0).max(0.0);
        // What a god made grow bears more than its size.
        let plant = l.plant[i].max(self.bloom[i]);
        let green = (0.25 + plant).min(1.0);
        match doing {
            // Standing or running water; in damp ground a hole slowly fills; snow melts in the hand.
            0 if l.pool[i] > 0.03 || l.flow[i] > 0.15 || l.snow[i] > 0.05 => 1.0,
            0 => ((l.damp[i] / l.soil[i].max(0.05) - 0.1) * 1.5).clamp(0.0, 0.8),
            // Fish are at the shore and in deep pools.
            2 | 6 if l.is_shore(i) || l.pool[i] > 0.4 => left,
            2 | 6 => 0.0,
            // Small animals, roots and grubs are where something grows; fruit and eggs are up in the trees.
            3 => left * green * small,
            4 => left * green * dug,
            5 => left * (plant * 1.2).min(1.0) * fruit,
            RAW => left * ((plant * 1.2).min(1.0) * fruit).max(green * 0.8 * dug),
            // In summer more lies there than anybody can eat. In winter it gets scarce, and what was eaten is gone.
            7 => (plenty + (1.0 - plenty) * left) * (0.20 + 0.80 * fruit),
            _ => 1.0,
        }
    }

    /// How much a doing gives in the better spots around a home now, 0 to 1.
    pub fn around(&self, land: &Land, home: [f32; 2], doing: usize) -> f32 {
        self.better(land, home, doing, self.ripe)
    }

    fn better(&self, land: &Land, home: [f32; 2], doing: usize, ripe: f32) -> f32 {
        let (reach, middle_cell) = ((RANGE / GAP) as usize, cell(home));
        let near = |at: usize| at.saturating_sub(reach)..=(at + reach).min(SIDE - 1);
        let (x, z) = (middle_cell % SIDE, middle_cell / SIDE);
        let mut spots: Vec<f32> = near(z).flat_map(|z| near(x).map(move |x| z * SIDE + x)).map(|i| self.gives_when(land, i, doing, ripe)).collect();
        spots.sort_by(|a, b| b.total_cmp(a));
        spots.iter().take(SPOTS).sum::<f32>() / SPOTS as f32
    }

    /// What each way to get food would bring around this home in the middle of winter, with the best things they have. Only for the
    /// player to see. On 16 lands, 10 of the 19 peoples with less than 1.1 in all ten days before winter lost a quarter or more to want,
    /// and 3 of the 27 with more. (The line was drawn on an earlier winter.)
    pub fn winter(&self, land: &Land, tribe: &Tribe) -> [f32; 5] {
        [2, 3, 4, 5, 6].map(|doing| tribe.best[doing] * self.better(land, tribe.home, doing, DEEP))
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

    /// Where no water stands, whoever wants some digs for it, and the hole stays. Scraps from meals make the ground around a home rich.
    pub fn leave_behind(land: &mut Land, i: usize, home: [f32; 2], doing: usize, food: f32) {
        let l = &mut land.island;
        if doing == 0 && l.pool[i] <= 0.03 && l.flow[i] <= 0.15 && l.snow[i] <= 0.05 && l.soil[i] > 0.4 {
            let dug = 0.012;
            l.soil[i] -= dug;
            let rim: Vec<usize> = around(i).map(|n| n.0).filter(|j| l.is_land(*j)).collect();
            rim.iter().for_each(|j| l.soil[*j] += dug / rim.len() as f32);
        }
        if food > 0.0 {
            let here = cell(home);
            for j in around(here).map(|n| n.0).chain([here]) {
                l.ash[j] = (l.ash[j] + 0.0015 * food).min(1.0);
            }
        }
    }

    pub fn take(&mut self, cell: usize, doing: usize, food: f32) {
        if (2..=7).contains(&doing) && food > 0.0 {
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
            1 | 7 | 8 | 9 => 4.0,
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
            // Whoever has something to strike with goes where animals are.
            let prey = hunt::strikes(doing) && land.beasts.all.iter().any(|b| far([b.x, b.z], middle(i)) < PREY);
            let good = good + if prey { 0.15 } else { 0.0 };
            if gives > 0.05 && best.is_none_or(|b| good > b.1) {
                best = Some((i, good));
            }
        }
        best.map(|b| b.0)
    }

    pub fn digest(&self, digest: &mut Digest) {
        self.taken.iter().chain([&self.ripe]).chain(&self.bloom).for_each(|t| digest.real(*t));
    }
}
