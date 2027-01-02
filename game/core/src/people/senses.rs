//! Words for what they sense.
//!
//! Now and then somebody says something about what is so right now: it rains, it is cold, here is a fire. Nobody points at what they mean. Whoever
//! hears it goes by what they sense themselves, and if that is more than one thing it may be any of them. Wrong guesses wear off, as the
//! sound comes back when that is not there. These are the words that new names can be made of, next to those for what people do.

use super::{body::far, creed::TALL, life::WALKS, names::Names, People};
use crate::{land::Land, STEPS_PER_SECOND};
use serde::{Deserialize, Serialize};

/// What a body can tell apart without knowing anything.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Sense {
    Rain,
    Cold,
    Dark,
    Fire,
    Water,
    Food,
    Pain,
    Stone,
    Beast,
    Child,
    Sun,
}
pub const SENSES: usize = 11;
pub const ALL: [Sense; SENSES] = [
    Sense::Rain,
    Sense::Cold,
    Sense::Dark,
    Sense::Fire,
    Sense::Water,
    Sense::Food,
    Sense::Pain,
    Sense::Stone,
    Sense::Beast,
    Sense::Child,
    Sense::Sun,
];

/// From how far they hear it, in metres, and how near something must be to be there.
const HEARS: f32 = 10.0;
const NEAR: f32 = 5.0;
/// How much one hearing teaches.
const SEEN: f32 = 0.2;
/// A word weaker than this may still turn out to be another.
const VAGUE: f32 = 0.4;

impl People {
    /// What is so for somebody right now.
    pub fn senses(&self, i: usize, step: u64, land: &Land) -> Vec<Sense> {
        let b = &self.bodies[i];
        let is = |s: Sense| match s {
            Sense::Rain => land.island.sky.rain > 0.02,
            Sense::Cold => b.wants[2] > 0.4,
            Sense::Dark => land.light() < 0.25,
            Sense::Fire => land.fires.nearest(b.at[0], b.at[1]).is_some_and(|f| f.1 < NEAR),
            Sense::Water => land.footing(b.at[0], b.at[1]) < 0.15 || land.island.pool[super::ground::cell(b.at)] > 0.03,
            Sense::Food => b.spare > 0.1,
            Sense::Pain => b.strength < 0.6,
            Sense::Stone => self.cairns.iter().any(|c| c.stones >= TALL && far(c.at, b.at) < NEAR),
            Sense::Beast => land.beasts.all.iter().any(|a| far([a.x, a.z], b.at) < NEAR * 2.0),
            Sense::Child => self.bodies.iter().any(|c| c.parent == Some(b.id) && Self::is_carried(c, step)),
            Sense::Sun => land.light() > 0.95 && land.island.sky.cloud < 0.4,
        };
        ALL.into_iter().filter(|s| is(*s)).collect()
    }

    /// Once a second it is somebody's turn to say what is on their mind.
    pub(super) fn remarks(&mut self, step: u64, land: &Land) {
        if self.bodies.is_empty() || self.named.how != Names::Parts {
            return;
        }
        let i = (step / STEPS_PER_SECOND) as usize % self.bodies.len();
        if self.bodies[i].days(step) < WALKS {
            return;
        }
        let all = self.senses(i, step, land);
        if all.is_empty() {
            return;
        }
        let what = all[self.luck.below(all.len())];
        let b = &mut self.bodies[i];
        let sound = b.naming.senses.say(what as usize, SENSES, &mut self.luck);
        let (at, tribe) = (b.at, b.tribe);
        for j in 0..self.bodies.len() {
            let b = &self.bodies[j];
            if j == i || b.tribe != tribe || far(b.at, at) > HEARS {
                continue;
            }
            let here: Vec<usize> = self.senses(j, step, land).into_iter().map(|s| s as usize).collect();
            if here.is_empty() {
                continue;
            }
            let took = b.naming.senses.understand(sound).map(|u| u.0);
            let tongue = &mut self.bodies[j].naming.senses;
            match took {
                Some(t) if here.contains(&t) => tongue.link(sound, t, SENSES, SEEN),
                _ => {
                    if let Some(t) = took {
                        tongue.doubt(sound, t);
                    }
                    // It may be any of it. What comes back again and again with the sound wins.
                    let open: Vec<usize> = here.iter().copied().filter(|s| tongue.word_for(*s).is_none_or(|w| w.1 < VAGUE)).collect();
                    let from = if open.is_empty() { &here } else { &open };
                    for s in from {
                        tongue.link(sound, *s, SENSES, SEEN / from.len() as f32);
                    }
                }
            }
        }
    }

    /// The word most of a people have for each sense, and the share of those with any who use it.
    pub fn sense_words(&self, tribe: u8) -> Vec<Option<(u16, usize, usize)>> {
        let row = |s: usize| {
            let all: Vec<u16> = self.bodies.iter().filter(|b| b.tribe == tribe).filter_map(|b| Some(b.naming.senses.word_for(s)?.0)).collect();
            let count = |w: u16| all.iter().filter(|o| **o == w).count();
            let most = all.iter().copied().max_by_key(|w| (count(*w), *w))?;
            Some((most, count(most), all.len()))
        };
        (0..SENSES).map(row).collect()
    }
}
