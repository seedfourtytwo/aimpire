//! When a custom becomes something they keep.
//!
//! Moves that seemed to work are remembered with the spot where it happened. Whoever holds to such a spot walks back to it when something
//! gnaws at them, whatever it is, and makes the same moves there. Each time it seems to help it goes deeper, and the deeper it is, the less
//! one failure counts. Children have it from those who raise them, the others from those they like and go by, old people more than young ones,
//! and friends of another people who stood in the same ring take it home. Two who hold to different spots quarrel.
//!
//! That is all. Nobody is told to gather, nothing says that a people must have one, and most of what begins is soon forgotten. What the god
//! does at the spot, or right after the moves, weighs more than anything that merely happens.

use super::{
    body::far,
    bonds::Tie,
    life::{What, GROWN, WALKS},
    rites::{Hope, Moves},
    Act, Body, People,
};
use crate::{chance::Chance, digest::Digest, land::Land, minds::tongue, weather::DAY_STEPS};
use serde::{Deserialize, Serialize};

/// How often moves that were answered make somebody remember the spot, and how much more often if the god answered.
const ROOTS: f32 = 0.06;
/// How much an answer deepens it (share of what is missing), and how many times as much if the god gave it.
const DEEPENS: f32 = 0.25;
const DIVINE: f32 = 2.5;
/// How deep it is for somebody who just took it up.
const FRESH: f32 = 0.2;
/// What a try without an answer takes from it, and how much of that a deep one shrugs off.
const DOUBTS: f32 = 0.03;
const FIRM: f32 = 0.75;
/// What an angry god takes from it.
const SHAKEN: f32 = 0.4;
/// What is left after a day, and below what it is forgotten.
const LASTS: f32 = 0.99;
const FAINT: f32 = 0.05;
/// From how far they walk to the spot, in metres. Further off they do it where they are, and if it helps there, that is the spot from then on.
const COMES: f32 = 20.0;
/// How near to the spot something must happen to be about it, and from how far they notice what the god does there.
const ABOUT: f32 = 7.0;
const NOTICES: f32 = 45.0;
/// How much a child has of it from whoever raises it.
const RAISED: f32 = 0.7;
/// How likely somebody without one takes on what one they ask holds to, how much likelier a child, and how deep it is then.
const ASKED: f32 = 0.12;
const YOUNG: f32 = 3.0;
const TOLD: f32 = 0.5;
/// How much quarrelling and agreeing over it changes a liking.
const QUARRELS: f32 = 0.05;
const AGREES: f32 = 0.02;
/// Somebody counts as holding to it from this depth on.
pub const HOLDS: f32 = 0.25;
/// So many of the grown ones make it the creed of a people, and below the second share it is so no longer.
const SHARED: f32 = 0.5;
const FEWEST: usize = 4;
const LOST: f32 = 0.25;
/// One in so many hears the name a little wrong.
const MISHEARS: f32 = 0.04;
/// How many heaps of stones a land keeps, and from how many stones on one draws people who know nothing of it.
const CAIRNS: usize = 16;
pub(super) const TALL: u32 = 24;
/// Days for which they blame the god when it ends.
const BLAMES: u64 = 12;

/// What somebody holds to: a spot, moves, and a word for it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Creed {
    /// The step it began, and who began it. Whatever becomes of it later, this stays.
    pub root: (u64, u32),
    pub at: [f32; 2],
    pub moves: Moves,
    pub name: tongue::Sound,
    /// The people they have it from: their own, or that of whoever led the ring in which they took it up.
    pub of: u8,
    /// From 0 to 1.
    pub deep: f32,
}

/// The creed of a people.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Shared {
    pub root: (u64, u32),
    pub name: tongue::Sound,
    /// The spot most of them mean: some hold to the same thing elsewhere, where it helped them last.
    pub at: [f32; 2],
    pub since: u64,
    /// When the god last did harm there.
    pub harmed: Option<u64>,
}

