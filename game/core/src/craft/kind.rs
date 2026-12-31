//! One stuff a thing is made of, with everything its cells need to know worked out once.

use crate::{
    digest::Digest,
    matter::{feel, hands, lump::clamp, Block, Feel, Lump, Ways},
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Kind {
    /// One kilogram of it, dry.
    pub lump: Lump,
    /// Kilograms in one cell, which holds a litre.
    pub weight: f32,
    /// How hard it can be pulled before it gives, 0.5 to 9, dry and after lying in water.
    pub pull: f32,
    pub pull_wet: f32,
    pub hard: f32,
    /// How well it holds on to another piece, 0 to 4: sticky like resin, or long and pliant enough to be wound round it.
    pub grip: f32,
    /// Rain and water run through the gaps in it. Fine pores only grow damp.
    pub leaks: bool,
    pub burns: f32,
    pub food: f32,
    pub harm: f32,
    pub bend: f32,
    /// The same for stuffs a person could not tell apart.
    pub look: u64,
    /// Which stuffs from the ground went into it, one bit each in the order of `nature::ALL`. Nobody can see this;
    /// it only tells whether a land has what it takes to make it.
    pub from: u32,
}

fn pull(f: &Feel) -> f32 {
    0.5 + 8.5 * (f.tough * clamp(f.hard / 6.0)).sqrt() as f32
}

/// Long fibre that bends can be wound round something and pulled tight. Hide does it best, reeds well, branches just.
fn tie(lump: &Lump, f: &Feel) -> f32 {
    let winds = (lump.weave * f.bend) as f32;
    (14.0 * winds * winds * winds).min(3.0)
}

impl Kind {
    pub fn new(lump: &Lump, ways: &Ways) -> Self {
        let lump = lump.scale(1.0 / lump.dry().max(1e-6));
        let f = feel(&lump, ways);
        // Water needs open pores to get in; what it does then follows from the matter itself.
        let wet = if f.soak > 0.25 { pull(&feel(&hands::soak(&lump, 0.3, ways), ways)) } else { pull(&f) };
        let mut look = Digest::new();
        for v in [
            f.hard,
            f.tough * 6.0,
            f.dens * 2.0,
            f.shine * 3.0,
            f.clear * 3.0,
            f.wetness * 5.0,
            f.stick * 4.0,
            f.burns * 4.0,
            f.food * 4.0,
        ] {
            look.number(v.round() as u64);
        }
        // The colour, roughly: the blocks that make most of it.
        lump.of.iter().for_each(|kg| look.number((kg * 5.0).round() as u64));
        Self {
            weight: f.dens.clamp(0.15, 9.0) as f32,
            pull: pull(&f),
            pull_wet: wet,
            hard: f.hard.clamp(0.2, 8.0) as f32,
            grip: (4.0 * f.stick as f32).max(tie(&lump, &f)),
            leaks: f.soak * lump.grain.max(lump.weave * f.living) * (1.0 - lump.bond) > 0.25,
            burns: f.burns as f32,
            food: f.food as f32,
            harm: f.harm as f32,
            bend: f.bend as f32,
            look: look.end(),
            from: 0,
            lump,
        }
    }

    /// The same stuff after something was done to it, and how many litres are left of each litre.
    pub fn became(&self, lump: &Lump, ways: &Ways) -> (Self, f32) {
        let next = Self {
            from: self.from,
            ..Self::new(lump, ways)
        };
        let was = self.lump.mass() as f32 / self.weight;
        (next.clone(), lump.mass() as f32 / next.weight / was)
    }

    pub fn is_metal(&self) -> bool {
        [Block::Red, Block::Pale, Block::Grey].iter().map(|b| self.lump.parts().bare[*b as usize]).sum::<f64>() > 0.5
    }
}
