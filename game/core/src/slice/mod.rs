//! A slice of the world seen from the side, where heat, air, water, fire and matter act on each other. Cells are 10 cm.
//!
//! Nothing says how hot a fire gets: that follows from how much air reaches the fuel and where the heat can go.
//! Chimneys, kilns and smothered fires are arrangements, not features.
//!
//! Air is quick and matter is slow, so the air moves in real tenths of a second while matter ages [`FAST`] times quicker.
//! Heat and breath are kept in balance between the two.
//!
//! - `air.rs`: hot air rises, cannot pile up, and takes heat, breath, smoke and steam along.
//! - `heat.rs`: burning, shining, and heat creeping through what touches.
//! - `change.rs`: the laws of matter, for every cell that is hot, wet or changing.
//! - `fall.rs`: gravity, water and rain.
//!
//! The prototype is `prototypes/world-lab/slice.js`; `tests/slice.rs` asks the same questions of this one.

mod air;
mod change;
mod fall;
mod heat;

use crate::{
    digest::Digest,
    matter::{feel, laws::Signs, Block, Feel, Lump, Ways},
};
use serde::{Deserialize, Serialize};

/// How much quicker matter ages than air moves.
pub const FAST: f64 = 25.0;
/// Seconds of air in one tick.
pub const DT: f64 = 0.1;
/// Ticks between two turns of matter's laws.
pub const CHEM: u64 = 6;
/// Hours that matter ages in one tick.
pub const TICK_HOURS: f64 = DT * FAST / 3600.0;
const CELL: f64 = 0.1;
/// Kilograms of air in a cell, and of breath in a cell of fresh air. What a cell of air needs for one more degree, in kilojoules.
const GAS: f64 = 1.2e-3;
const OX: f64 = 0.276e-3;
const GAS_CAP: f64 = GAS * 1.15;

/// What air and heat need to know of a filled cell. Worked out again whenever its matter changes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Look {
    /// Loose sticks or coals: air passes and they burn inside.
    pub fuel: bool,
    pub water: bool,
    /// Runs like sand.
    pub loose: bool,
    /// So little of it that air passes over it, such as ash. It sifts down between coals.
    pub thin: bool,
    /// How much loose pieces slow the air (Ergun's rule for pieces of 4 cm).
    drag: f64,
    /// Share of ember in the dry weight.
    coal: f64,
    /// Kilojoules for one degree.
    cap: f64,
    /// How much of the cell the fuel fills.
    full: f64,
    pores: f64,
    /// Kilograms of water it can hold.
    room: f64,
    /// How quickly heat creeps through.
    keeps: f64,
}

/// How much of a cell loose fuel fills: springy sticks lie open, coals settle close.
fn pack(t: &Lump) -> f64 {
    0.5 - 0.22 * t.weave
}

impl Look {
    fn of(t: &Lump, ways: &Ways) -> Self {
        let (f, dry) = (feel(t, ways), t.dry());
        let fuel = f.living > 0.5 && f.wetness < 0.6 && t[Block::Life] < 0.4 * dry;
        let p = (t.mass() / f.dens.max(1e-9)).min(0.6);
        let gap = 1.0 - p;
        let loose = t.bond < 0.2 && !fuel && !f.flows;
        Self {
            thin: loose && p < 0.35,
            fuel,
            water: dry < 0.03 * t.wet,
            loose,
            drag: 1.75 * p / (0.04 * gap * gap * gap),
            coal: if dry > 0.0 { t[Block::Ember] / dry } else { 0.0 },
            cap: (dry + t.wet * 4.2).max(0.05),
            full: if fuel { p / pack(t) } else { p / 0.6 },
            pores: f.soak,
            room: dry * 0.35 * f.soak,
            keeps: 0.0006 + 0.0012 * f.carries,
        }
    }
}

/// As much of a lump as fills one cell, a litre. Sticks and coals leave the rest to the air, which has to squeeze past them.
pub fn fill(t: &Lump, ways: &Ways) -> Lump {
    let f: Feel = feel(t, ways);
    t.scale(f.dens * if f.living > 0.5 { pack(t) } else { 1.0 } / t.mass())
}

/// What surrounds the slice.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sky {
    /// Degrees.
    pub heat: f64,
    /// Metres a second, coming in from the left.
    pub wind: f64,
    /// Share of the top row that gets a drop each time matter takes a turn.
    pub rain: f64,
    /// Moisture in the air, 0 to 1.
    pub damp: f64,
}

impl Default for Sky {
    fn default() -> Self {
        Self {
            heat: 15.0,
            wind: 0.0,
            rain: 0.0,
            damp: 0.5,
        }
    }
}

