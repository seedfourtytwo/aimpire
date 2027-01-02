//! Things the god shaped and set down among them.
//!
//! Nobody is told what a gift is for. Whoever finds it asks their own brain what it could be good for, tries it for that, and keeps it in mind
//! if it does more than what they had. Then it is a thing like any other: they make it again, change it, and others copy it.

use super::{body::far, body::Goal, ground, hands::Hands, names::Topic, stores::PUTS, tribe::kinds, People};
use crate::{
    craft::{
        thing::{near, N},
        Kind, Thing,
    },
    digest::Digest,
    land::Land,
    minds::{body::NEEDS, person::Known},
};
use serde::{Deserialize, Serialize};

/// How many gifts lie on the land at once. The oldest makes room.
pub(super) const MOST: usize = 6;
/// From how far somebody with nothing urgent to do comes to look, in metres, and how many uses one person tries.
const DRAWS: f32 = 14.0;
const TRIES: usize = 2;
/// How much more than before a gift must give to make them go on from it, and how much trust that earns.
const BETTER: f32 = 0.05;
const THANKS: f32 = 0.08;

/// Somebody tried a gift for something.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Use {
    pub step: u64,
    pub who: u32,
    pub tribe: u8,
    pub doing: u8,
    pub gave: [f32; NEEDS],
    /// How much more that was than the best they had for it.
    pub better: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Gift {
    pub work: u32,
    pub at: [f32; 2],
    pub step: u64,
    pub thing: Thing,
    pub uses: Vec<Use>,
    /// It is no gift but was left by this people, all of whom are gone.
    pub of: Option<u8>,
}

/// The thing these cells make, one number each: 0 for nothing, or one more than a stuff's place in `nature::ALL`. Touching cells of one stuff
/// are one piece. Nothing if it is no thing at all, or if part of it hangs in the air beside the rest.
fn shaped(cells: &[u8]) -> Option<Thing> {
    if cells.len() != N || cells.iter().all(|c| *c == 0) || cells.iter().any(|c| *c as usize > kinds().len()) {
        return None;
    }
    let mut thing = Thing::default();
    let mut piece = 0;
    for start in 0..N {
        if cells[start] == 0 || thing.full(start) {
            continue;
        }
        piece += 1;
        let stuff = thing.number(&kinds()[cells[start] as usize - 1]);
        let mut open = vec![start];
        while let Some(i) = open.pop() {
            if !thing.full(i) {
                thing.set(i, stuff, piece);
                open.extend(near(i).filter(|j| cells[*j] == cells[start]));
            }
        }
    }
    let mut joined = [false; N];
    let mut open = vec![cells.iter().position(|c| *c != 0)?];
    while let Some(i) = open.pop() {
        if !joined[i] {
            joined[i] = true;
            open.extend(near(i).filter(|j| cells[*j] != 0));
        }
    }
    let whole = cells.iter().zip(joined).all(|(c, j)| *c == 0 || j);
    (whole && thing.kinds.len() <= crate::craft::thing::KINDS).then_some(thing)
}

/// What the god can shape things of: all that can lie on the ground, in the order of `nature::ALL`.
pub fn stuffs() -> &'static [Kind] {
    kinds()
}

impl People {
    /// Set a shaped thing down. It can only be of what lies, or once lay, where some people lives.
    pub(super) fn give(&mut self, step: u64, at: [f32; 2], cells: &[u8], land: &Land) {
        let Some(thing) = shaped(cells) else { return };
        let all = self.tribes.iter().fold(0, |all, t| all | t.own());
        if thing.kinds.iter().any(|k| k.from & !all != 0) || !land.island.is_land(ground::cell(at)) {
            return;
        }
        if self.gifts.len() >= MOST {
            self.gifts.remove(0);
        }
        let work = self.minds.given(step, thing.clone());
        self.gifts.push(Gift {
            work,
            at,
            step,
            thing,
            uses: vec![],
            of: None,
        });
        self.keep_carved();
    }

