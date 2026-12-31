//! One moment of one fire. How hot it gets is not written down: burning gives heat, and shining, wind, rain and wet wood take it.

use super::{Fire, HOURS};
use crate::{
    land::TALL,
    maths::pow64,
    matter::{
        hands::mix,
        laws::{pass, Air},
        Lump, Ways,
    },
    weather::island::Sky,
};

/// Below this many degrees nothing catches any more.
pub const OUT: f64 = 300.0;
/// Megajoules to boil off a kilogram of water.
const BOIL: f64 = 2.26;
/// Megajoules that fumes give when they burn as flames.
const FUMES: f64 = 14.0;
/// The moment is cut in this many parts, so that a small bed does not burn out before new fuel reaches it.
const PARTS: usize = 4;

/// Square metres that shine for a bed of so many kilograms.
fn face(kg: f64) -> f64 {
    0.12 * pow64(kg.max(1e-4), 2.0 / 3.0)
}

/// Megajoules an hour that a square metre loses at this heat: by shining, and to the wind.
fn loses(heat: f64, sky: f64, gust: f64) -> f64 {
    let k = |c: f64| {
        let t = (c + 273.0) * (c + 273.0);
        t * t
    };
    (4.5e-11 * (k(heat) - k(sky)) + (0.012 + 0.012 * gust) * (heat - sky)) * 3.6
}

impl Fire {
    pub(super) fn burn(&mut self, sky: &Sky, gust: f32, ways: &Ways) {
        let (dt, gust) = (HOURS / PARTS as f64, f64::from(gust));
        // Rain in kilograms an hour on a square metre.
        let rain = f64::from(sky.rain * TALL) * 1000.0 / 24.0;
        self.fuel.wet += rain * HOURS * 0.35 * face(self.fuel.mass());
        let (mut gave, mut smoke) = (0.0, 0.0);
        for _ in 0..PARTS {
            // The bed eats into the pile from below: the bigger the pile the more slowly, for its size.
            let kg = self.fuel.mass();
            if kg > 1e-3 {
                let warm = ((self.heat - 250.0) / 350.0).clamp(0.0, 1.0);
                let fine = 1.6 - self.fuel.weave;
                let share = (0.32 * fine * warm * dt * (1.0 + 0.4 * gust) / pow64(kg, 1.0 / 3.0)).min(1.0);
                let part = self.fuel.scale(share);
                self.fuel = self.fuel.scale(1.0 - share);
                self.bed = if self.bed.mass() > 1e-6 { mix(&self.bed, &part) } else { part };
            }
            let (kg, wet) = (self.bed.mass(), self.bed.wet + rain * dt * face(self.bed.mass()));
            self.bed.wet = wet;
            self.bed.heat = self.heat;
            let air = Air {
                heat: self.heat,
                air: 1.0,
                draught: 1.0 + 0.5 * gust,
                damp: 0.5,
                dunk: false,
            };
            let out = pass(&mut self.bed, &air, dt, ways);
            let boiled = (wet - self.bed.wet).max(0.0);
            let flames = if self.heat > 420.0 { 0.9 } else { 0.1 };
            let heat = out.heat + out.fume * FUMES * flames - boiled * BOIL;
            smoke += out.fume * (1.0 - flames) + boiled * 0.3 + out.fume * 0.05;
            gave += heat.max(0.0);
            // The heat at which it would lose as much as it gives.
            let (area, each) = (face(kg), heat / dt);
            let (mut low, mut high) = (f64::from(sky.heat), 1400.0);
            for _ in 0..12 {
                let mid = (low + high) / 2.0;
                if area * loses(mid, f64::from(sky.heat), gust) < each {
                    low = mid;
                } else {
                    high = mid;
                }
            }
            self.heat += (low - self.heat) * 0.35;
        }
        // Ash sifts down and no longer counts.
        let left = self.bed.fuel();
        if left < 0.3 * self.bed.dry() {
            self.bed = sift(&self.bed);
        }
        if self.bed.mass() < 0.004 {
            self.heat = 0.0;
        }
        self.power = (gave / HOURS / 3.6) as f32;
        self.smoke = (smoke / HOURS) as f32;
    }
}

/// Take out half of what cannot burn.
fn sift(bed: &Lump) -> Lump {
    use crate::matter::Block::{Breath, Clay, Lime, Rock, Salt};
    let mut t = *bed;
    [Rock, Clay, Lime, Salt, Breath].into_iter().for_each(|b| t[b] *= 0.5);
    t.fizz *= 0.5;
    t
}