/// Whoever makes the moves at such a spot leaves a stone. The heap is there when nobody knows any more what it was for.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Cairn {
    pub root: (u64, u32),
    /// The people of whoever laid the first one.
    pub tribe: u8,
    pub at: [f32; 2],
    pub stones: u32,
    pub last: u64,
}

impl Creed {
    /// What somebody else makes of it.
    fn passed(&self, deep: f32, luck: &mut Chance) -> Self {
        let name = if luck.unit() < MISHEARS { luck.below(tongue::SOUNDS as usize) as u16 } else { self.name };
        // A word heard wrong still sounds alike: its first half stays.
        let half = tongue::HALF;
        Self {
            name: self.name / half * half + name % half,
            deep,
            ..self.clone()
        }
    }
    pub(super) fn digest(&self, d: &mut Digest) {
        d.number(self.root.0);
        d.number(u64::from(self.root.1) << 16 | u64::from(self.name));
        d.number(super::rites::number(self.moves, self.of));
        self.at.iter().chain([&self.deep]).for_each(|x| d.real(*x));
    }
}

impl Body {
    /// Something happened that makes what they hold to deeper (above 0) or shallower.
    fn moved(&mut self, much: f32) {
        if let Some(c) = &mut self.creed {
            c.deep = if much > 0.0 { c.deep + (1.0 - c.deep) * much } else { c.deep * (1.0 + much) };
        }
        self.creed.take_if(|c| c.deep < FAINT);
    }
    fn holds_to(&self, root: (u64, u32)) -> bool {
        self.creed.as_ref().is_some_and(|c| c.root == root && c.deep > HOLDS)
    }
}

impl People {
    /// Where somebody who begins goes and what they do there, if they hold to something or stand near an old heap. `here` is where they would
    /// do it otherwise, and `moves` what.
    pub(super) fn calls_to_mind(&mut self, i: usize, step: u64, here: [f32; 2], moves: Moves, land: &Land) -> Creed {
        let b = &self.bodies[i];
        let of = b.tribe;
        let reach = |at: [f32; 2]| far(at, b.at) < COMES && land.footing(at[0], at[1]) > 0.0;
        if let Some(c) = b.creed.clone().filter(|_| self.creeds) {
            if self.luck.unit() < 0.3 + 0.7 * c.deep {
                let at = if reach(c.at) { c.at } else { b.at };
                return Creed { at, of, ..c };
            }
        }
        let heap = self.cairns.iter().filter(|c| c.stones >= TALL && far(c.at, b.at) < COMES / 2.0 && reach(c.at)).max_by_key(|c| c.stones);
        Creed {
            root: (step, b.id),
            at: heap.filter(|_| b.creed.is_none()).map_or(here, |c| c.at),
            moves,
            name: self.luck.below(tongue::SOUNDS as usize) as u16,
            of,
            deep: 0.0,
        }
    }

    /// Somebody has made their moves at a spot that one of them holds to, and leaves a stone.
    pub(super) fn leaves_stone(&mut self, creed: &Creed, tribe: u8, step: u64) {
        if creed.deep < HOLDS {
            return;
        }
        if let Some(c) = self.cairns.iter_mut().find(|c| far(c.at, creed.at) < ABOUT / 2.0) {
            (c.stones, c.last) = (c.stones + 1, step);
            return;
        }
        if self.cairns.len() >= CAIRNS {
            // What nobody holds to goes first, and of those what was left alone longest. A new one has few stones, so they say nothing.
            let held = |c: &Cairn| self.bodies.iter().any(|b| b.creed.as_ref().is_some_and(|o| far(o.at, c.at) < ABOUT / 2.0));
            let least = (0..self.cairns.len()).min_by_key(|n| (held(&self.cairns[*n]), self.cairns[*n].last));
            least.map(|n| self.cairns.remove(n));
        }
        self.cairns.push(Cairn {
            root: creed.root,
            tribe,
            at: creed.at,
            stones: 1,
            last: step,
        });
    }

