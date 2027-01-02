//! What peoples on good terms have from each other besides gifts: a hand with the work, and words.
//!
//! Whoever is fond of a people lends an ear when one of them calls, and may come along. That is all. Nobody is taught a word: an ear that hears
//! the same sound before the same work often enough takes it on, as a child does at home.

use super::{body::far, life::What, People};
use crate::{craft::doings::DOINGS, minds::tongue::Sound};

/// Both must feel at least so much for the other's people to lend an ear or a hand.
const TRUSTED: f32 = 0.2;
/// How much fonder of a people it makes somebody to have worked beside one of them.
const WORKED: f32 = 0.04;

impl People {
    /// Those within so many metres who listen to this person and lend a hand, by their place in `bodies`: their own people, and strangers on good
    /// terms.
    pub(super) fn company(&self, i: usize, within: f32) -> Vec<usize> {
        let me = &self.bodies[i];
        let fond = |a: &super::Body, b: &super::Body| a.toward[b.tribe as usize].warm > TRUSTED;
        let near = |b: &super::Body| b.id != me.id && far(b.at, me.at) < within && (b.tribe == me.tribe || self.mingles && fond(b, me) && fond(me, b));
        (0..self.bodies.len()).filter(|j| near(&self.bodies[*j])).collect()
    }

    /// Two of different peoples did something side by side and it went well for both.
    pub(super) fn worked_beside(&mut self, i: usize, j: usize) {
        for (one, other) in [(i, j), (j, i)] {
            let people = self.bodies[other].tribe;
            self.bodies[one].toward[people as usize].feel(WORKED);
        }
        self.between.beside += 1;
    }

    /// The sound a people uses for a doing: the one most of them say, if that is at least half of them, and two.
    pub fn says(&self, tribe: u8, doing: usize) -> Option<Sound> {
        let people = self.bodies.iter().filter(|b| b.tribe == tribe).count();
        let all: Vec<Sound> = self.bodies.iter().filter(|b| b.tribe == tribe).filter_map(|b| Some(b.tongue.word_for(doing)?.0)).collect();
        let count = |s: Sound| all.iter().filter(|o| **o == s).count();
        all.iter().copied().max_by_key(|s| (count(*s), *s)).filter(|s| count(*s) > 1 && 2 * count(*s) >= people)
    }

    /// Once a day: has a people taken on a word that another one had before them?
    pub(super) fn borrows(&mut self, step: u64) {
        let now: Vec<Vec<_>> = (0..self.tribes.len()).map(|t| (0..DOINGS).map(|d| self.says(t as u8, d)).collect()).collect();
        let was = std::mem::replace(&mut self.between.said, now.clone());
        // Peoples that come from the same one have their words from there, so nobody can say who had one from whom.
        for (a, doing) in (0..was.len()).flat_map(|a| (0..DOINGS).map(move |d| (a, d))) {
            let Some(sound) = now[a][doing].filter(|s| was[a][doing] != Some(*s)) else { continue };
            let Some(b) = (0..was.len()).find(|b| self.root(*b as u8) != self.root(a as u8) && was[*b][doing] == Some(sound) && now[*b][doing] == Some(sound)) else {
                continue;
            };
            let (tribe, other, doing) = (a as u8, b as u8, doing as u8);
            let old = |t: &super::Tale| t.tribe == tribe && matches!(t.what, What::Loan { doing: d, sound: s, .. } if d == doing && s == sound);
            // Their own old word, that the others had from them, is no loan.
            let theirs = |t: &super::Tale| t.tribe == other && matches!(t.what, What::Loan { other: o, sound: s, .. } if o == tribe && s == sound);
            if !self.tales.iter().any(|t| old(t) || theirs(t)) {
                self.tell(step, tribe, What::Loan { other, doing, sound });
            }
        }
    }

    /// For how many doings two peoples say the same, and for how many both have a word.
    pub fn alike(&self, a: u8, b: u8) -> (usize, usize) {
        let both: Vec<_> = (0..DOINGS).filter_map(|d| Some((self.says(a, d)?, self.says(b, d)?))).collect();
        (both.iter().filter(|w| w.0 == w.1).count(), both.len())
    }
}
