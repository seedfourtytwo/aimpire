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
    weather::{island::around, woods::FRUIT, Island},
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
/// What share of the trees in a cell goes for one fire, and for one length of something built: a cell holds no more than three trees.
pub const FIREWOOD: f32 = 0.08;
pub const TIMBER: f32 = 0.3;
/// How much less grows there in all for each of them: trees are what is cut, and the ground below stays green.
const COVERS: f32 = 0.25;
/// Where less than this grows, there is no tree worth cutting.
const STANDS: f32 = 0.3;
/// How many metres from its middle a home grows upwards, between which distances that earth comes from, and how many metres each person adds in a
/// day in the middle.
const MOUND: f32 = 5.0;
const FETCHED: [f32; 2] = [9.0, 24.0];
const BRINGS: f32 = 0.00025;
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
/// Metres of ice over the fish, and of snow over roots and burrows, that are no hindrance yet, and that nobody gets through.
const ICE: [f32; 2] = [0.03, 0.1];
const SNOW: [f32; 2] = [0.2, 0.9];
/// How many spots around a home a people lives off.
const SPOTS: usize = 40;
/// Water on the land deeper than this slows whoever wades through it, chills them and hides what lies below.
pub(super) const WADES: f32 = 0.4;

#[derive(Serialize, Deserialize)]
pub struct Ground {
    pub day: u32,
    /// Doings that give nothing anywhere now, [`RAW`] for what bare hands find. Only experiments set it, to see what a way to live is worth.
    pub shut: Vec<usize>,
    /// How much of what a cell gives was taken, 0 to 1.
    pub taken: Vec<f32>,
    /// How much is ripe and how soft the ground is, 0 in deep winter to 1. It lags behind the weather, as plants do.
    pub ripe: f32,
    /// Where the god made things grow it stays ripe for some days whatever the season, 0 to 1.
    pub bloom: Vec<f32>,
}

/// How far from home people go for a doing, in metres. What can be done anywhere they do at home.
fn goes(doing: usize) -> f32 {
    match doing {
        // Water, and the fish in it.
        0 | 2 | 6 => TO_WATER,
        1 | 7..=10 => 4.0,
        _ => RANGE,
    }
}

fn ripens(heat: f32) -> f32 {
    ((heat - HARD) / (GROWING - HARD)).clamp(0.0, 1.0)
}

/// How well a spot suits fruit, roots and small animals, 1 as usual. Fruit wants good heavy soil, roots and whoever digs them want it loose,
/// and small animals live where grass and bushes take turns, not in thick woods. Fruit and roots do better where scraps rotted.
fn suits(l: &Island, i: usize) -> (f32, f32, f32) {
    let (sandy, plant) = (l.sandy[i], l.plant[i]);
    let rich = 0.7 * l.rich[i] + 0.5 * l.fresh[i];
    // Trees with fruit bear more than the berries and eggs of any other wood.
    let bears = 0.85 + 1.7 * l.sorts[i][FRUIT];
    (((1.4 - 0.9 * sandy).max(0.3) + rich) * bears, 0.55 + 0.9 * sandy + rich, 1.3 - 1.1 * (plant - 0.35).abs())
}

