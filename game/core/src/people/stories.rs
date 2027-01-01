//! Once a day, when a people is together, everybody listens to the eldest one near. Around a fire they sit longer.
//!
//! What is told is a try that stuck in somebody's mind, with how it felt and how it ended. Whoever hears it learns from it as if they had watched,
//! and may tell it again. So what a people understands can be older than anybody in it, and a people that dies out takes it along.

use super::{body::far, People};
use crate::land::Land;

/// How near somebody must be to be heard, in metres.
const HEARD: f32 = 12.0;
/// How many tries are told on an evening without a fire, and with one.
const TOLD: usize = 3;
const BY_THE_FIRE: usize = 9;
/// This many degrees from the shine of a fire are enough to sit around it.
const SHINES: f32 = 0.5;

impl People {
    pub(super) fn tell_stories(&mut self, land: &Land) {
        let all: Vec<(u32, u8, i64, [f32; 2])> = self.bodies.iter().map(|b| (b.id, b.tribe, b.born, b.at)).collect();
        for (who, tribe, born, at) in &all {
            let near = all.iter().filter(|o| o.1 == *tribe && o.2 < *born && far(o.3, *at) < HEARD);
            let Some(eldest) = near.min_by_key(|o| (o.2, o.0)) else { continue };
            let many = if land.fires.warmth(at[0], at[1]) > SHINES { BY_THE_FIRE } else { TOLD };
            self.minds.tell(eldest.0, *who, many);
        }
    }
}