    /// What they hoped for came, or did not. `god` says that the god gave it, `angry` that it was harsh instead.
    pub(super) fn learns(&mut self, i: usize, hope: &Hope, good: bool, god: bool, angry: bool) {
        if !self.creeds {
            return;
        }
        let (what, weight) = (&hope.creed, if god { DIVINE } else { 1.0 });
        let own = self.bodies[i].creed.as_ref().map(|c| (c.root == what.root, c.deep));
        match own {
            Some((true, deep)) if !good => {
                let b = &mut self.bodies[i];
                b.moved(if angry { -SHAKEN } else { -DOUBTS * (1.0 - FIRM * deep) });
            }
            Some((true, _)) => {
                self.bodies[i].moved(DEEPENS * weight);
                if let Some(c) = &mut self.bodies[i].creed {
                    c.at = what.at;
                }
            }
            _ if !good => {}
            Some((false, deep)) if deep > FRESH || what.deep < deep => self.bodies[i].moved(-DOUBTS * weight),
            _ => {
                // Everybody in the ring saw the same, so it strikes all of them or none.
                let strikes = Chance::new(what.root.0, "creed", u64::from(what.root.1)).unit() < ROOTS * weight;
                if what.deep > 0.0 || strikes {
                    let mine = what.passed(FRESH * weight, &mut self.luck);
                    self.bodies[i].creed = Some(mine);
                }
            }
        }
    }

    /// The god did something where somebody holds to a spot. They hear of it from further off than of anything else.
    pub(super) fn at_their_spot(&mut self, step: u64, act: Act, at: [f32; 2]) {
        let much = match act {
            Act::Praised | Act::Healed | Act::Grown | Act::Rained => 0.25,
            Act::Starred => 0.5,
            Act::Scolded => -0.25,
            Act::Hurt | Act::Killed | Act::Struck => -SHAKEN,
            _ => return,
        };
        for n in 0..self.bodies.len() {
            let b = &mut self.bodies[n];
            let about = b.creed.as_ref().is_some_and(|c| far(c.at, at) < ABOUT);
            if about && far(b.at, at) < NOTICES {
                let root = b.creed.as_ref().map(|c| c.root);
                b.moved(much);
                // Only what strikes what the whole people holds to is harm done to it. Hard words are none.
                let harm = matches!(act, Act::Hurt | Act::Killed | Act::Struck);
                if let Some(s) = self.tribes[b.tribe as usize].creed.as_mut().filter(|s| harm && Some(s.root) == root) {
                    s.harmed = Some(step);
                }
            }
        }
        if act == Act::Struck {
            self.cairns.iter_mut().filter(|c| far(c.at, at) < ABOUT).for_each(|c| c.stones /= 2);
            self.cairns.retain(|c| c.stones > 0);
        }
    }

    /// A child grows up with what whoever raises it holds to.
    pub(super) fn brought_up(&mut self, parent: u32, child: usize) {
        let held = self.body(parent).and_then(|p| p.creed.clone());
        self.bodies[child].creed = held.map(|c| c.passed(c.deep * RAISED, &mut self.luck)).filter(|c| c.deep > FAINT);
    }

    /// Once a day everybody talks with one of their people, sooner with one they like, go by, or look up to for their age.
    pub(super) fn ponder(&mut self, step: u64) {
        if self.creeds {
            for i in 0..self.bodies.len() {
                self.bodies[i].moved(LASTS - 1.0);
                if self.bodies[i].days(step) >= WALKS {
                    self.asks_about_it(i, step);
                }
            }
        }
        for t in 0..self.tribes.len() {
            self.shares_creed(t, step);
        }
    }

