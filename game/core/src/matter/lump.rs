//! A lump of anything. Shape is not kept here: an object is a grid of cells that each point at a lump.

use super::blocks::{Block, Ways, ABOUT, COUNT, EARTHS, METALS};
use crate::digest::Digest;
use serde::{Deserialize, Serialize};

/// Standing in for "never melts".
pub const NEVER: f64 = 9999.0;

pub fn clamp(v: f64) -> f64 {
    v.clamp(0.0, 1.0)
}
/// From 0 at `a` to 1 at `b`.
pub fn ramp(v: f64, a: f64, b: f64) -> f64 {
    clamp((v - a) / (b - a))
}
/// The share of a change that happens in `dt` hours at `rate` per hour.
pub fn ease(rate: f64, dt: f64) -> f64 {
    1.0 - crate::maths::exp64(-rate * dt)
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Lump {
    /// Kilograms of each block, in the order of [`Block`].
    pub of: [f64; COUNT],
    /// Kilograms of free water.
    pub wet: f64,
    /// Kilograms of gas locked in lime.
    pub fizz: f64,
    /// Kilograms of ember dissolved in grey metal. Also counted as ember.
    pub carb: f64,
    /// Degrees Celsius.
    pub heat: f64,
    /// Grown fibre, 0 to 1.
    pub weave: f64,
    /// 0 loose, 1 solid.
    pub bond: f64,
    /// 0 fine, 1 coarse.
    pub grain: f64,
    pub cooked: f64,
    pub foul: f64,
    pub sour: f64,
    /// Cooled fast.
    pub chill: f64,
    pub molten: bool,
}

impl Default for Lump {
    fn default() -> Self {
        Self {
            of: [0.0; COUNT],
            wet: 0.0,
            fizz: 0.0,
            carb: 0.0,
            heat: 15.0,
            weave: 0.0,
            bond: 1.0,
            grain: 0.5,
            cooked: 0.0,
            foul: 0.0,
            sour: 0.0,
            chill: 0.0,
            molten: false,
        }
    }
}

impl std::ops::Index<Block> for Lump {
    type Output = f64;
    fn index(&self, b: Block) -> &f64 {
        &self.of[b as usize]
    }
}
impl std::ops::IndexMut<Block> for Lump {
    fn index_mut(&mut self, b: Block) -> &mut f64 {
        &mut self.of[b as usize]
    }
}

/// A lump split into what behaves as one: earths, bare metal, metal bound with breath, and living stuff.
pub struct Parts {
    pub bare: [f64; COUNT],
    pub bound: [f64; COUNT],
    pub metal: f64,
    pub oxide: f64,
    pub ember: f64,
    pub organic: f64,
    pub mineral: f64,
    pub all: f64,
}

impl Lump {
    pub fn new(mix: &[(Block, f64)]) -> Self {
        let mut t = Self::default();
        mix.iter().for_each(|(b, kg)| t[*b] = *kg);
        t
    }
    /// Kilograms without free water.
    pub fn dry(&self) -> f64 {
        self.of.iter().fold(self.fizz, |sum, kg| sum + kg)
    }
    pub fn mass(&self) -> f64 {
        self.dry() + self.wet
    }
    pub fn fuel(&self) -> f64 {
        self[Block::Ember] + self[Block::Slick] + self[Block::Life]
    }
    pub fn scale(mut self, by: f64) -> Self {
        self.of.iter_mut().for_each(|kg| *kg *= by);
        self.wet *= by;
        self.fizz *= by;
        self.carb *= by;
        self
    }

    pub fn parts(&self) -> Parts {
        let (mut bare, mut bound) = ([0.0; COUNT], [0.0; COUNT]);
        let (mut breath, mut metal, mut oxide) = (self[Block::Breath], self.carb, 0.0);
        for m in &METALS {
            let i = m.block as usize;
            bound[i] = self.of[i].min(breath / m.hold);
            bare[i] = self.of[i] - bound[i];
            breath = (breath - bound[i] * m.hold).max(0.0);
            metal += bare[i];
            oxide += bound[i];
        }
        oxide += self[Block::Breath];
        let earth = EARTHS.iter().fold(self.fizz, |sum, (b, _)| sum + self[*b]);
        let ember = (self[Block::Ember] - self.carb).max(0.0);
        let organic = ember + self[Block::Slick] + self[Block::Life];
        Parts {
            bare,
            bound,
            metal,
            oxide,
            ember,
            organic,
            mineral: earth + oxide,
            all: earth + oxide + metal + organic + self[Block::Water],
        }
    }

    /// Where the earths in it start to flow. Mixtures melt lower than their parts.
    pub fn earth_melt(&self, ways: &Ways, p: &Parts) -> f64 {
        let (mut kg, mut heat) = (p.oxide, p.oxide * 1450.0);
        for (b, _) in EARTHS {
            kg += self[b];
            heat += self[b] * ABOUT[b as usize].melt;
        }
        if kg <= 1e-12 {
            return NEVER;
        }
        heat /= kg;
        for f in &ways.flux {
            heat -= f.pull * (self[f.a] / kg) * (f.b.map_or(p.oxide, |b| self[b]) / kg);
        }
        heat.max(720.0)
    }

    /// Where the bare metal in it starts to flow.
    pub fn metal_melt(&self, ways: &Ways, p: &Parts) -> f64 {
        let kg = p.metal - self.carb;
        if kg <= 1e-12 {
            return NEVER;
        }
        let bare = |b: Block| p.bare[b as usize];
        let mut heat = METALS.iter().fold(0.0, |sum, m| sum + bare(m.block) / kg * ABOUT[m.block as usize].melt);
        for a in &ways.alloy {
            heat -= a.drop * bare(a.a) / kg * bare(a.b) / kg;
        }
        let grey = bare(Block::Grey);
        if grey > 0.0 {
            heat -= grey / kg * (self.carb / grey).min(0.045) * 8800.0;
        }
        heat.max(200.0)
    }

    pub fn digest(&self, digest: &mut Digest) {
        self.of.iter().for_each(|kg| digest.number(kg.to_bits()));
        let rest = [
            self.wet,
            self.fizz,
            self.carb,
            self.heat,
            self.weave,
            self.bond,
            self.grain,
            self.cooked,
            self.foul,
            self.sour,
            self.chill,
        ];
        rest.iter().for_each(|v| digest.number(v.to_bits()));
        digest.number(u64::from(self.molten));
    }
}
