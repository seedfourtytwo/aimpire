//! What is left of meals: fishbones, bones, root tops, fruit stones and husks, thrown on heaps at the edge of a home.
//!
//! A heap is nobody's plan. Scraps land where scraps of that kind lie already, or else on the side the food came from. Air gets at the
//! outside only, so a heap rots from there: a small one is gone in weeks, a large one lasts about a year. When a people moves on or dies
//! out, its heaps stay behind and tell what it lived on.

use super::{body::far, ground::cell, ground::middle, People};
use crate::{digest::Digest, land::Land};
use serde::{Deserialize, Serialize};

/// The kinds of scraps. The page draws them by this number, so new ones go at the end.
pub const KINDS: usize = 5;
pub const BONES: usize = 1;
/// How fast the outside of a heap of each kind rots: units a day for a heap of one unit. Bones last, fruit does not.
const ROTS: [f32; KINDS] = [0.2, 0.14, 0.5, 0.7, 0.3];
/// Metres from the middle of a home at which scraps are thrown, and how far from it an old heap is still used.
const EDGE: f32 = 6.0;
const USED: f32 = 9.0;
/// Metres between two heaps.
const APART: f32 = 2.2;
/// The most heaps on a land. The smallest makes room.
const MOST: usize = 80;
/// Less than this is no heap any more, in units of food eaten.
const SPECK: f32 = 1.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Heap {
    pub at: [f32; 2],
    pub kind: u8,
    /// Units of food eaten that the scraps are from, less what has rotted.
    pub much: f32,
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Heaps {
    pub all: Vec<Heap>,
}

/// What a way to get food leaves behind, by its place in `craft/doings.rs`.
pub fn scraps(doing: usize) -> Option<usize> {
    match doing {
        2 | 6 => Some(0),
        3 => Some(BONES),
        4 => Some(2),
        5 => Some(3),
        7 => Some(4),
        _ => None,
    }
}

impl Heaps {
    /// Scraps of a meal that came from `from`, thrown away by somebody who lives at `home`.
    pub fn add(&mut self, land: &Land, home: [f32; 2], from: [f32; 2], kind: usize, much: f32) {
        if much <= 0.0 {
            return;
        }
        let near = |h: &&mut Heap| h.kind as usize == kind && far(h.at, home) < USED;
        if let Some(heap) = self.all.iter_mut().filter(near).min_by(|a, b| far(a.at, home).total_cmp(&far(b.at, home))) {
            heap.much += much;
            return;
        }
        let Some(at) = self.place(land, home, from) else { return };
        if self.all.len() >= MOST {
            let least = (0..MOST).min_by(|a, b| self.all[*a].much.total_cmp(&self.all[*b].much)).unwrap_or(0);
            self.all.remove(least);
        }
        self.all.push(Heap { at, kind: kind as u8, much });
    }

    /// A dry spot at the edge of a home with no other heap on it, as near as can be to the side the food came from.
    fn place(&self, land: &Land, home: [f32; 2], from: [f32; 2]) -> Option<[f32; 2]> {
        let away = far(from, home);
        let way = if away > 0.1 { [0, 1].map(|k| (from[k] - home[k]) / away) } else { [1.0, 0.0] };
        // Steps of a sixteenth of a circle, to one side and the other in turn.
        let (c, s) = (0.923_879_5_f32, 0.382_683_43_f32);
        let (mut left, mut right) = (way, way);
        for turn in 0..16 {
            let way = if turn % 2 == 0 { left } else { right };
            let at = [0, 1].map(|k| home[k] + way[k] * EDGE);
            let i = cell(at);
            let dry = land.island.is_land(i) && land.island.pool[i] < 0.1 && land.height(at[0], at[1]) > 0.2;
            if dry && self.all.iter().all(|h| far(h.at, at) > APART) {
                return Some(at);
            }
            if turn % 2 == 0 {
                left = [left[0] * c - left[1] * s, left[0] * s + left[1] * c];
                right = if turn == 0 { [way[0] * c + way[1] * s, way[1] * c - way[0] * s] } else { right };
            } else {
                right = [right[0] * c + right[1] * s, right[1] * c - right[0] * s];
            }
        }
        None
    }

    /// A day of rot, and it goes into the ground. Lava buries a heap, and a flood carries it off.
    pub fn rot(&mut self, land: &mut Land) {
        let l = &mut land.island;
        // Hardly anything rots in frost.
        let warm = (l.sky.heat / 15.0).clamp(0.1, 1.5);
        for h in &mut self.all {
            let outside = crate::maths::pow(h.much, 2.0 / 3.0);
            let rots = (ROTS[h.kind as usize] * warm * outside).min(h.much);
            h.much -= rots;
            l.feed(cell(h.at), rots);
        }
        self.all.retain(|h| {
            let i = cell(h.at);
            h.much > SPECK && l.is_land(i) && l.lava[i] < 0.3 && l.pool[i] < 0.8
        });
    }

    pub fn digest(&self, digest: &mut Digest) {
        for h in &self.all {
            digest.number(u64::from(h.kind));
            h.at.iter().chain([&h.much]).for_each(|v| digest.real(*v));
        }
    }
}

impl People {
    /// Somebody got food here. What of it cannot be eaten ends up at home.
    pub(super) fn throw_away(&mut self, i: usize, land: &Land, spot: usize, kind: Option<usize>, food: f32) {
        let home = self.tribes[self.bodies[i].tribe as usize].home;
        if let Some(kind) = kind {
            self.heaps.add(land, home, middle(spot), kind, food);
        }
    }
}
