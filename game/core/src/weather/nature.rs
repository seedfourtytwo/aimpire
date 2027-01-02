//! What kind of land rises from the sea this time.
//!
//! No land is one of a list. A few numbers are drawn on their own, and what they make together is found out by letting years pass: cold and
//! flat and wet becomes a marsh that freezes, two humps with low ground between them become two islands, a dry one never grows a wood.

use crate::chance::Chance;
use serde::{Deserialize, Serialize};

use super::island::Dials;

/// Kinds of animals, in the order of `beasts/kind.rs`.
const ANIMALS: usize = 4;
/// How often a kind of animal never came to this land.
const MISSING: f32 = 0.22;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Nature {
    pub dials: Dials,
    /// Where the land rises: x and y from -1 to 1, and how wide. Two far apart are two islands.
    pub humps: Vec<[f32; 3]>,
    /// How deep the sea cuts between two humps, 0 to 1. At 0 they are one land.
    pub strait: f32,
    /// How high the ridge is, 1 as usual, and how high the highest peak is in metres of rock.
    pub ridge: f32,
    pub tall: f32,
    /// How far the soil leans to sand, or below 0 to clay.
    pub sandy: f32,
    /// What pushes the rock below towards one kind.
    pub beds: [f32; 2],
    /// How many of each kind of animal live here at first, against the usual.
    pub animals: [f32; ANIMALS],
    /// How much fish the sea around it holds, 1 as usual. Cold seas are rich.
    pub fish: f32,
    /// How easily animals come over from other lands, 1 as usual.
    pub near: f32,
}

impl Nature {
    /// The middle of all lands: one round island with a ridge, as mild as the player's settings say.
    pub fn plain(dials: Dials) -> Self {
        Self {
            dials,
            humps: vec![[0.0, 0.0, 1.0]],
            strait: 0.0,
            ridge: 1.0,
            tall: 16.0,
            sandy: 0.0,
            beds: [0.0; 2],
            animals: [1.0; ANIMALS],
            fish: 1.0,
            near: 1.0,
        }
    }

    /// How warm the winters of this land tend to be, in degrees. It tells from the first day how many a winter will take, far better than the
    /// weather just before does (`lab chill 24 2`, numbers at the end of `core/tests/winter.txt`).
    pub fn winters(&self) -> f32 {
        14.0 + self.dials.warmth - 9.0 * self.dials.seasons
    }

    /// The nature of this land. `wild` is how far it may be from the middle, 0 to 1.
    pub fn of(seed: u64, dials: Dials, wild: f32) -> Self {
        let mut c = Chance::new(seed, "nature", 0);
        let mut from = |low: f32, middle: f32, high: f32| {
            let v = c.between(-1.0, 1.0) * wild;
            middle + if v < 0.0 { (middle - low) * v } else { (high - middle) * v }
        };
        let mut own = Dials {
            warmth: dials.warmth + from(-5.0, 0.0, 8.0),
            rain: dials.rain * from(0.55, 1.0, 1.9),
            seasons: dials.seasons * from(0.3, 1.0, 1.45),
            temper: dials.temper * from(0.5, 1.0, 1.8),
            below: dials.below * from(0.2, 1.0, 3.0),
            ..dials
        };
        // Nobody lands on a shore where spring frost kills within days, nor where every winter is one long night of ice.
        own.warmth = own.warmth.max(3.5 * own.seasons - 3.5).max(9.0 * own.seasons - 10.0);
        let fish = (from(0.4, 1.0, 1.6) - 0.04 * own.warmth).clamp(0.25, 1.8);
        let (ridge, tall, sandy) = (from(0.0, 1.0, 1.5), from(6.0, 16.0, 22.0), from(-0.55, 0.0, 0.55));
        let (beds, near) = ([from(-1.3, 0.0, 1.3), from(-1.3, 0.0, 1.3)], from(0.2, 1.0, 2.5));
        let size = from(0.9, 1.0, 1.06);
        let many = [0; ANIMALS].map(|_| from(0.3, 1.0, 1.9));
        let animals = many.map(|m| if c.unit() < MISSING * wild { 0.0 } else { m });
        // One wide hump or two or three smaller ones, as far from the middle as the sea allows.
        let count = 1 + usize::from(c.unit() < 0.55 * wild) + usize::from(c.unit() < 0.3 * wild);
        let humps = if count == 1 {
            vec![[0.0, 0.0, size]]
        } else {
            let way = c.unit() * 6.3;
            let hump = |n: usize| {
                let wide = c.between(0.52, 0.74) * size;
                let way = way + n as f32 * std::f32::consts::TAU / count as f32 + c.between(-0.3, 0.3);
                let out = 0.96 - wide * 0.86;
                [crate::maths::cos(way) * out, crate::maths::sin(way) * out, wide]
            };
            (0..count).map(hump).collect()
        };
        // A shallow sea between them, on about one land in four.
        let strait = if count > 1 && c.unit() < 0.4 * wild { c.between(0.7, 1.0) } else { 0.0 };
        Self {
            dials: own,
            humps,
            strait,
            ridge,
            tall,
            sandy,
            beds,
            animals,
            fish,
            near,
        }
    }
}