/// Row 0 is the ground.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Slice {
    pub wide: usize,
    pub high: usize,
    pub sky: Sky,
    ways: Ways,
    pub matter: Vec<Option<Lump>>,
    pub looks: Vec<Look>,
    /// Whether air passes: empty cells, loose fuel and thin ash.
    pub open: Vec<bool>,
    /// Degrees of the matter and of the air.
    pub heat: Vec<f64>,
    pub gas: Vec<f64>,
    /// 1 is fresh air.
    pub breath: Vec<f64>,
    pub smoke: Vec<f64>,
    pub steam: Vec<f64>,
    /// Metres a second, to the right and up.
    pub right: Vec<f64>,
    pub up: Vec<f64>,
    press: Vec<f64>,
    /// Kilograms of ember and of fumes that want to burn each second, and what has not yet found breath.
    burn: Vec<f64>,
    fume: Vec<f64>,
    owed: Vec<f64>,
    /// Kilojoules that flames are about to shine out.
    pub flame: Vec<f64>,
    pub tick: u64,
    /// Cells that burnt since matter's last turn.
    pub lit: u32,
    /// Everything a watcher could have noticed so far.
    pub seen: Signs,
}

impl Slice {
    pub fn new(wide: usize, high: usize, sky: Sky, ways: Ways) -> Self {
        let n = wide * high;
        let all = |v: f64| vec![v; n];
        Self {
            wide,
            high,
            sky,
            ways,
            matter: vec![None; n],
            looks: vec![Look::default(); n],
            open: vec![true; n],
            heat: all(sky.heat),
            gas: all(sky.heat),
            breath: all(1.0),
            smoke: all(0.0),
            steam: all(0.0),
            right: all(0.0),
            up: all(0.0),
            press: all(0.0),
            burn: all(0.0),
            fume: all(0.0),
            owed: all(0.0),
            flame: all(0.0),
            tick: 0,
            lit: 0,
            seen: Signs::default(),
        }
    }

    /// One tenth of a second of air, and `FAST` times as much for matter.
    pub fn pass(&mut self) {
        self.tick += 1;
        if self.tick.is_multiple_of(CHEM) {
            self.change(CHEM as f64 * TICK_HOURS);
            self.fall();
            self.rain();
        }
        self.rise();
        self.squeeze();
        self.carry();
        self.trade();
        if self.tick.is_multiple_of(2) {
            self.glow();
        }
        self.conduct();
    }

    /// Hours that have passed for matter.
    pub fn hours(&self) -> f64 {
        self.tick as f64 * TICK_HOURS
    }

    /// Put something in a cell, or take away what is there.
    pub fn set(&mut self, i: usize, t: Option<Lump>) {
        self.matter[i] = t;
        match t {
            Some(t) => {
                self.heat[i] = t.heat;
                self.look(i);
            }
            None => {
                self.open[i] = true;
                (self.burn[i], self.fume[i], self.owed[i]) = (0.0, 0.0, 0.0);
            }
        }
    }

    fn look(&mut self, i: usize) {
        if let Some(t) = &self.matter[i] {
            self.looks[i] = Look::of(t, &self.ways);
            self.open[i] = self.looks[i].fuel || self.looks[i].thin;
        }
    }

    /// Left, right, below and above.
    fn near(&self, i: usize) -> [Option<usize>; 4] {
        let (x, w) = (i % self.wide, self.wide);
        [(x > 0).then(|| i - 1), (x + 1 < w).then_some(i + 1), i.checked_sub(w), (i + w < self.matter.len()).then_some(i + w)]
    }

    /// Kilojoules that would have to go for this cell to be as cold as the air outside.
    pub fn warmth(&self, i: usize) -> f64 {
        (self.heat[i] - self.sky.heat) * if self.matter[i].is_some() { self.looks[i].cap } else { 0.0 }
    }

    pub fn digest(&self, digest: &mut Digest) {
        digest.number(self.tick);
        for v in [self.sky.heat, self.sky.wind, self.sky.rain, self.sky.damp] {
            digest.number(v.to_bits());
        }
        for t in &self.matter {
            match t {
                Some(t) => t.digest(digest),
                None => digest.number(0),
            }
        }
        for field in [
            &self.heat,
            &self.gas,
            &self.breath,
            &self.smoke,
            &self.steam,
            &self.right,
            &self.up,
            &self.press,
            &self.burn,
            &self.fume,
            &self.owed,
            &self.flame,
        ] {
            field.iter().for_each(|v| digest.number(v.to_bits()));
        }
    }
}
