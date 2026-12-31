//! Physical facts about an arrangement of cells: what holds, what stands, where water stays, what floats.
//! Nothing here has a name or a purpose.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const S: usize = 11;
pub const N: usize = S * S;
//                          nothing wood stone clay grass leaf bone baked charcoal
pub const WEIGHT: [f32; 9] = [0.0, 0.6, 2.6, 1.7, 0.3, 0.15, 1.4, 1.6, 0.3];
pub const PULL: [f32; 9] = [0.0, 6.0, 9.0, 1.2, 4.0, 1.5, 6.0, 3.5, 0.5];
pub const HARD: [f32; 9] = [0.0, 3.0, 8.0, 0.4, 0.2, 0.2, 6.0, 5.0, 0.2];
pub const GRIP: [f32; 9] = [0.0, 0.0, 0.0, 2.5, 4.0, 0.4, 0.0, 2.0, 0.0];
pub const LEAKS: [bool; 9] = [true, false, false, false, true, false, false, false, true];

/// Row 0 is the ground.
#[derive(Clone, Serialize, Deserialize)]
pub struct Grid {
    pub stuff: Vec<u8>,
    pub piece: Vec<u8>,
}

impl Default for Grid {
    fn default() -> Self {
        Self { stuff: vec![0; N], piece: vec![0; N] }
    }
}

pub fn at(x: usize, y: usize) -> usize {
    y * S + x
}

pub fn near(i: usize) -> impl Iterator<Item = usize> {
    let x = i % S;
    [(x > 0, i.wrapping_sub(1)), (x < S - 1, i + 1), (i >= S, i.wrapping_sub(S)), (i < N - S, i + S)]
        .into_iter()
        .filter_map(|(ok, j)| ok.then_some(j))
}

