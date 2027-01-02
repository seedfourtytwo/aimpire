//! One age ends and another begins.
//!
//! When nobody is left, a land is not over. Trees grow on, roofs and ladders stand until they rot, words and things stay carved in stone. The
//! god can let new peoples wake up there, as blank as the first. They find what the old ones left and have to guess what it was for, in
//! the same way as they guess about a gift (`gifts.rs`), and mostly they will guess something else.

use super::{bonds::PEOPLES, gifts::MOST, ground, tribe::TRIBES, Gift, People, What};
use crate::{land::Land, maths};

/// How many things of the old peoples the new ones can make something of.
const RELICS: usize = 5;
/// How many things outlast each people.
const KEEPS: usize = 3;
/// Metres from the old home to where they lie.
const AROUND: f32 = 6.0;

/// A dry spot around an old home, another one for each thing.
fn lies(home: [f32; 2], rank: usize, land: &Land) -> Option<[f32; 2]> {
    let spot = |k: usize| {
        let turn = (rank * 2 + k) as f32 * std::f32::consts::FRAC_PI_3;
        [home[0] + AROUND * maths::cos(turn), home[1] + AROUND * maths::sin(turn)]
    };
    (0..6).map(spot).chain([home]).find(|at| land.island.is_land(ground::cell(*at)))
}

impl People {
    pub fn can_wake(&self) -> bool {
        self.bodies.is_empty() && self.tribes.len() + TRIBES <= PEOPLES
    }

    pub(super) fn wake(&mut self, step: u64, land: &Land) {
        if !self.can_wake() {
            return;
        }
        // What the god had earned, it had earned from those who are gone.
        self.omen = super::omens::Omen::default();
        self.leave_relics(step, land);
        let first = self.tribes.len();
        self.settle(step, land);
        for t in first..self.tribes.len() {
            self.tell(step, t as u8, What::Woke);
        }
    }

    /// The last of a people dies, and with them goes what it knew. The best of it lies about until somebody finds it.
    pub(super) fn bequeaths(&mut self, tribe: u8, last: u32) {
        let best = self.minds.treasures(last);
        self.tribes[tribe as usize].legacy = best.iter().take(KEEPS).map(|b| (b.0, b.1)).collect();
        self.keep_carved();
    }

    /// The best thing of each people lies around its last home, then the next best of each, and the latest peoples come first.
    fn leave_relics(&mut self, step: u64, land: &Land) {
        // What the god gave stays. What was found in an earlier age is found anew.
        self.gifts.retain(|g| g.of.is_none());
        let all = (0..KEEPS).flat_map(|rank| (0..self.tribes.len()).rev().map(move |t| (rank, t)));
        let found: Vec<(u32, u8, [f32; 2])> = all
            .filter_map(|(rank, t)| {
                let tribe = &self.tribes[t];
                let work = tribe.legacy.get(rank)?.0;
                Some((work, t as u8, lies(tribe.home, rank, land)?))
            })
            .take(RELICS.min(MOST - self.gifts.len()))
            .collect();
        for (old, of, at) in found {
            let Some(work) = self.minds.left_over(step, old) else { continue };
            let thing = self.minds.works[&work].thing.clone();
            self.gifts.push(Gift {
                work,
                at,
                step,
                thing,
                uses: vec![],
                of: Some(of),
            });
        }
        self.keep_carved();
    }

    /// A people forgets what it thinks the god wants of a doing: the belief, the taste that came of it, and what was treasured for it.
    pub(super) fn unlearn(&mut self, tribe: u8, doing: usize) {
        if doing >= crate::craft::doings::DOINGS || tribe as usize >= self.tribes.len() {
            return;
        }
        for b in self.bodies.iter_mut().filter(|b| b.tribe == tribe) {
            b.beliefs.retain(|k| !(k.god && k.doing as usize == doing));
            self.minds.let_go(b.id, doing);
        }
        self.tribes[tribe as usize].taught[doing] = None;
    }
}
