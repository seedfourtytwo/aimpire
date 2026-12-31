//! The ground: a square grid of heights. Bare for now; soil, water and weather belong here in step 2.

use crate::{chance::Chance, digest::Digest};
use serde::{Deserialize, Serialize};

/// Corners along one side, and metres between two of them.
pub const SIDE: usize = 49;
pub const GAP: f32 = 1.0;

#[derive(Clone, Serialize, Deserialize)]
pub struct Land {
    /// Metres, row by row: `heights[z * SIDE + x]`.
    pub heights: Vec<f32>,
}

impl Land {
    /// Soft hills from a few layers of smoothed chance, with a raised rim so stones stay on the land.
    pub fn new(seed: u64) -> Self {
        let mut chance = Chance::new(seed, "land", 0);
        let mut heights = vec![0.0; SIDE * SIDE];
        for (cells, tall) in [(3usize, 2.6f32), (7, 0.9), (14, 0.22)] {
            let knots: Vec<f32> = (0..(cells + 1) * (cells + 1)).map(|_| chance.between(-1.0, 1.0)).collect();
            for z in 0..SIDE {
                for x in 0..SIDE {
                    heights[z * SIDE + x] += tall * smooth(&knots, cells, x, z);
                }
            }
        }
        let half = (SIDE - 1) as f32 / 2.0;
        for z in 0..SIDE {
            for x in 0..SIDE {
                let out = ((x as f32 - half).abs().max((z as f32 - half).abs()) / half - 0.8).max(0.0) / 0.2;
                heights[z * SIDE + x] += 2.2 * out * out;
            }
        }
        Self { heights }
    }

    /// Metres from the middle of the land to its edge.
    pub fn reach() -> f32 {
        (SIDE - 1) as f32 * GAP / 2.0
    }

    /// Height of the ground at a spot in metres, with the middle of the land at (0, 0).
    pub fn height(&self, x: f32, z: f32) -> f32 {
        let at = |v: f32| ((v + Self::reach()) / GAP).clamp(0.0, (SIDE - 1) as f32 - 0.001);
        let (gx, gz) = (at(x), at(z));
        let (i, j) = (gx as usize, gz as usize);
        let (u, v) = (gx - i as f32, gz - j as f32);
        let h = |a: usize, b: usize| self.heights[b * SIDE + a];
        mix(mix(h(i, j), h(i + 1, j), u), mix(h(i, j + 1), h(i + 1, j + 1), u), v)
    }

    pub fn digest(&self, digest: &mut Digest) {
        self.heights.iter().for_each(|h| digest.real(*h));
    }
}

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn smooth(knots: &[f32], cells: usize, x: usize, z: usize) -> f32 {
    let place = |v: usize| {
        let p = v as f32 / (SIDE - 1) as f32 * cells as f32;
        let i = (p as usize).min(cells - 1);
        let t = p - i as f32;
        (i, t * t * (3.0 - 2.0 * t))
    };
    let ((i, u), (j, v)) = (place(x), place(z));
    let k = |a: usize, b: usize| knots[b * (cells + 1) + a];
    mix(mix(k(i, j), k(i + 1, j), u), mix(k(i, j + 1), k(i + 1, j + 1), u), v)
}