impl Grid {
    pub fn full(&self, i: usize) -> bool {
        self.stuff[i] != 0
    }
    pub fn leaks(&self, i: usize) -> bool {
        LEAKS[self.stuff[i] as usize]
    }
    pub fn cells(&self) -> usize {
        self.stuff.iter().filter(|k| **k != 0).count()
    }
    pub fn weight(&self) -> f32 {
        self.stuff.iter().map(|k| WEIGHT[*k as usize]).sum()
    }
    pub fn set(&mut self, i: usize, stuff: u8, piece: u8) {
        self.stuff[i] = stuff;
        self.piece[i] = piece;
    }
    fn take(&mut self, from: &Grid, i: usize) {
        self.set(i, from.stuff[i], from.piece[i]);
    }
    pub fn unused_piece(&self) -> u8 {
        (1..255).find(|p| !self.piece.contains(p)).unwrap_or(255)
    }
    /// How hard two touching cells hold on to each other: the stuff's own strength inside a piece, only grip between pieces.
    fn bond(&self, i: usize, j: usize) -> f32 {
        let (a, b) = (self.stuff[i] as usize, self.stuff[j] as usize);
        if self.piece[i] == self.piece[j] {
            PULL[a]
        } else {
            GRIP[a].max(GRIP[b])
        }
    }
    /// Hold it at one cell and pull: every joint weaker than the load lets go. What is left in the hand?
    pub fn held(&self, grip: usize, load: f32) -> Grid {
        let mut left = Grid::default();
        left.take(self, grip);
        let mut open = vec![grip];
        while let Some(i) = open.pop() {
            for j in near(i) {
                if self.full(j) && !left.full(j) && self.bond(i, j) >= load {
                    left.take(self, j);
                    open.push(j);
                }
            }
        }
        left
    }
    /// The leftmost cell is where the hand holds it.
    pub fn handle(&self) -> usize {
        (0..S).find_map(|x| (0..S).map(|y| at(x, y)).find(|i| self.full(*i))).unwrap_or(0)
    }
    pub fn set_down(&self) -> Grid {
        let low = (0..N).find(|i| self.full(*i)).map_or(0, |i| i / S);
        let mut down = Grid::default();
        down.stuff[..N - low * S].copy_from_slice(&self.stuff[low * S..]);
        down.piece[..N - low * S].copy_from_slice(&self.piece[low * S..]);
        down
    }
    /// Put it on the ground. A piece stays up only if it rests on something with its weight over it, or is stuck to a piece that does.
    pub fn stand(&self) -> Grid {
        let o = self.set_down();
        let mut pieces: BTreeMap<u8, Vec<usize>> = BTreeMap::new();
        for i in (0..N).filter(|i| o.full(*i)) {
            pieces.entry(o.piece[i]).or_default().push(i);
        }
        let mut ok = [false; 256];
        loop {
            let mut more = false;
            for (p, cells) in &pieces {
                if ok[*p as usize] {
                    continue;
                }
                let weight: f32 = cells.iter().map(|i| WEIGHT[o.stuff[*i] as usize]).sum();
                let middle = cells.iter().map(|i| WEIGHT[o.stuff[*i] as usize] * (i % S) as f32).sum::<f32>() / weight;
                let (mut low, mut high, mut stuck) = (f32::MAX, f32::MIN, 0.0);
                for i in cells {
                    if *i < S || (o.full(i - S) && ok[o.piece[i - S] as usize]) {
                        low = low.min((i % S) as f32);
                        high = high.max((i % S) as f32);
                    }
                    for j in near(*i) {
                        if o.full(j) && o.piece[j] != *p && ok[o.piece[j] as usize] {
                            stuck += o.bond(*i, j);
                        }
                    }
                }
                if (low - 0.6 <= middle && high + 0.6 >= middle) || stuck >= weight * 0.8 + 0.4 {
                    ok[*p as usize] = true;
                    more = true;
                }
            }
            if !more {
                break;
            }
        }
        let mut up = Grid::default();
        for i in (0..N).filter(|i| o.full(*i) && ok[o.piece[*i] as usize]) {
            up.take(&o, i);
        }
        up
    }
    /// Pour water in from above. Returns how many cells stay full and how many leaky walls touch them.
    /// `coarse` asks the same for things too big for the gaps in grass.
    pub fn keeps(&self, coarse: bool) -> (usize, usize) {
        let wall = |i: usize| self.full(i) && (coarse || !self.leaks(i));
        let mut wet = [false; N];
        let (mut count, mut open) = (0, 0);
        for y in 1..S {
            let mut x = 0;
            while x < S {
                if self.full(at(x, y)) {
                    x += 1;
                    continue;
                }
                let end = (x..S).find(|e| self.full(at(*e, y))).unwrap_or(S);
                let good = x > 0 && end < S && wall(at(x - 1, y)) && wall(at(end, y)) && (x..end).all(|q| wall(at(q, y - 1)) || wet[at(q, y - 1)]);
                if good {
                    for i in (x..end).map(|q| at(q, y)) {
                        wet[i] = true;
                        count += 1;
                        open += near(i).filter(|j| self.full(*j) && self.leaks(*j)).count();
                    }
                }
                x = end + 1;
            }
        }
        (count, open)
    }
    /// Set it on water with a load. Returns how deep it sits, how wide it is there and how much stays dry, or nothing if it sinks.
    pub fn floats(&self, load: f32) -> Option<(usize, usize, usize)> {
        let o = self.set_down();
        let need = o.weight() + load;
        let top = (0..N).rev().find(|i| o.full(*i)).map_or(0, |i| i / S + 1);
        for deep in 1..=top {
            let mut water = [false; N];
            let mut open: Vec<usize> = (0..deep).flat_map(|y| [at(0, y), at(S - 1, y)]).chain(0..S).collect();
            while let Some(i) = open.pop() {
                if i < deep * S && !water[i] && o.leaks(i) {
                    water[i] = true;
                    open.extend(near(i));
                }
            }
            let up = (0..deep * S).filter(|i| !water[*i]).count();
            if up as f32 >= need {
                let wide = ((deep - 1) * S..deep * S).filter(|i| !water[*i]).count();
                return Some((deep, wide, top - deep));
            }
        }
        None
    }
}
