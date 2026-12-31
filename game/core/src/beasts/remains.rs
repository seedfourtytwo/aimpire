//! What a dead animal leaves: lumps of real matter that dry, rot or keep by the same laws as everything else.

use crate::{
    matter::{laws::pass, laws::Air, nature, Lump, Ways},
    weather::island::Sky,
};
use serde::{Deserialize, Serialize};

pub const MEAT: usize = 0;
pub const FAT: usize = 1;
pub const HIDE: usize = 2;
pub const BONE: usize = 3;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Remains {
    pub x: f32,
    pub z: f32,
    pub kind: u8,
    /// Meat, fat, hide and bone, in kilograms as they are.
    pub of: [Lump; 4],
}

impl Remains {
    pub fn new(kind: u8, x: f32, z: f32, lean: f32, fat: f32) -> Self {
        let part = |t: Lump, kg: f32| t.scale(f64::from(kg) / t.mass());
        let of = [
            part(nature::meat(), lean * 0.72),
            part(nature::fat(), fat.max(lean * 0.01)),
            part(nature::hide(), lean * 0.1),
            part(nature::bone(), lean * 0.18),
        ];
        Self { x, z, kind, of }
    }

    pub fn kg(&self, part: usize) -> f32 {
        self.of[part].mass() as f32
    }

    /// A day under the open sky. Returns the kilograms that went back into the ground.
    pub fn day(&mut self, sky: &Sky, ways: &Ways) -> f32 {
        let air = Air {
            heat: f64::from(sky.heat),
            air: 1.0,
            damp: if sky.rain > 0.02 { 0.95 } else { 0.55 },
            ..Air::default()
        };
        let mut gone = 0.0;
        for (i, t) in self.of.iter_mut().enumerate().filter(|(_, t)| t.mass() > 1e-4) {
            pass(t, &air, 24.0, ways);
            // Flies and worms eat what is foul, and weather wears down even bone.
            let share = 0.0015 + t.foul * if i == BONE { 0.003 } else { 0.07 };
            gone += (t.mass() * share) as f32;
            *t = t.scale(1.0 - share);
        }
        gone
    }

    /// Nothing worth a look is left.
    pub fn spent(&self) -> bool {
        self.of.iter().map(Lump::mass).sum::<f64>() < 0.12
    }
}
