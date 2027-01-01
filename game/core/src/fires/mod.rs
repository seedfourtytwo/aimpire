//! Fires on the land: a pile of fuel, a glowing bed in it, and the heat, smoke and ash that come of it.
//!
//! Nobody hands out fire. It starts where lightning or lava sets wood alight, where a wildfire leaves a log smouldering, or
//! where hands rub dry wood hot enough. It lives as long as there is something to burn that is not too wet.
//! - `burn.rs`: how one fire burns for a moment, with the same laws of matter as everything else.
//!
//! The big wildfires that run through dry woods are in `weather/days.rs`. A small fire here can start one, and one can leave small fires.

mod burn;

use crate::{
    beasts::cell,
    chance::Chance,
    digest::Digest,
    land::{Land, GAP, SIDE},
    matter::{hands::mix, nature, Lump, Ways},
    part::{Part, Shared},
    weather::{Island, DAY_STEPS},
};
use serde::{Deserialize, Serialize};

/// Steps between two moments of a fire: two seconds, which are twelve minutes of the land's day.
pub const MOMENT: u64 = 2 * crate::STEPS_PER_SECOND;
pub const HOURS: f64 = 24.0 * MOMENT as f64 / DAY_STEPS as f64;
/// The land never holds more fires than this. A wildfire's smouldering logs give way first.
const MOST: usize = 40;
/// Metres within which what is laid on a fire falls into it.
pub const CLOSE: f32 = 2.2;
/// No fire holds more than this many kilograms; the rest rolls off.
const PILE: f64 = 40.0;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Fire {
    pub id: u32,
    pub x: f32,
    pub z: f32,
    /// What lies ready to burn, and what glows.
    pub fuel: Lump,
    pub bed: Lump,
    /// Degrees of the bed.
    pub heat: f64,
    /// Kilowatts it gives off, and kilograms of unburnt fumes and steam in an hour.
    pub power: f32,
    pub smoke: f32,
    /// Who carries it, if somebody does.
    pub held: Option<u32>,
}

/// What could be told of the small fires. Nothing in the world reads it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Tally {
    pub rubbed: u32,
    pub carried: u32,
    pub left: u32,
    pub out: u32,
    pub ran: u32,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Fires {
    pub all: Vec<Fire>,
    pub tally: Tally,
    chance: Chance,
    next: u32,
    #[serde(skip, default = "Ways::earth")]
    ways: Ways,
}

impl Fires {
    pub fn new(seed: u64) -> Self {
        Self {
            all: vec![],
            tally: Tally::default(),
            chance: Chance::new(seed, "fires", 0),
            next: 0,
            ways: Ways::earth(),
        }
    }

    /// Set something alight at a spot, or lay it on the fire that is there.
    pub fn feed(&mut self, x: f32, z: f32, fuel: Lump) {
        if let Some(f) = self.all.iter_mut().find(|f| f.held.is_none() && f.near(x, z) < CLOSE) {
            return f.lay(&fuel);
        }
        self.light(x, z, fuel, None);
    }

    /// A new fire, on the ground or in somebody's hand.
    pub fn light(&mut self, x: f32, z: f32, fuel: Lump, held: Option<u32>) {
        if fuel.mass() < 0.01 {
            return;
        }
        self.next += 1;
        let glow = (0.15 * fuel.mass()).min(0.5);
        let mut bed = fuel.scale(glow / fuel.mass().max(1e-9));
        // What catches first is the driest and finest.
        bed.wet = 0.0;
        let mut f = Fire {
            id: self.next,
            x,
            z,
            fuel: fuel.scale(1.0 - glow / fuel.mass().max(1e-9)),
            bed,
            heat: 600.0,
            power: 0.5,
            smoke: 0.0,
            held,
        };
        f.lay(&Lump::default());
        if self.all.len() < MOST {
            self.all.push(f);
        }
    }

