//! What somebody is like from birth, before they have learned anything. Children take after whoever raises them, with small changes, so a
//! people can become bolder or more stubborn over generations, and no two peoples start out alike.

use super::body::NEEDS;
use crate::{chance::Chance, digest::Digest, maths};
use serde::{Deserialize, Serialize};

/// Each from -1 to 1. At 0 they are as everybody was before there were natures.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Nature {
    /// What puzzles them draws them.
    pub curious: f32,
    /// They do things for no reason at all.
    pub playful: f32,
    /// They do what draws them most, and seldom anything else.
    pub stubborn: f32,
    /// They change what works, and do not just use it again.
    pub daring: f32,
    /// They come to like what they see others do.
    pub follows: f32,
}

/// How far a child may differ from whoever raised it, either way.
const STRAYS: f32 = 0.3;

impl Nature {
    fn each(&self, mut f: impl FnMut(f32) -> f32) -> Self {
        let mut of = |v: f32| f(v).clamp(-1.0, 1.0);
        Self {
            curious: of(self.curious),
            playful: of(self.playful),
            stubborn: of(self.stubborn),
            daring: of(self.daring),
            follows: of(self.follows),
        }
    }
    /// Somebody like this, but not quite.
    pub fn near(&self, strays: f32, luck: &mut Chance) -> Self {
        self.each(|v| v + luck.between(-strays, strays))
    }
    pub fn child(&self, luck: &mut Chance) -> Self {
        self.near(STRAYS, luck)
    }

    pub fn puzzles(&self) -> f32 {
        0.15 * maths::exp(self.curious)
    }
    pub fn whims(&self) -> f32 {
        0.15 * maths::exp(self.playful)
    }
    /// How little it takes to draw them to one thing and not another.
    pub fn sways(&self) -> f32 {
        0.15 * maths::exp(-0.9 * self.stubborn)
    }
    /// How often they just use what they have, if that is `usual` for others.
    pub fn sure(&self, usual: f32) -> f32 {
        (usual * maths::exp(-0.7 * self.daring)).min(0.95)
    }
    /// How far the taste of somebody older rubs off on them.
    pub fn takes_after(&self) -> f32 {
        0.1 * maths::exp(self.follows)
    }

    pub fn digest(&self, digest: &mut Digest) {
        [self.curious, self.playful, self.stubborn, self.daring, self.follows].iter().for_each(|v| digest.real(*v));
    }
}

/// Practice. Each from 0, never done, to 1, a master.
const LEARNS: f32 = 0.02;
const RUSTS: f32 = 0.0015;
/// What somebody gets out of a thing who has never done this, and how much more a master gets.
const CLUMSY: f32 = 0.6;
const MASTER: f32 = 0.9;

pub fn practise(skill: &mut [f32], doing: usize) {
    skill.iter_mut().for_each(|s| *s *= 1.0 - RUSTS);
    skill[doing] += (1.0 - skill[doing]) * LEARNS;
}

/// How much of what a thing can give they get out of it: about 1 for somebody who does this as often as anything else.
pub fn gets(skill: f32) -> f32 {
    CLUMSY + MASTER * skill * skill.min(1.0)
}

/// What they get, when a thing can give this much. What hurts, hurts everybody.
pub fn got(gave: [f32; NEEDS], skill: f32) -> [f32; NEEDS] {
    gave.map(|g| if g > 0.0 { g * gets(skill) } else { g })
}