/// How much of what lies below can still be got at, from 1 to 0.
fn open(thick: f32, [thin, most]: [f32; 2]) -> f32 {
    ((most - thick) / (most - thin)).clamp(0.0, 1.0)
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
            shut: vec![],
            taken: vec![0.0; SIDE * SIDE],
            ripe: ripens(land.island.sky.heat),
            bloom: vec![0.0; SIDE * SIDE],
        }
    }

    pub fn new_day(&mut self, land: &Land) {
        self.day = land.island.day;
        self.ripe += (ripens(land.island.sky.heat) - self.ripe) * FOLLOWS;
        let grows = GROWS * (0.12 + 0.88 * self.ripe);
        // The sea and deep pools do not care how the land fares, so new fish come all year.
        let l = &land.island;
        for (i, t) in self.taken.iter_mut().enumerate() {
            *t = (*t - if l.is_shore(i) || l.pool[i] > WADES { GROWS * l.nature.fish } else { grows * l.vigour(i) }).max(0.0);
        }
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
        let l = &land.island;
        if doing == 8 {
            return super::flame::at(land, i);
        }
        if !l.is_land(i) || l.lava[i] > 0.1 || l.fire[i] > 0.1 {
            return 0.0;
        }
        // Deep water leaves nothing to dig, pick or lie down on.
        if l.pool[i] > WADES && !matches!(doing, 0 | 2 | 6) {
            return 0.0;
        }
        let left = 1.0 - self.taken[i];
        let ripe = self.ripe.max(self.bloom[i]);
        // In winter no fruit hangs, roots sit in hard ground and small animals sleep. Fish do not mind, nor do the herds.
        let (fruit, dug, small) = (ripe, 0.22 + 0.78 * ripe, 0.38 + 0.62 * ripe);
        let plenty = (2.0 * ripe - 1.0).max(0.0);
        // What a god made grow bears more than its size.
        let plant = l.plant[i].max(self.bloom[i]);
        let green = (0.25 + plant).min(1.0);
        let (orchard, loose, open_land) = suits(l, i);
        if self.shut.contains(&doing) {
            return 0.0;
        }
        // Thick ice shuts the fish in, and deep snow lies over roots and burrows. What hangs in the trees hangs above it.
        let (iced, bare) = (open(l.ice[i], ICE), open(l.snow[i], SNOW).max(self.bloom[i]));
        match doing {
            // Standing or running water; in damp ground a hole slowly fills; snow melts in the hand.
            0 if l.pool[i] > 0.03 || l.flow[i] > 0.15 || l.snow[i] > 0.05 => 1.0,
            0 => ((l.damp[i] / l.soil[i].max(0.05) - 0.1) * 1.5).clamp(0.0, 0.8),
            // Fish are at the shore and in deep pools.
            2 | 6 if l.is_shore(i) || l.pool[i] > 0.4 => left * iced * (0.3 + 0.7 * l.nature.fish).min(1.0),
            2 | 6 => 0.0,
            // Small animals, roots and grubs are where something grows; fruit and eggs are up in the trees.
            3 => left * (green * open_land).min(1.0) * small * bare,
            4 => left * (green * loose).min(1.0) * dug * bare,
            5 => left * (plant * 1.2 * orchard).min(1.0) * fruit,
            RAW => left * ((plant * 1.2 * orchard).min(1.0) * fruit).max((green * loose).min(1.0) * 0.8 * dug * bare),
            // In summer more lies there than anybody can eat. In winter it gets scarce, and what was eaten is gone.
            7 => (plenty + (1.0 - plenty) * left) * (0.12 * bare + 0.88 * fruit),
            _ => 1.0,
        }
    }

    /// How much a doing gives in the better spots around a home now, 0 to 1.
    pub fn around(&self, land: &Land, home: [f32; 2], doing: usize) -> f32 {
        let (reach, middle_cell) = ((goes(doing) / GAP) as usize, cell(home));
        let near = |at: usize| at.saturating_sub(reach)..=(at + reach).min(SIDE - 1);
        let (x, z) = (middle_cell % SIDE, middle_cell / SIDE);
        let mut spots: Vec<f32> = near(z).flat_map(|z| near(x).map(move |x| z * SIDE + x)).map(|i| self.gives(land, i, doing)).collect();
        spots.sort_by(|a, b| b.total_cmp(a));
        spots.truncate(SPOTS);
        spots.iter().sum::<f32>() / spots.len() as f32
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

    /// Wood, clay and food come in from all around and stay as earth and ash where people live. So an old home comes to lie on a mound, and
    /// the mound stays when nobody lives there any more, until rain has washed it away. Nothing is made here, only carried.
    pub fn heap_up(land: &mut Land, home: [f32; 2], people: usize) {
        let l = &mut land.island;
        let within = |l: &Island, [from, to]: [f32; 2]| -> Vec<(usize, f32)> {
            let all = (0..SIDE * SIDE).map(|i| (i, far(middle(i), home)));
            all.filter(|(i, away)| (from..to).contains(away) && l.is_land(*i) && l.soil[*i] > 0.3).collect()
        };
        let (here, around) = (within(l, [0.0, MOUND]), within(l, FETCHED));
        if around.len() < 20 {
            return;
        }
        let mut brought = 0.0;
        for (i, away) in here {
            let adds = BRINGS * people as f32 * (1.0 - away / MOUND);
            l.soil[i] += adds;
            brought += adds;
        }
        around.iter().for_each(|(i, _)| l.soil[*i] -= brought / around.len() as f32);
    }

    /// Something was burnt or built, so somebody broke wood near home: a little of the thickest of a few cells.
    pub fn cut(land: &mut Land, home: [f32; 2], share: f32, luck: &mut Chance) {
        let spots = [0; 4].map(|_| cell([0, 1].map(|k| home[k] + luck.between(-RANGE, RANGE))));
        let thickest = spots.into_iter().fold(spots[0], |a, b| if land.island.plant[b] > land.island.plant[a] { b } else { a });
        // Where hardly anything stands, they burn and build with what lies around.
        if land.island.plant[thickest] < STANDS {
            return;
        }
        land.island.plant[thickest] -= share * COVERS;
        land.island.fell(thickest, share);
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
        let spots: Vec<Spot> = tribe.spots.iter().chain(&tribe.shuns).cloned().collect();
        self.pick_around(land, tribe.home, &spots, at, doing, luck)
    }

    /// The same around any spot.
    pub fn pick_around(&self, land: &Land, around: [f32; 2], spots: &[Spot], at: [f32; 2], doing: usize, luck: &mut Chance) -> Option<usize> {
        let reach = (goes(doing) / GAP) as i32;
        let middle_cell = cell(around);
        let (hx, hz) = ((middle_cell % SIDE) as i32, (middle_cell / SIDE) as i32);
        let mut best: Option<(usize, f32)> = None;
        for _ in 0..if goes(doing) > RANGE { 40 } else { 12 } {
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
            if gives > 0.05 && best.is_none_or(|b| good > b.1) && land.reaches(middle_cell, i) {
                best = Some((i, good));
            }
        }
        best.map(|b| b.0)
    }

    pub fn digest(&self, digest: &mut Digest) {
        self.taken.iter().chain([&self.ripe]).chain(&self.bloom).for_each(|t| digest.real(*t));
    }
}