    fn asks_about_it(&mut self, i: usize, step: u64) {
        let me = &self.bodies[i];
        let young = me.days(step) < GROWN;
        let weigh = |b: &Body| {
            let warm = (0.15 + me.likes(b.id) + me.heeds(b.id)).max(0.0);
            warm * if b.born < me.born { 1.0 } else { 0.4 }
        };
        let others: Vec<(usize, f32)> = (0..self.bodies.len())
            .filter(|j| *j != i && self.bodies[*j].tribe == me.tribe)
            .map(|j| (j, weigh(&self.bodies[j])))
            .collect();
        let mut draw = self.luck.unit() * others.iter().map(|o| o.1).sum::<f32>();
        let asked = others.iter().find(|o| {
            draw -= o.1;
            draw < 0.0
        });
        let Some((j, theirs)) = asked.and_then(|(j, _)| Some((*j, self.bodies[*j].creed.clone()?))) else {
            return;
        };
        let roll = self.luck.unit();
        match self.bodies[i].creed.clone() {
            None => {
                if roll < ASKED * theirs.deep * if young { YOUNG } else { 1.0 } {
                    self.bodies[i].creed = Some(theirs.passed(theirs.deep * TOLD, &mut self.luck));
                }
            }
            Some(own) if own.root == theirs.root => {
                self.bond(i, j, Tie::Views, AGREES);
                if theirs.deep > own.deep {
                    let deep = own.deep + (theirs.deep - own.deep) * 0.15;
                    self.bodies[i].creed = Some(Creed { deep, ..theirs });
                }
            }
            Some(own) => {
                if own.deep > HOLDS && theirs.deep > HOLDS {
                    self.bond(i, j, Tie::Views, -QUARRELS);
                }
                if roll < (theirs.deep - own.deep) * ASKED * 2.0 {
                    self.bodies[i].creed = Some(theirs.passed(theirs.deep * TOLD, &mut self.luck));
                }
            }
        }
    }

    /// The word most of a people have for it.
    fn called(&self, t: usize, root: (u64, u32)) -> tongue::Sound {
        let all: Vec<_> = self
            .bodies
            .iter()
            .filter(|b| b.tribe as usize == t && b.holds_to(root))
            .filter_map(|b| b.creed.as_ref().map(|c| c.name))
            .collect();
        all.iter().copied().max_by_key(|n| (all.iter().filter(|o| *o == n).count(), *n)).unwrap_or_default()
    }

    /// How many of the grown ones of a people hold to something, and how many there are.
    pub fn holders(&self, tribe: u8, root: (u64, u32), step: u64) -> (usize, usize) {
        let grown = self.bodies.iter().filter(|b| b.tribe == tribe && b.days(step) >= GROWN);
        grown.fold((0, 0), |n, b| (n.0 + usize::from(b.holds_to(root)), n.1 + 1))
    }

    /// How many of a people hold to something at this very spot.
    pub fn there(&self, tribe: u8, root: (u64, u32), at: [f32; 2]) -> usize {
        let own = self.bodies.iter().filter(|b| b.tribe == tribe && b.holds_to(root));
        own.filter(|b| b.creed.as_ref().is_some_and(|c| far(c.at, at) < ABOUT / 2.0)).count()
    }

    /// The spot most of them mean. What they meant so far stays unless more of them mean another.
    fn meant(&self, tribe: u8, root: (u64, u32), had: Option<[f32; 2]>) -> Option<[f32; 2]> {
        let (mut best, mut most) = (had, had.map_or(0, |at| self.there(tribe, root, at)));
        for c in self.bodies.iter().filter(|b| b.tribe == tribe && b.holds_to(root)).filter_map(|b| b.creed.as_ref()) {
            let many = self.there(tribe, root, c.at);
            if many > most {
                (best, most) = (Some(c.at), many);
            }
        }
        best
    }

