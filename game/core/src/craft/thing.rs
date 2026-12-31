//! An arrangement of cells, and physical facts about it: what holds, what stands, where water stays, what floats.
//! Nothing here has a name or a purpose. It came from `prototypes/open-workshop`; the numbers now come from real matter.

use super::Kind;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Cells along one side, seen from the side. A cell is ten centimetres.
pub const S: usize = 11;
pub const N: usize = S * S;
/// How many different stuffs one thing may have.
pub const KINDS: usize = 8;

/// Row 0 is the ground.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Thing {
    /// For each cell: 0 for nothing, or one more than its place in `kinds`.
    pub stuff: Vec<u8>,
    pub piece: Vec<u8>,
    pub kinds: Vec<Kind>,
}

impl Default for Thing {
    fn default() -> Self {
        Self {
            stuff: vec![0; N],
            piece: vec![0; N],
            kinds: vec![],
        }
    }
}

pub fn spot(x: usize, y: usize) -> usize {
    y * S + x
}

pub fn near(i: usize) -> impl Iterator<Item = usize> {
    let x = i % S;
    [(x > 0, i.wrapping_sub(1)), (x < S - 1, i + 1), (i >= S, i.wrapping_sub(S)), (i < N - S, i + S)]
        .into_iter()
        .filter_map(|(ok, j)| ok.then_some(j))
}

