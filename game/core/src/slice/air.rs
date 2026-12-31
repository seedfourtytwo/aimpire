//! How air moves, and what it takes along.

use super::{Slice, CELL, DT};

/// Rounds of evening out the pressure in one tick.
const ROUNDS: usize = 24;
/// How strongly still air mixes with its neighbours.
const MIX: f64 = 0.035;
/// The most of a cell's air that may cross one side at once.
const MOST: f64 = 0.24;

impl Slice {
    /// Hot air rises. Loose fuel slows it.
    pub(super) fn rise(&mut self) {
        for i in 0..self.matter.len() {
            if !self.open[i] {
                (self.right[i], self.up[i]) = (0.0, 0.0);
                continue;
            }
            self.up[i] += DT * 9.81 * (self.gas[i] - self.sky.heat) / (self.sky.heat + 273.0) * 0.8;
            let speed = (self.right[i] * self.right[i] + self.up[i] * self.up[i]).sqrt();
            let drag = if self.matter[i].is_some() { self.looks[i].drag } else { 1.2 };
            let slow = 1.0 / (1.0 + drag * speed * DT) * if speed > 4.0 { 4.0 / speed } else { 1.0 };
            self.right[i] *= slow;
            self.up[i] *= slow;
        }
        for y in 0..self.high {
            if self.open[y * self.wide] {
                self.right[y * self.wide] = self.sky.wind * (y as f64 / 6.0).min(1.0);
            }
        }
    }

    /// Air cannot pile up: what flows in must flow out.
    pub(super) fn squeeze(&mut self) {
        let (w, h) = (self.wide, self.high);
        let mut excess = vec![0.0; w * h];
        for y in 0..h {
            for x in 0..w {
                let i = y * w + x;
                if !self.open[i] {
                    continue;
                }
                let (u, v) = (self.right[i], self.up[i]);
                let past = |go: bool, j: usize, field: &[f64], own: f64, edge: f64| match go {
                    true if self.open[j] => field[j],
                    true => -own,
                    false => edge,
                };
                let r = past(x + 1 < w, i + 1, &self.right, u, u);
                let l = past(x > 0, i.wrapping_sub(1), &self.right, u, self.sky.wind);
                let t = past(y + 1 < h, i + w, &self.up, v, v);
                let b = past(y > 0, i.wrapping_sub(w), &self.up, v, -v);
                excess[i] = 0.5 * (r - l + t - b);
                self.press[i] *= 0.9;
            }
        }
        for _ in 0..ROUNDS {
            for colour in 0..2 {
                for y in 0..h {
                    for x in ((y + colour) & 1..w).step_by(2) {
                        let i = y * w + x;
                        if self.open[i] {
                            let (r, l, t, b) = self.press_around(x, y);
                            let a = self.press[i];
                            self.press[i] = a + 1.6 * ((r + l + t + b - excess[i]) * 0.25 - a);
                        }
                    }
                }
            }
        }
        for y in 0..h {
            for x in 0..w {
                let i = y * w + x;
                if !self.open[i] {
                    continue;
                }
                let (r, l, t, b) = self.press_around(x, y);
                let (mut u, mut v) = (self.right[i] - 0.5 * (r - l), self.up[i] - 0.5 * (t - b));
                if x + 1 < w && !self.open[i + 1] && u > 0.0 || x > 0 && !self.open[i - 1] && u < 0.0 {
                    u = 0.0;
                }
                if y + 1 < h && !self.open[i + w] && v > 0.0 || (y == 0 || !self.open[i - w]) && v < 0.0 {
                    v = 0.0;
                }
                (self.right[i], self.up[i]) = (u, v);
            }
        }
    }

    /// Pressure right, left, above and below. Walls give back the cell's own; the open sky has none.
    #[inline]
    fn press_around(&self, x: usize, y: usize) -> (f64, f64, f64, f64) {
        let (w, i) = (self.wide, y * self.wide + x);
        let (p, a) = (&self.press, self.press[i]);
        let at = |j: usize| if self.open[j] { p[j] } else { a };
        (
            if x + 1 < w { at(i + 1) } else { 0.0 },
            if x > 0 { at(i - 1) } else { 0.0 },
            if y + 1 < self.high { at(i + w) } else { 0.0 },
            if y > 0 { at(i - w) } else { a },
        )
    }

    /// Each cell trades with its neighbours by how much air crosses the side between them, so nothing is lost.
    pub(super) fn carry(&mut self) {
        let top = self.right.iter().chain(&self.up).fold(0.0f64, |m, v| m.max(v.abs()));
        let parts = (top * DT / CELL / MOST).ceil().clamp(1.0, 10.0);
        for _ in 0..parts as usize {
            self.carry_part(parts);
        }
    }

    fn carry_part(&mut self, parts: f64) {
        let (w, h, n) = (self.wide, self.high, self.matter.len());
        let (k, mix, rim) = (DT / CELL * 0.5 / parts, MIX / parts, 0.1 / parts);
        let outside = [self.sky.heat, 1.0, 0.0, self.sky.damp * 0.01];
        // Heat, breath, smoke, steam, and the air itself.
        let mut gain = vec![[0.0f64; 5]; n];
        let (u, v, open) = (&self.right, &self.up, &self.open);
        let has = |i: usize| [self.gas[i], self.breath[i], self.smoke[i], self.steam[i]];
        let cap = |f: f64| f.clamp(-MOST, MOST);
        let side = |gain: &mut [[f64; 5]], i: usize, j: usize, f: f64| {
            let (a, b) = (has(i), has(j));
            for q in 0..4 {
                let c = if f > 0.0 { a[q] } else { b[q] } * f + (a[q] - b[q]) * mix;
                gain[i][q] -= c;
                gain[j][q] += c;
            }
            gain[i][4] -= f;
            gain[j][4] += f;
        };
        // `f` is what comes in over the rim.
        let edge = |gain: &mut [[f64; 5]], i: usize, f: f64| {
            let a = has(i);
            for q in 0..4 {
                gain[i][q] += if f > 0.0 { outside[q] } else { a[q] } * f + (outside[q] - a[q]) * rim;
            }
            gain[i][4] += f;
        };
        for y in 0..h {
            for x in 0..w {
                let i = y * w + x;
                if !open[i] {
                    continue;
                }
                if x + 1 == w {
                    edge(&mut gain, i, -cap(u[i] * 2.0 * k));
                } else if open[i + 1] {
                    side(&mut gain, i, i + 1, cap((u[i] + u[i + 1]) * k));
                }
                if x == 0 {
                    edge(&mut gain, i, cap(u[i] * 2.0 * k));
                }
                if y + 1 == h {
                    edge(&mut gain, i, -cap(v[i] * 2.0 * k));
                } else if open[i + w] {
                    side(&mut gain, i, i + w, cap((v[i] + v[i + w]) * k));
                }
            }
        }
        for (i, g) in gain.iter().enumerate().filter(|(i, _)| self.open[*i]) {
            for (q, field) in [&mut self.gas, &mut self.breath, &mut self.smoke, &mut self.steam].into_iter().enumerate() {
                field[i] = (field[i] + g[q] - field[i] * g[4]).max(0.0);
            }
        }
    }
}