    /// The nearest fire that nobody carries, and how far it is.
    pub fn nearest(&self, x: f32, z: f32) -> Option<(&Fire, f32)> {
        self.all.iter().filter(|f| f.held.is_none()).map(|f| (f, f.near(x, z))).min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// Degrees warmer it feels at a spot from the shine of all fires.
    pub fn warmth(&self, x: f32, z: f32) -> f32 {
        let one = |f: &Fire| 6.0 * f.power / (f.near(x, z) * f.near(x, z) + 1.0);
        self.all.iter().map(one).sum::<f32>().min(25.0)
    }

    pub fn held(&mut self, who: u32) -> Option<&mut Fire> {
        self.all.iter_mut().find(|f| f.held == Some(who))
    }

    /// A moment for every fire.
    fn moment(&mut self, l: &mut Island) {
        let gust = l.sky.gust();
        for k in (0..self.all.len()).rev() {
            let f = &mut self.all[k];
            let i = cell(f.x, f.z);
            let drowned = !l.is_land(i) || l.pool[i] > 0.12;
            f.burn(&l.sky, gust, &self.ways);
            if f.held.is_none() {
                l.bake(i, f.heat as f32, MOMENT as f32 / DAY_STEPS as f32);
            }
            if drowned || f.heat < burn::OUT {
                // Ash and a dark spot stay. They feed what grows there later.
                let f = self.all.remove(k);
                if !drowned {
                    l.ash[i] = (l.ash[i] + 0.05 + 0.06 * f.bed.mass() as f32).min(1.0);
                }
                self.tally.out += 1;
                continue;
            }
            // Sparks catch in dry plants, further with the wind. A bare, trodden spot is safe.
            let runs = (l.tinder(i) - 0.5).max(0.0) * l.plant[i] * f.power * (0.3 + gust) * 0.004;
            if f.held.is_none() && l.plant[i] > 0.12 && l.fire[i] <= 0.0 && self.chance.unit() < runs {
                l.fire[i] = 1.0;
                self.tally.ran += 1;
            }
        }
    }

    /// A wildfire has passed. Here and there a thick log goes on smouldering.
    fn day(&mut self, l: &Island) {
        // Lightning splits a tree and sets it alight, also when the leaves around are too damp to run.
        if let Some(i) = l.sky.bolt.map(|i| i as usize).filter(|i| l.plant[*i] > 0.35) {
            self.log(i, 12.0, 25.0);
        }
        for i in 0..SIDE * SIDE {
            let burns = l.fire[i] > 0.0 && l.plant[i] > 0.05;
            if burns && self.all.len() < MOST / 2 && self.chance.unit() < 0.1 {
                self.log(i, 6.0, 25.0);
                self.tally.left += 1;
            }
        }
    }

    /// A log of so many kilograms burns somewhere in this cell.
    fn log(&mut self, i: usize, least: f32, most: f32) {
        let c = &mut self.chance;
        let at = [i % SIDE, i / SIDE].map(|v| v as f32 * GAP - Land::reach() + c.between(-0.7, 0.7));
        let (wood, kg) = (nature::wood(), f64::from(c.between(least, most)));
        self.feed(at[0], at[1], wood.scale(kg / wood.mass()));
    }

    pub fn digest(&self, d: &mut Digest) {
        d.number(self.chance.clone().draw());
        for f in &self.all {
            d.number(u64::from(f.id));
            [f.x, f.z].iter().for_each(|v| d.real(*v));
            [f.heat, f.fuel.mass(), f.bed.mass()].iter().for_each(|v| d.number(v.to_bits()));
            d.number(f.held.map_or(0, |h| u64::from(h) + 1));
        }
    }
}

impl Fire {
    pub fn near(&self, x: f32, z: f32) -> f32 {
        ((self.x - x) * (self.x - x) + (self.z - z) * (self.z - z)).sqrt()
    }

    /// Lay something on. It has to dry before it burns, and that costs heat.
    pub fn lay(&mut self, more: &Lump) {
        if more.mass() > 0.0 {
            self.fuel = if self.fuel.mass() > 1e-6 { mix(&self.fuel, more) } else { *more };
        }
        let kg = self.fuel.mass();
        if kg > PILE {
            self.fuel = self.fuel.scale(PILE / kg);
        }
    }
}

/// Lets the fires burn. They are in `Shared`, with the land, because people, animals and rain meet them.
pub struct Burning;

impl Part for Burning {
    fn every(&self) -> u64 {
        MOMENT
    }
    fn turn(&mut self, shared: &mut Shared) {
        let Land { island, fires, .. } = shared.land;
        if shared.step.is_multiple_of(DAY_STEPS) {
            fires.day(island);
        }
        fires.moment(island);
    }
    fn digest(&self, _: &mut Digest) {}
}
