//! What goes on in the evening.
//!
//! Once a day, when a people is together, everybody listens to the eldest one near. Around a fire they sit longer.
//!
//! What is told is a try that stuck in somebody's mind, with how it felt and how it ended. Whoever hears it learns from it as if they had watched,
//! and may tell it again. So what a people understands can be older than anybody in it, and a people that dies out takes it along.

use super::{body::far, life::GROWN, People, TURN};
use crate::{land::Land, weather::DAY_STEPS};

/// How near somebody must be to be heard, in metres.
const HEARD: f32 = 12.0;
/// How many tries are told on an evening without a fire, and with one.
const TOLD: usize = 3;
const BY_THE_FIRE: usize = 9;
/// A child is all ears, and is told so many times as much.
const ALL_EARS: usize = 6;
/// This many degrees from the shine of a fire are enough to sit around it.
const SHINES: f32 = 0.5;

/// How many tries go through a sleeping head in one night.
const NIGHT: usize = 200;

impl People {
    pub(super) fn tell_stories(&mut self, step: u64, land: &Land) {
        let now = step as i64;
        let all: Vec<(u32, u8, i64, [f32; 2])> = self.bodies.iter().map(|b| (b.id, b.tribe, b.born, b.at)).collect();
        for (who, tribe, born, at) in &all {
            let near = all.iter().filter(|o| o.1 == *tribe && o.2 < *born && far(o.3, *at) < HEARD);
            let Some(eldest) = near.min_by_key(|o| (o.2, o.0)) else { continue };
            let many = if land.fires.warmth(at[0], at[1]) > SHINES { BY_THE_FIRE } else { TOLD };
            let child = now - born < GROWN * DAY_STEPS as i64;
            self.minds.tell(eldest.0, *who, if child { many * ALL_EARS } else { many });
        }
    }

    /// After the stories they sleep, and what they lived through and heard goes through their heads. One falls asleep after the other, so that a
    /// phone never has to work through a whole people at once.
    pub(super) fn fall_asleep(&mut self, step: u64) {
        let turn = (step % DAY_STEPS / TURN) as usize;
        if let Some(b) = self.bodies.get(turn / 3).filter(|_| turn.is_multiple_of(3)) {
            self.minds.sleep(b.id, NIGHT);
        }
    }
}
