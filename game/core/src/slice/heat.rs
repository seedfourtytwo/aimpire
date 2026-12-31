//! Burning, shining and creeping heat.

use super::{Slice, CELL, DT, FAST, GAS_CAP, OX};

/// Kilograms of breath that one kilogram of ember or fumes takes, and the kilojoules it gives.
const TAKES: f64 = 2.6;
const GIVES: f64 = 33000.0;
/// Kilowatts per square metre and degree to the fourth, for things that shine well but not perfectly.
const SHINE: f64 = 5.67e-11 * 0.85;
/// Square metres that shine in each of the eight ways: the four sides of a cell.
const FACE: f64 = CELL * CELL * 4.0 / 8.0;
const RAYS: [(isize, isize); 8] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)];
/// Share of the difference that a cell of air gives a wall in one tick: about 20 watts per square metre and degree.
const TOUCH: f64 = 0.015;
/// How many cells far something shines.
const FAR: usize = 14;

fn shines(degrees: f64) -> f64 {
    let k = (degrees + 273.0) * (degrees + 273.0);
    SHINE * k * k * FACE
}

impl Slice {
    /// Fire feeds heat to the air and to the fuel and uses up breath. Heated wood gives off fumes: with breath and heat they
    /// are the flames, without they are the smoke. Coals burn at their surface and keep more of the heat. Short of breath,
    /// fire burns badly and part of the heat leaves with the smoke. Air and matter warm each other wherever they touch.
    pub(super) fn trade(&mut self) {
        for i in 0..self.matter.len() {
            let Some(t) = &self.matter[i] else { continue };
            let (look, wet) = (self.looks[i], t.wet);
            if self.open[i] {
                self.burn_in(i);
                let gap = self.gas[i] - self.heat[i];
                let most = gap.abs() * 0.45;
                let g = (gap * 0.001 * DT / GAS_CAP).clamp(-most, most);
                self.gas[i] -= g;
                self.heat[i] += g * GAS_CAP * FAST / look.cap;
            } else {
                for j in self.near(i).into_iter().flatten().filter(|j| self.open[*j]) {
                    let g = (self.gas[j] - self.heat[i]) * TOUCH;
                    self.gas[j] -= g;
                    self.heat[i] += g * GAS_CAP * FAST / look.cap;
                    if look.water || wet > 0.2 {
                        self.steam[j] += 0.00002 * self.heat[i].max(0.0);
                    }
                }
            }
        }
        self.gas.iter_mut().for_each(|g| *g = g.min(1900.0));
    }

    fn burn_in(&mut self, i: usize) {
        let look = self.looks[i];
        // As much as the breath in this cell allows, and how well it burns.
        let allowed = |breath: f64| breath * OX / TAKES * 0.9 / DT;
        let well = |breath: f64| GIVES * DT * (0.4 + 0.6 * breath);
        if self.burn[i] > 0.0 {
            let e = self.burn[i].min(allowed(self.breath[i]));
            let kj = e * well(self.breath[i]);
            let into = 0.25 + 0.45 * look.coal;
            // What found no breath did not burn; `change` hands it back.
            self.owed[i] -= e * DT * FAST;
            self.breath[i] = (self.breath[i] - e * DT * TAKES / OX).max(0.0);
            self.gas[i] += kj * (1.0 - into) * 0.7 / GAS_CAP;
            self.flame[i] += kj * (1.0 - into) * 0.3 * FAST;
            self.heat[i] += kj * into * FAST / look.cap;
            self.smoke[i] += e * DT * 900.0 * (0.15 + 1.2 * (1.0 - self.breath[i]));
            self.lit += 1;
        }
        if self.fume[i] > 0.0 {
            // Fumes only catch where something is hot enough.
            let e = if self.heat[i] > 300.0 || self.gas[i] > 350.0 {
                self.fume[i].min(allowed(self.breath[i]))
            } else {
                0.0
            };
            let kj = e * well(self.breath[i]);
            self.breath[i] = (self.breath[i] - e * DT * TAKES / OX).max(0.0);
            self.gas[i] += kj * 0.5 / GAS_CAP;
            self.flame[i] += kj * 0.3 * FAST;
            self.heat[i] += kj * 0.2 * FAST / look.cap;
            self.smoke[i] += (self.fume[i] - e * 0.95) * DT * 2500.0;
        }
    }

    /// Hot things shine, and so do flames. What they shine on gets the heat, so a wall around a fire gives it back.
    pub(super) fn glow(&mut self) {
        let time = DT * 2.0 * FAST;
        for i in 0..self.matter.len() {
            let flame = std::mem::take(&mut self.flame[i]) / 8.0;
            if self.matter[i].is_none() || self.heat[i] < 180.0 && flame == 0.0 {
                continue;
            }
            let (out, cap) = (shines(self.heat[i]), self.looks[i].cap);
            for (dx, dy) in RAYS {
                let hit = self.first(i, dx, dy);
                let back = shines(hit.map_or(self.sky.heat, |j| self.heat[j]));
                let d = ((out - back) * time).clamp(-40.0 * cap, 40.0 * cap);
                if let Some(j) = hit {
                    self.heat[j] += (flame + d.max(0.0)) / self.looks[j].cap;
                }
                self.heat[i] -= d.max(0.0) / cap;
            }
        }
    }

    /// The first filled cell that way.
    fn first(&self, i: usize, dx: isize, dy: isize) -> Option<usize> {
        let (mut x, mut y) = (i % self.wide, i / self.wide);
        for _ in 0..FAR {
            x = x.checked_add_signed(dx).filter(|x| *x < self.wide)?;
            y = y.checked_add_signed(dy).filter(|y| *y < self.high)?;
            if self.matter[y * self.wide + x].is_some() {
                return Some(y * self.wide + x);
            }
        }
        None
    }

    /// Heat creeps through matter that touches, and away into the land around.
    pub(super) fn conduct(&mut self) {
        let (w, h) = (self.wide, self.high);
        for i in 0..w * h {
            if self.matter[i].is_none() {
                continue;
            }
            let (x, y) = (i % w, i / w);
            if x + 1 < w {
                self.creep(i, i + 1);
            }
            if y + 1 < h {
                self.creep(i, i + w);
            }
            if y == 0 || x == 0 || x + 1 == w {
                // The land goes on beyond the slice, and it is cold.
                let look = self.looks[i];
                self.heat[i] += (self.sky.heat - self.heat[i]) * (look.keeps * CELL * DT * FAST * 1.2 / look.cap).min(0.2);
            }
        }
    }

    fn creep(&mut self, i: usize, j: usize) {
        if self.matter[j].is_none() {
            return;
        }
        let (a, b, gap) = (self.looks[i], self.looks[j], self.heat[i] - self.heat[j]);
        let through = 2.0 / (1.0 / a.keeps + 1.0 / b.keeps) * CELL * DT * FAST * 1.2;
        // Never more than a fifth of the difference at once, for the one that warms or cools the quickest.
        let kj = (gap * through).abs().min(gap.abs() * 0.2 * a.cap.min(b.cap)) * if gap < 0.0 { -1.0 } else { 1.0 };
        self.heat[i] -= kj / a.cap;
        self.heat[j] += kj / b.cap;
    }
}
