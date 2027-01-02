//! Whose word counts.
//!
//! Nobody is anybody's chief. But people notice whom it pays to follow: whoever called them to work that went well, showed them a thing that
//! did them good, or began moves that were answered. They heed those a little more, and as nobody can hang on everybody's lips, the others a
//! little less. Whoever is heeded is followed more often, so gets more chances to be right, or to be found wrong.
//!
//! In some peoples that ends with one person they all listen to, in others it never does. Nothing here asks for one.

use super::{
    body::far,
    life::{What, GROWN},
    Body, People, SEES,
};
use crate::digest::Digest;

/// How much one good turn adds, as a share of what is missing to hanging on their every word, and what is left after a bad one.
pub(super) const CALLED: f32 = 0.15;
pub(super) const SHOWED: f32 = 0.03;
pub(super) const ANSWERED: f32 = 0.16;
const LET_DOWN: f32 = 0.93;
/// How much of it goes over in an evening from somebody they go by: whom do you ask?
const VOUCHED: f32 = 0.2;
/// How much heed somebody has to give, in all.
const ATTENTION: f32 = 1.4;
/// What is left of it after a day.
const LASTS: f32 = 0.97;
/// Less than this is forgotten.
const FAINT: f32 = 0.02;
/// From this much heed on, on average over the grown ones, somebody has the ear of a people, if the next one has far less. They lose it below the
/// second number.
const HAS: f32 = 0.3;
const LOSES: f32 = 0.18;
const AHEAD: f32 = 1.5;
/// The fewest who can listen to one of them.
const FEWEST: usize = 4;

impl Body {
    /// How much they go by what somebody says and does, 0 to 1.
    pub fn heeds(&self, who: u32) -> f32 {
        self.heed.binary_search_by_key(&who, |h| h.0).map_or(0.0, |n| self.heed[n].1)
    }

    /// Following somebody paid, or did not.
    pub(super) fn followed(&mut self, who: u32, much: f32) {
        if who == self.id {
            return;
        }
        match self.heed.binary_search_by_key(&who, |h| h.0) {
            Ok(n) if much > 0.0 => self.heed[n].1 += (1.0 - self.heed[n].1) * much,
            Ok(n) => self.heed[n].1 *= LET_DOWN,
            Err(n) if much > 0.0 => self.heed.insert(n, (who, much)),
            Err(_) => {}
        }
        let all: f32 = self.heed.iter().map(|h| h.1).sum();
        if all > ATTENTION {
            self.heed.iter_mut().for_each(|h| h.1 *= ATTENTION / all);
        }
    }

    pub(super) fn digest_heed(&self, d: &mut Digest) {
        for (who, much) in &self.heed {
            d.number(u64::from(*who));
            d.real(*much);
        }
    }
}

impl People {
    /// Somebody went by what another one said or did, and it paid, or did not.
    pub(super) fn follows(&mut self, i: usize, who: u32, much: f32) {
        if self.listens {
            self.bodies[i].followed(who, much);
        }
    }

    /// How much the grown ones of a people heed each of them, most first.
    pub fn voices(&self, tribe: u8, step: u64) -> Vec<(u32, f32)> {
        let own: Vec<&Body> = self.bodies.iter().filter(|b| b.tribe == tribe && b.days(step) >= GROWN).collect();
        if own.len() < FEWEST {
            return vec![];
        }
        let heed = |who: u32| own.iter().map(|b| b.heeds(who)).sum::<f32>() / (own.len() - 1) as f32;
        let mut all: Vec<(u32, f32)> = own.iter().map(|b| (b.id, heed(b.id))).collect();
        all.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        all
    }

    /// Once a day: a little is forgotten, and whoever has the ear of a people now is told of.
    pub(super) fn listen(&mut self, step: u64) {
        let alive: std::collections::BTreeSet<u32> = self.bodies.iter().map(|b| b.id).collect();
        for b in &mut self.bodies {
            b.heed.iter_mut().for_each(|h| h.1 *= LASTS);
            b.heed.retain(|h| h.1 > FAINT && alive.contains(&h.0));
        }
        // Everybody asks one they go by whom they go by.
        if self.listens {
            for i in 0..self.bodies.len() {
                let all: f32 = self.bodies[i].heed.iter().map(|h| h.1).sum();
                let mut left = self.luck.unit() * all;
                let asked = self.bodies[i].heed.iter().find(|h| {
                    left -= h.1;
                    left <= 0.0
                });
                let Some((asked, trust)) = asked.copied() else { continue };
                let first = |b: &Body| b.heed.iter().copied().reduce(|a, h| if h.1 > a.1 { h } else { a });
                if let Some((who, much)) = self.body(asked).and_then(first).filter(|f| self.body(f.0).is_some()) {
                    self.bodies[i].followed(who, VOUCHED * trust.max(0.3) * much);
                }
            }
        }
        for t in 0..self.tribes.len() {
            let all = self.voices(t as u8, step);
            let had = self.tribes[t].voice.filter(|v| all.iter().any(|a| a.0 == *v && a.1 > LOSES));
            let next = all.get(1).map_or(0.0, |a| a.1);
            let now = all.first().filter(|a| a.1 > HAS && a.1 > next * AHEAD).map(|a| a.0).or(had);
            if let Some(who) = now.filter(|_| now != self.tribes[t].voice) {
                self.tell(step, t as u8, What::Voice { who });
            }
            self.tribes[t].voice = now;
        }
    }

    /// The god praised or scolded somebody. Those near who go by that person take it to heart as well.
    pub(super) fn through(&mut self, who: u32, much: f32) {
        let Some((at, Some(doing))) = self.body(who).map(|b| (b.at, b.last.as_ref().map(|l| l.0.doing))) else {
            return;
        };
        let near: Vec<(u32, f32)> = self.bodies.iter().filter(|b| far(b.at, at) < SEES * 2.0).map(|b| (b.id, b.heeds(who))).filter(|h| h.1 > 0.1).collect();
        for (id, heeds) in near {
            self.minds.omen(id, doing, much * heeds);
        }
    }
}