    /// Is there one that half of a people holds to, or is the one they had gone?
    fn shares_creed(&mut self, t: usize, step: u64) {
        let tribe = t as u8;
        if let Some(had) = self.tribes[t].creed.clone() {
            let (hold, of) = self.holders(tribe, had.root, step);
            if of == 0 || hold as f32 >= of as f32 * LOST && hold > 0 {
                let name = self.called(t, had.root);
                self.tribes[t].creed = Some(Shared {
                    name: if hold > 0 { name } else { had.name },
                    at: self.meant(tribe, had.root, Some(had.at)).unwrap_or(had.at),
                    ..had
                });
                return;
            }
            self.tribes[t].creed = None;
            let god = had.harmed.is_some_and(|s| step < s + BLAMES * DAY_STEPS);
            self.tell(step, tribe, What::Lapsed { name: had.name, god });
        }
        let roots: std::collections::BTreeSet<_> = self.bodies.iter().filter(|b| b.tribe == tribe).filter_map(|b| b.creed.as_ref().map(|c| c.root)).collect();
        let found = roots.into_iter().find(|r| {
            let (hold, of) = self.holders(tribe, *r, step);
            hold >= FEWEST && hold as f32 >= of as f32 * SHARED
        });
        let Some(root) = found else { return };
        let name = self.called(t, root);
        // Whose it was before, if most have it from others.
        let own: Vec<u8> = self
            .bodies
            .iter()
            .filter(|b| b.tribe == tribe)
            .filter_map(|b| b.creed.as_ref().filter(|c| c.root == root).map(|c| c.of))
            .collect();
        let of = own.iter().copied().max_by_key(|o| (own.iter().filter(|x| *x == o).count(), *o));
        let at = self.meant(tribe, root, None).unwrap_or_default();
        self.tribes[t].creed = Some(Shared {
            root,
            name,
            at,
            since: step,
            harmed: None,
        });
        self.tell(
            step,
            tribe,
            What::Creed {
                who: root.1,
                name,
                from: of.filter(|o| *o != tribe),
            },
        );
    }

    pub(super) fn digest_creeds(&self, d: &mut Digest) {
        for (b, c) in self.bodies.iter().filter_map(|b| Some((b, b.creed.as_ref()?))) {
            d.number(u64::from(b.id));
            c.digest(d);
        }
        for c in &self.cairns {
            [u64::from(c.stones), u64::from(c.tribe), c.last, c.root.0, u64::from(c.root.1)].iter().for_each(|n| d.number(*n));
            c.at.iter().for_each(|x| d.real(*x));
        }
        for (t, c) in self.tribes.iter().enumerate().filter_map(|(t, tribe)| Some((t, tribe.creed.as_ref()?))) {
            c.at.iter().for_each(|x| d.real(*x));
            [t as u64, u64::from(c.name), c.root.0, u64::from(c.root.1), c.since, c.harmed.map_or(0, |h| h + 1)]
                .iter()
                .for_each(|n| d.number(*n));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::World;

    fn creed(n: u32, at: [f32; 2]) -> Creed {
        Creed {
            root: (1, n),
            at,
            moves: [0; 3],
            name: 1,
            of: 0,
            deep: 0.5,
        }
    }

    #[test]
    fn a_new_heap_has_a_place_when_the_land_is_full() {
        let mut w = World::new(1);
        for n in 0..=CAIRNS as u32 {
            let at = [n as f32 * 10.0, 0.0];
            (0..40 - n).for_each(|_| w.people.leaves_stone(&creed(n, at), 0, u64::from(n)));
            // Somebody still holds to the very first one.
            if n == 0 {
                w.people.bodies[0].creed = Some(creed(0, at));
            }
        }
        let has = |n: u32| w.people.cairns.iter().any(|c| c.root.1 == n);
        assert!(has(0) && !has(1) && has(CAIRNS as u32), "what nobody held to and nobody used longest had to go");
    }

    #[test]
    fn only_harm_to_what_they_all_hold_to_is_remembered() {
        let mut w = World::new(1);
        let (own, other) = (creed(1, w.people.bodies[0].at), creed(2, [0.0; 2]));
        let at = own.at;
        let share = |c: &Creed| Shared {
            root: c.root,
            name: 1,
            at: c.at,
            since: 0,
            harmed: None,
        };
        w.people.bodies[0].creed = Some(own.clone());
        let harmed = |w: &mut World, act: Act, all: &Creed| {
            w.people.tribes[0].creed = Some(share(all));
            w.people.at_their_spot(9, act, at);
            w.people.tribes[0].creed.as_ref().is_some_and(|c| c.harmed.is_some())
        };
        assert!(!harmed(&mut w, Act::Scolded, &own) && !harmed(&mut w, Act::Struck, &other) && harmed(&mut w, Act::Struck, &own));
    }
}
