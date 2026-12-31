//! Repeatable chance. Each part, and later each person, gets a stream of its own,
//! so adding a new part never changes the luck of the others.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chance(u64);

impl Chance {
    /// `owner` is a fixed name such as "things"; `number` tells apart owners of one kind, such as people.
    pub fn new(seed: u64, owner: &str, number: u64) -> Self {
        let mut d = crate::digest::Digest::new();
        d.number(seed);
        d.bytes(owner.as_bytes());
        d.number(number);
        Self(d.end())
    }

    /// SplitMix64: small, fast, and well tested.
    pub fn draw(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// From 0 up to, but never reaching, 1. Uses 24 bits, which an f32 holds exactly.
    pub fn unit(&mut self) -> f32 {
        (self.draw() >> 40) as f32 / (1u32 << 24) as f32
    }

    /// A whole number from 0 up to, but never reaching, `count`.
    pub fn below(&mut self, count: usize) -> usize {
        (((self.draw() >> 32) * count as u64) >> 32) as usize
    }

    pub fn between(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.unit()
    }
}
