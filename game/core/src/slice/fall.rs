//! Gravity, water and rain. Loose earth piles up and slides, water runs down and soaks in, what nothing holds falls.

use super::{Slice, CHEM};
use crate::matter::{laws::Sign, Block, Lump};

/// Cells that water can run in one turn.
const RUN: usize = 4;

impl Slice {
    fn swap(&mut self, i: usize, j: usize) {
        self.matter.swap(i, j);
        self.looks.swap(i, j);
        self.open.swap(i, j);
        for field in [&mut self.heat, &mut self.burn, &mut self.owed, &mut self.fume] {
            field.swap(i, j);
        }
    }

    fn free(&self, i: usize) -> bool {
        self.matter[i].is_none()
    }

    /// What rests on the ground, or hangs together with something that does. Water holds nothing, sand only what lies on it.
    fn held(&self) -> Vec<bool> {
        let w = self.wide;
        let mut held = vec![false; self.matter.len()];
        let mut open: Vec<usize> = (0..w).filter(|x| !self.free(*x)).collect();
        open.iter().for_each(|i| held[*i] = true);
        while let Some(i) = open.pop() {
            for j in self.near(i).into_iter().flatten() {
                let on_top = j == i + w;
                let passes = !self.looks[i].water && !self.looks[j].water && (on_top || !self.looks[i].loose && !self.looks[j].loose);
                if !self.free(j) && !held[j] && passes {
                    held[j] = true;
                    open.push(j);
                }
            }
        }
        held
    }

    pub(super) fn fall(&mut self) {
        let (w, n) = (self.wide, self.matter.len());
        let held = self.held();
        // Left first in one turn and right first in the next, so nothing leans.
        let right = (self.tick / CHEM) & 1 == 1;
        for y in 1..self.high {
            for k in 0..w {
                let x = if right { k } else { w - 1 - k };
                let i = y * w + x;
                if self.free(i) {
                    continue;
                }
                let (look, d) = (self.looks[i], i - w);
                if look.water {
                    self.run(i, right);
                } else if self.free(d) {
                    if !held[i] || look.loose || look.fuel {
                        self.swap(i, d);
                    }
                } else if self.looks[d].full < 0.6 && (look.fuel && self.looks[d].fuel || look.loose && self.looks[d].thin) {
                    self.settle(i, d);
                } else if look.thin && self.looks[d].fuel {
                    self.swap(i, d);
                } else if self.looks[d].water {
                    if !look.loose && !held[i] {
                        self.swap(i, d);
                    }
                } else if look.loose {
                    let sides = if right { [x + 1, x.wrapping_sub(1)] } else { [x.wrapping_sub(1), x + 1] };
                    if let Some(s) = sides.into_iter().find(|s| *s < w && self.free(d - x + s) && self.free(i - x + s)) {
                        self.swap(i, d - x + s);
                    }
                }
            }
        }
        debug_assert_eq!(n, self.matter.len());
    }

    fn run(&mut self, mut a: usize, right: bool) {
        let w = self.wide;
        for step in 0..RUN {
            if a >= w && self.free(a - w) {
                self.swap(a, a - w);
                a -= w;
                continue;
            }
            let [l, r, ..] = self.near(a);
            let sides = if right { [r, l] } else { [l, r] };
            let Some(z) = sides.into_iter().flatten().find(|z| self.free(*z)) else { break };
            if a >= w && !self.looks[a - w].water && step > 2 {
                break;
            }
            self.swap(a, z);
            a = z;
        }
        self.wet(a);
    }

    /// Water goes into what is porous, cools what is hot, and carries salts along.
    fn wet(&mut self, a: usize) {
        let Some(mut t) = self.matter[a] else { return };
        let [l, r, d, u] = self.near(a);
        for j in [d, l, r, u].into_iter().flatten() {
            let Some(mut q) = self.matter[j].filter(|_| !self.looks[j].water) else { continue };
            let look = self.looks[j];
            let room = look.room - q.wet;
            if self.heat[j] > 100.0 && t.wet > 0.0 {
                let g = t.wet.min((self.heat[j] - 95.0) * look.cap / 2600.0).min(0.4);
                t.wet -= g;
                self.heat[j] -= g * 2600.0 / look.cap;
                self.seen.add(Sign::Hiss);
                self.steam[a] += g * 3.0;
                if let Some(u) = u {
                    self.steam[u] += g * 3.0;
                }
            } else if room > 0.005 {
                let g = t.wet.min(room).min(0.05);
                t.wet -= g;
                q.wet += g;
                self.matter[j] = Some(q);
                self.look(j);
            } else if look.pores > 0.3 && q[Block::Salt] > 0.005 {
                let g = q[Block::Salt] * 0.02;
                q[Block::Salt] -= g;
                t[Block::Salt] += g;
                self.matter[j] = Some(q);
                self.seen.add(Sign::Leach);
            }
        }
        self.matter[a] = Some(t);
        if t.mass() < 0.02 {
            self.set(a, None);
        }
    }

    /// Burnt-down coals make room, and what lies on top settles into it, heat and all.
    fn settle(&mut self, i: usize, d: usize) {
        let (Some(a), Some(mut b)) = (self.matter[i], self.matter[d]) else { return };
        let share = ((1.0 - self.looks[d].full) / self.looks[i].full.max(1e-6)).clamp(0.0, 1.0);
        let add = a.scale(share);
        let (more, had) = (add.dry(), b.dry());
        let (cap, moved) = (self.looks[d].cap, self.looks[i].cap * share);
        self.heat[d] = (self.heat[d] * cap + self.heat[i] * moved) / (cap + moved);
        b.of.iter_mut().zip(add.of).for_each(|(kg, x)| *kg += x);
        b.wet += add.wet;
        b.fizz += add.fizz;
        b.carb += add.carb;
        let mean = |x: f64, y: f64| (x * had + y * more) / (had + more).max(1e-12);
        b = Lump {
            weave: mean(b.weave, a.weave),
            bond: mean(b.bond, a.bond),
            grain: mean(b.grain, a.grain),
            cooked: mean(b.cooked, a.cooked),
            foul: mean(b.foul, a.foul),
            sour: mean(b.sour, a.sour),
            ..b
        };
        self.matter[d] = Some(b);
        for field in [&mut self.fume, &mut self.burn, &mut self.owed] {
            field[d] += field[i] * share;
            field[i] *= 1.0 - share;
        }
        self.look(d);
        if share > 0.97 {
            self.set(i, None);
        } else {
            self.matter[i] = Some(a.scale(1.0 - share));
            self.look(i);
        }
    }

    pub(super) fn rain(&mut self) {
        let (w, top) = (self.wide, (self.high - 1) * self.wide);
        for k in 0..(w as f64 * self.sky.rain).ceil() as u64 {
            let i = top + ((self.tick * 7 + k * 13) % w as u64) as usize;
            if self.free(i) {
                let drop = Lump {
                    wet: 0.12,
                    bond: 0.0,
                    grain: 0.0,
                    ..Lump::default()
                };
                self.set(i, Some(drop));
            }
        }
    }
}
