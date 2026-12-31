//! The laws of matter for every lump that is hot, wet or changing. Cold ground only gets a look now and then.

use super::{Slice, CHEM};
use crate::matter::{pass, Air, Block, Lump};

/// Cold matter gets one turn in this many, and ages as much in it.
const SLEEPY: u64 = 40;
/// Kilojoules that boil off a kilogram of water.
const BOIL: f64 = 2260.0;

impl Slice {
    pub(super) fn change(&mut self, hours: f64) {
        self.lit = 0;
        for i in 0..self.matter.len() {
            let Some(mut t) = self.matter[i] else { continue };
            let hot = self.heat[i] > 45.0 || self.burn[i] > 0.0;
            if !hot && !(self.tick / CHEM + i as u64).is_multiple_of(SLEEPY) {
                continue;
            }
            t[Block::Ember] += std::mem::take(&mut self.owed[i]).max(0.0);
            let hours = if hot { hours } else { hours * SLEEPY as f64 };
            let near: Vec<usize> = self.near(i).into_iter().flatten().filter(|j| self.open[*j]).collect();
            // Matter that lets no air in is reached from outside, a little worse.
            let own = if self.open[i] { self.breath[i] } else { 0.0 };
            let air = if self.open[i] { own } else { near.iter().fold(own, |a, j| a.max(self.breath[*j] * 0.9)) };
            let speed = (self.right[i] * self.right[i] + self.up[i] * self.up[i]).sqrt();
            let (before, wet) = (self.heat[i], t.wet);
            t.heat = before;
            let env = Air {
                heat: before,
                air,
                damp: self.sky.damp,
                dunk: false,
                draught: 1.0 + 4.0 * speed.sqrt(),
            };
            let out = pass(&mut t, &env, hours, &self.ways);
            self.heat[i] = t.heat;
            if t.wet < wet {
                let gone = wet - t.wet;
                if before >= 100.0 {
                    let cooled = before - gone * BOIL / self.looks[i].cap;
                    self.heat[i] = cooled.max(if t.wet > 0.0 { 100.0 } else { 60.0 });
                }
                near.iter().for_each(|j| self.steam[*j] += gone * 4.0 / near.len() as f64);
            }
            self.seen.0 |= out.signs.0;
            let seconds = hours * 3600.0;
            let open = f64::from(u8::from(self.open[i]));
            self.fume[i] = open * out.fume / seconds;
            self.burn[i] = open * (out.heat / 33.0).max(0.0) / seconds;
            self.owed[i] = self.burn[i] * seconds;
            self.matter[i] = Some(t);
            if let Some(bead) = out.bead {
                self.give(i, bead);
            }
            if t.mass() < 0.03 {
                self.set(i, None);
            } else {
                self.look(i);
            }
        }
    }

    /// Molten metal runs into the nearest free cell below or beside, or trickles down between loose coals.
    /// With nowhere to go it stays where it came from.
    fn give(&mut self, i: usize, bead: Lump) {
        let (x, y) = (i % self.wide, i / self.wide);
        let mut into = i;
        for (dx, dy) in [(0, -1), (1, 0), (-1, 0), (1, 1), (-1, 1), (0, 1)] {
            let to = x.checked_add_signed(dx).zip(y.checked_add_signed(dy)).filter(|(x, y)| *x < self.wide && *y < self.high);
            let Some(j) = to.map(|(x, y)| y * self.wide + x) else { continue };
            if self.matter[j].is_none() {
                return self.set(j, Some(bead));
            }
            if dy < 1 && self.looks[j].fuel {
                into = j;
                break;
            }
        }
        if let Some(t) = &mut self.matter[into] {
            t.of.iter_mut().zip(bead.of).for_each(|(kg, more)| *kg += more);
            t.carb += bead.carb;
            self.look(into);
        }
    }
}