    /// Somebody dreams of a shaped thing. Whoever is still carried has no ideas of their own yet, and nobody dreams of stuffs they do not know.
    pub(super) fn dream(&mut self, step: u64, who: u32, doing: usize, cells: &[u8]) {
        let (Some(thing), Some(_)) = (shaped(cells), self.body(who).filter(|b| !Self::is_carried(b, step))) else {
            return;
        };
        let hands = Hands {
            bodies: &mut self.bodies,
            tribes: &self.tribes,
            gives: 0.0,
            stands: false,
            skill: 0.0,
        };
        self.minds.inspire(who, doing, &thing, &hands);
    }

    /// Somebody with time on their hands sees a gift they have not yet made sense of, and goes there. Only what their own land could make.
    pub(super) fn finds(&mut self, i: usize) -> bool {
        if self.gifts.is_empty() {
            return false;
        }
        let b = &self.bodies[i];
        let tribe = &self.tribes[b.tribe as usize];
        if b.urge(self.minds.person(b.id).map(|p| &p.known)).is_some() {
            return false;
        }
        let new = |g: &&Gift| far(g.at, b.at) < DRAWS && g.uses.iter().filter(|u| u.who == b.id).count() < TRIES && tribe.can(&g.thing);
        let Some(g) = self.gifts.iter().filter(new).min_by(|a, c| far(a.at, b.at).total_cmp(&far(c.at, b.at))) else {
            return false;
        };
        let (cell, work) = (ground::cell(g.at), g.work);
        let hands = Hands {
            bodies: &mut self.bodies,
            tribes: &self.tribes,
            gives: 0.0,
            stands: false,
            skill: 0.0,
        };
        let id = hands.bodies[i].id;
        let Some(plan) = self.minds.wonder(id, work, |d| d != PUTS, &hands) else { return false };
        self.bodies[i].goal = Goal::Look { cell, plan: Box::new(plan) };
        true
    }

    /// Somebody tried what they took from a gift. If it did them good, they go on from it.
    pub(super) fn used_gift(&mut self, i: usize, step: u64, doing: usize, work: u32, gave: [f32; NEEDS], best: f32) -> bool {
        let Some(g) = self.gifts.iter_mut().find(|g| g.work == work) else { return false };
        let (who, better) = (self.bodies[i].id, gave.iter().sum::<f32>() - best);
        if g.uses.iter().any(|u| u.who == who && u.doing as usize == doing) {
            return false;
        }
        let tribe = self.bodies[i].tribe;
        let first = g.uses.iter().all(|u| u.better < better);
        g.uses.push(Use {
            step,
            who,
            tribe,
            doing: doing as u8,
            gave,
            better,
        });
        let relic = g.of.is_some();
        if better > BETTER {
            self.minds.shown(who, doing, &Known { work, gave, shown_by: None }, true);
            if !relic {
                self.bodies[i].trust = (self.bodies[i].trust + THANKS).min(1.0);
            }
            if first {
                self.minds.found_use(step, who, work, doing, gave);
            }
        }
        better > BETTER
    }

    /// Whoever saw it used has met the gift, and if it did them good they shout for the others.
    pub(super) fn speaks_of_gift(&mut self, i: usize, step: u64, doing: usize, work: u32, good: bool, saw: &[u32]) {
        let Some(at) = self.gifts.iter().find(|g| g.work == work).map(|g| g.at) else { return };
        for j in 0..self.bodies.len() {
            if j == i || saw.contains(&self.bodies[j].id) {
                self.met_with(j, step, Topic::Gift(work), Some(doing), &[]);
            }
        }
        if good {
            self.shouts(i, step, Topic::Gift(work), at);
        }
    }

    pub(super) fn digest_gifts(&self, d: &mut Digest) {
        for g in &self.gifts {
            d.number(u64::from(g.work));
            g.at.iter().for_each(|v| d.real(*v));
            g.uses.iter().for_each(|u| d.number(u64::from(u.who) << 8 | u64::from(u.doing)));
        }
    }
}
