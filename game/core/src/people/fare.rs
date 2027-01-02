//! How a people is fed, counted as it happens, for the player who wants to know why they go hungry.
//!
//! Nothing in the world looks at this. Older days count less: each day a fifth less than the next, as with what they spend their time on.

use super::{body, People};
use crate::{craft::doings::DOINGS, weather::DAY_STEPS, STEPS_PER_SECOND};
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
pub struct Fare {
    /// Food each doing gave them, next to `Tribe::spent`, which counts how often they did it.
    pub gave: [f32; DOINGS],
    /// Hunger that was stilled, and hunger that grew, in the unit of `Body::wants`, summed over everybody.
    pub stilled: f32,
    pub grew: f32,
}

impl Default for Fare {
    fn default() -> Self {
        Self {
            gave: [0.0; DOINGS],
            stilled: 0.0,
            grew: 0.0,
        }
    }
}

/// For how many mild days one unit of food feeds one person.
pub fn feeds() -> f32 {
    body::STILLS / (body::HUNGERS * (DAY_STEPS / STEPS_PER_SECOND) as f32)
}

impl Fare {
    /// What share of what their bodies used up lately they also ate, or nothing if that was not counted for long enough.
    pub fn share(&self) -> Option<f32> {
        (self.grew > 1.0).then(|| self.stilled / self.grew)
    }

    pub(super) fn fade(&mut self) {
        self.gave.iter_mut().chain([&mut self.stilled, &mut self.grew]).for_each(|v| *v *= 0.8);
    }
}

impl People {
    /// A day is over: what everybody ate and used up goes to the account of their people.
    pub(super) fn day_of_meals(&mut self) {
        for b in &mut self.bodies {
            let fare = &mut self.tribes[b.tribe as usize].fare;
            fare.stilled += std::mem::take(&mut b.ate);
            fare.grew += std::mem::take(&mut b.used);
        }
    }
}