impl Thing {
    pub fn at(&self, i: usize) -> Option<&Kind> {
        self.kinds.get((self.stuff[i] as usize).wrapping_sub(1))
    }
    /// The same stuffs, nowhere yet.
    fn empty(&self) -> Self {
        Self {
            kinds: self.kinds.clone(),
            ..Self::default()
        }
    }
    /// The number cells use for this stuff here, adding it if it is new.
    pub fn number(&mut self, kind: &Kind) -> u8 {
        let i = self.kinds.iter().position(|k| k == kind).unwrap_or_else(|| {
            self.kinds.push(kind.clone());
            self.kinds.len() - 1
        });
        i as u8 + 1
    }
    /// Forget stuffs that no cell has.
    pub fn tidy(&mut self) {
        let old = std::mem::take(&mut self.kinds);
        let mut new = vec![0u8; old.len() + 1];
        for (i, kind) in old.into_iter().enumerate() {
            if self.stuff.contains(&(i as u8 + 1)) {
                self.kinds.push(kind);
                new[i + 1] = self.kinds.len() as u8;
            }
        }
        self.stuff.iter_mut().for_each(|s| *s = new[*s as usize]);
    }
    pub fn full(&self, i: usize) -> bool {
        self.stuff[i] != 0
    }
    pub fn leaks(&self, i: usize) -> bool {
        self.at(i).is_none_or(|k| k.leaks)
    }
    pub fn cells(&self) -> usize {
        self.stuff.iter().filter(|k| **k != 0).count()
    }
    pub fn weigh(&self, i: usize) -> f32 {
        self.at(i).map_or(0.0, |k| k.weight)
    }
    pub fn weight(&self) -> f32 {
        (0..N).filter_map(|i| self.at(i)).map(|k| k.weight).sum()
    }
    pub fn set(&mut self, i: usize, stuff: u8, piece: u8) {
        self.stuff[i] = stuff;
        self.piece[i] = piece;
    }
    fn take(&mut self, from: &Thing, i: usize) {
        self.set(i, from.stuff[i], from.piece[i]);
    }
    pub fn unused_piece(&self) -> u8 {
        (1..255).find(|p| !self.piece.contains(p)).unwrap_or(255)
    }
    /// How hard two touching cells hold on to each other: the stuff's own strength inside a piece, only grip between pieces.
    fn bond(&self, i: usize, j: usize, wet: bool) -> f32 {
        let (Some(a), Some(b)) = (self.at(i), self.at(j)) else { return 0.0 };
        match (self.piece[i] == self.piece[j], wet) {
            (true, false) => a.pull.min(b.pull),
            (true, true) => a.pull_wet.min(b.pull_wet),
            // Mud and glue that water softens let go in it.
            (false, true) if a.pull_wet < a.pull * 0.6 || b.pull_wet < b.pull * 0.6 => 0.0,
            (false, _) => a.grip.max(b.grip),
        }
    }
    /// Hold it at one cell and pull: every joint weaker than the load lets go. What is left in the hand?
    pub fn held(&self, grip: usize, load: f32, wet: bool) -> Thing {
        let mut left = self.empty();
        left.take(self, grip);
        let mut open = vec![grip];
        while let Some(i) = open.pop() {
            for j in near(i) {
                if self.full(j) && !left.full(j) && self.bond(i, j, wet) >= load {
                    left.take(self, j);
                    open.push(j);
                }
            }
        }
        left
    }
    /// The leftmost cell is where the hand holds it.
    pub fn handle(&self) -> usize {
        (0..S).find_map(|x| (0..S).map(|y| spot(x, y)).find(|i| self.full(*i))).unwrap_or(0)
    }
    pub fn set_down(&self) -> Thing {
        let low = (0..N).find(|i| self.full(*i)).map_or(0, |i| i / S);
        let mut down = self.empty();
        down.stuff[..N - low * S].copy_from_slice(&self.stuff[low * S..]);
        down.piece[..N - low * S].copy_from_slice(&self.piece[low * S..]);
        down
    }
    /// Put it on the ground. A piece stays up only if it rests on something with its weight over it, or is stuck to a piece that does.
    /// Soft stuff is squashed flat by what lies on it. `load` is the weight of someone on top, spreading out further down.
    pub fn stand(&self, load: f32) -> Thing {
        let mut o = self.set_down();
        for x in 0..S {
            let mut over = load;
            for i in (0..S).rev().map(|y| spot(x, y)) {
                let Some((weight, hard)) = o.at(i).map(|k| (k.weight, k.hard)) else {
                    over = load;
                    continue;
                };
                if over > hard * 40.0 {
                    o.set(i, 0, 0);
                }
                over = over * 0.9 + weight;
            }
        }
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
                let weight: f32 = cells.iter().map(|i| o.weigh(*i)).sum();
                let middle = cells.iter().map(|i| o.weigh(*i) * (i % S) as f32).sum::<f32>() / weight;
                let (mut low, mut high, mut stuck) = (f32::MAX, f32::MIN, 0.0);
                for i in cells {
                    if *i < S || (o.full(i - S) && ok[o.piece[i - S] as usize]) {
                        low = low.min((i % S) as f32);
                        high = high.max((i % S) as f32);
                    }
                    for j in near(*i) {
                        if o.full(j) && o.piece[j] != *p && ok[o.piece[j] as usize] {
                            stuck += o.bond(*i, j, false);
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
        let mut up = self.empty();
        for i in (0..N).filter(|i| o.full(*i) && ok[o.piece[*i] as usize]) {
            up.take(&o, i);
        }
        up
    }
    /// Every group of cells that touch, lowest first.
    fn groups(&self) -> Vec<Vec<usize>> {
        let mut seen = [false; N];
        let mut all = vec![];
        for start in 0..N {
            if seen[start] || !self.full(start) {
                continue;
            }
            seen[start] = true;
            let (mut group, mut next) = (vec![start], 0);
            while next < group.len() {
                for j in near(group[next]).filter(|j| self.full(*j)) {
                    if !std::mem::replace(&mut seen[j], true) {
                        group.push(j);
                    }
                }
                next += 1;
            }
            all.push(group);
        }
        all
    }
    /// What hangs on nothing falls, until it lies on the rest or as low as the lowest of it.
    pub fn fall(&mut self) {
        loop {
            let groups = self.groups();
            if groups.len() < 2 {
                return;
            }
            let floor = groups[0][0] / S;
            let mut fell = false;
            for mut group in groups {
                if group.iter().any(|i| i / S <= floor) {
                    continue;
                }
                // From below, so that no cell lands on one of its own that has yet to move.
                group.sort_unstable();
                while group.iter().all(|i| i / S > floor && (!self.full(i - S) || group.binary_search(&(i - S)).is_ok())) {
                    for i in &mut group {
                        let (stuff, piece) = (self.stuff[*i], self.piece[*i]);
                        self.set(*i, 0, 0);
                        *i -= S;
                        self.set(*i, stuff, piece);
                    }
                    fell = true;
                }
            }
            if !fell {
                return;
            }
        }
    }
    /// What does not tip over: every group of touching cells needs its weight over its own feet.
    /// Not asked of things to climb, as those lean on the tree.
    pub fn upright(&self) -> Thing {
        let mut up = self.empty();
        for group in self.groups() {
            let weight: f32 = group.iter().map(|i| self.weigh(*i)).sum();
            let middle = group.iter().map(|i| self.weigh(*i) * (i % S) as f32).sum::<f32>() / weight;
            let feet = || group.iter().filter(|i| **i < S).map(|i| (i % S) as f32);
            let (low, high) = (feet().fold(f32::MAX, f32::min), feet().fold(f32::MIN, f32::max));
            if low - 0.6 <= middle && middle <= high + 0.6 {
                group.iter().for_each(|i| up.take(self, *i));
            }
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
                if self.full(spot(x, y)) {
                    x += 1;
                    continue;
                }
                let end = (x..S).find(|e| self.full(spot(*e, y))).unwrap_or(S);
                let good = x > 0 && end < S && wall(spot(x - 1, y)) && wall(spot(end, y)) && (x..end).all(|q| wall(spot(q, y - 1)) || wet[spot(q, y - 1)]);
                if good {
                    for i in (x..end).map(|q| spot(q, y)) {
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
            let mut open: Vec<usize> = (0..deep).flat_map(|y| [spot(0, y), spot(S - 1, y)]).chain(0..S).collect();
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
