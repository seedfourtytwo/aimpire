//! One person: a blank brain at birth, and everything they learn in their life.

use super::{
    body::NEEDS,
    brain::Brain,
    memory::{Lived, Memory},
    nature::{self, Nature},
    thought::UNIT,
};
use crate::{chance::Chance, digest::Digest};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// How many good things somebody has at hand for each doing.
const AT_HAND: usize = 2;
/// How many tries somebody gives a thing the god praised, if it does not get any better.
const PATIENCE: u8 = 30;
/// How much one use tells about how a doing goes these days, and how fast a bad time with it is forgotten, for each other thing they do.
const NOTICES: f32 = 0.3;
const FORGETS: f32 = 0.02;
/// Anything that does less good than this is not worth remembering.
const WORTH_KEEPING: f32 = 0.2;

/// How much being wrong by one unit puzzles them.
const PUZZLES: f32 = 1.5;

/// Where a liking or an idea came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Source {
    God,
    Person(u32),
}

/// A taste for a doing, whatever it brings. Below zero it is a dislike.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Liking {
    pub much: f32,
    pub from: Option<Source>,
    /// How much of it goes back to the god, through however many people it was handed down. It follows the taste and steers nothing.
    pub due: f32,
}

impl Liking {
    pub fn drift(&mut self, to: f32, share: f32, from: Source) {
        self.toward(to, share, from, if from == Source::God { to } else { 0.0 });
    }

    fn toward(&mut self, to: f32, share: f32, from: Source, due: f32) {
        if to != self.much {
            let was = self.much;
            self.much += (to - was) * share;
            // Whoever only weakens a taste did not give it.
            if self.much.abs() > was.abs() || self.much * was < 0.0 {
                self.from = Some(from);
            }
        }
        self.due += (due - self.due) * share;
        self.settle();
    }

    /// Nobody can owe the god more of a taste than they have.
    fn settle(&mut self) {
        self.due = self.due.clamp(self.much.min(0.0), self.much.max(0.0));
    }

    /// They came to like it by themselves.
    pub fn delight(&mut self, to: f32, share: f32) {
        if to > self.much {
            self.much += (to - self.much) * share;
            self.from = None;
            self.settle();
        }
    }

    /// It hurt. Nobody taught them that.
    pub fn sour(&mut self, to: f32, share: f32) {
        self.much += (to - self.much) * share;
        self.from = None;
        self.due *= 1.0 - share;
        self.settle();
    }

    /// What of it goes back to the god is gone.
    pub fn let_go(&mut self) {
        self.much -= self.due;
        self.due = 0.0;
        self.from = self.from.filter(|f| *f != Source::God);
    }

    /// Take on some of an elder's taste, and with it what of that taste goes back to the god.
    pub fn take_on(&mut self, elder: Liking, share: f32, who: u32) {
        self.toward(elder.much, share, Source::Person(who), elder.due);
    }
}

/// A piece of work somebody has at hand.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Known {
    pub work: u32,
    /// What it gave: as they saw it do for somebody else, until they use it themselves.
    pub gave: [f32; NEEDS],
    /// Whose example it was. Empty if they made it themselves.
    pub shown_by: Option<u32>,
}

impl Known {
    pub fn worth(&self) -> f32 {
        self.gave.iter().sum()
    }
}

/// What somebody did last, so that praise or scolding can land on it.
#[derive(Clone, Serialize, Deserialize)]
pub struct Last {
    pub doing: usize,
    /// What they used or made.
    pub known: Known,
    /// Empty if they used a thing as it was.
    pub senses: Vec<f32>,
    pub truth: f32,
    pub watched_by: Vec<u32>,
    /// Those of them who could get or make such a thing where they live.
    pub could_make: Vec<u32>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Person {
    pub id: u32,
    pub born: u64,
    pub nature: Nature,
    /// For each doing: how practised they are, 0 to 1. What they get out of a thing grows with it.
    pub skill: Vec<f32>,
    pub brain: Brain,
    pub memory: Memory,
    /// For each doing: how badly their guesses have been off lately. What puzzles them attracts them.
    pub puzzled: Vec<f32>,
    pub likes: Vec<Liking>,
    /// For each doing: how well they believe it goes in the circumstances they are in now. The world keeps this up to date.
    pub leans: Vec<f32>,
    /// For each doing: whether what it brings comes only later. It does not help against what they lack now.
    pub later: Vec<bool>,
    /// For each doing: the few things that did most good, best first.
    pub known: Vec<Vec<Known>>,
    /// For each doing: the thing the god praised last. They like to go on from it, even if it does no good yet.
    pub treasure: Vec<Option<Known>>,
    /// For each doing: how much of what they know it can give it gave them lately, 0 to 1. Picked trees and hard winters show here.
    pub lately: Vec<f32>,
    /// How many more tries they give each of those.
    pub patience: Vec<u8>,
    /// For each doing: how much praise they saw for it lately.
    pub praised: Vec<f32>,
    /// For each doing: how often they did it lately.
    pub did: Vec<f32>,
    /// What they have tried before, by doing and looks.
    pub tried: BTreeSet<(u8, u64)>,
    pub last: Option<Last>,
    pub luck: Chance,
}

impl Person {
    pub fn new(seed: u64, id: u32, born: u64, doings: usize, senses: usize, remembers: usize) -> Self {
        let mut luck = Chance::new(seed, "person", u64::from(id));
        Self {
            id,
            born,
            nature: Nature::default(),
            skill: vec![0.0; doings],
            brain: Brain::new(doings, senses + 1, &mut luck),
            memory: Memory::new(remembers),
            puzzled: vec![0.6; doings],
            likes: vec![Liking::default(); doings],
            leans: vec![0.0; doings],
            later: vec![false; doings],
            known: vec![vec![]; doings],
            treasure: vec![None; doings],
            lately: vec![1.0; doings],
            patience: vec![PATIENCE; doings],
            praised: vec![0.0; doings],
            did: vec![0.0; doings],
            tried: BTreeSet::new(),
            last: None,
            luck,
        }
    }

    pub fn best(&self, doing: usize) -> f32 {
        self.known[doing].first().map_or(0.0, Known::worth)
    }

    /// They used what they have for it, and it gave this share of what they know it can give.
    pub fn went_lately(&mut self, doing: usize, share: f32) {
        // Only the doing itself tells how it goes now, so the others slowly come to seem worth another try.
        for (d, l) in self.lately.iter_mut().enumerate() {
            let (to, pace) = if d == doing { (share.clamp(0.0, 1.0), NOTICES) } else { (1.0, FORGETS) };
            *l += (to - *l) * pace;
        }
    }

    /// Any piece of work they have at hand, for whatever doing.
    pub fn any_known(&mut self) -> Option<u32> {
        let count = self.known.iter().map(Vec::len).sum();
        if count == 0 {
            return None;
        }
        let i = self.luck.below(count);
        self.known.iter().flatten().nth(i).map(|k| k.work)
    }

    /// Learn from one try, their own or one they watched: how much more, or less, the thing gave than what it was changed from.
    /// That stays true for a whole life. What they learned before, how much it beat the best they had, turned false whenever they got better,
    /// and after a life of that they judged changes hardly better than a newborn.
    /// Returns what they took it for.
    pub fn learn(&mut self, senses: &[f32], doing: usize, gained: f32, lived: Lived, go_over: usize) -> f32 {
        let truth = (gained * UNIT).clamp(-2.0 * UNIT, 2.0 * UNIT);
        let surprise = self.brain.learn(doing, senses, truth);
        self.puzzled[doing] += (surprise * PUZZLES - self.puzzled[doing]) * 0.1;
        self.memory.add(doing, senses, truth, lived);
        self.memory.go_over(go_over, &mut self.brain, &mut self.luck);
        truth
    }

    /// They hear how a try went that somebody else lived through, and take it in as if they had watched.
    pub fn hears(&mut self, doing: usize, senses: &[f32], truth: f32, lived: Lived) {
        self.brain.learn(doing, senses, truth);
        self.memory.add(doing, senses, truth, lived);
        self.memory.go_over(3, &mut self.brain, &mut self.luck);
    }

    /// Keep it at hand if it is among the best they know for this doing.
    pub fn keep(&mut self, doing: usize, new: Known) {
        let row = &mut self.known[doing];
        if new.worth() <= WORTH_KEEPING || row.iter().any(|k| k.work == new.work) || (row.len() == AT_HAND && new.worth() <= row[AT_HAND - 1].worth()) {
            return;
        }
        let at = row.iter().position(|k| k.worth() < new.worth()).unwrap_or(row.len());
        row.insert(at, new);
        row.truncate(AT_HAND);
    }

    /// Is this the thing the god praised?
    pub fn treasures(&self, doing: usize, known: Option<&Known>) -> bool {
        known.is_some_and(|k| self.treasure[doing].as_ref().is_some_and(|t| t.work == k.work))
    }

    /// They changed what the god had praised. If it got better they go on from that; if it never does, they let it go.
    pub fn went_on(&mut self, doing: usize, made: &Known) {
        let Some(had) = &mut self.treasure[doing] else { return };
        if made.worth() > had.worth() + 0.02 {
            *had = made.clone();
            self.patience[doing] = PATIENCE;
        } else {
            self.patience[doing] = self.patience[doing].saturating_sub(1);
            if self.patience[doing] == 0 {
                self.treasure[doing] = None;
            }
        }
    }

    /// How clear the god's praise is to them, 0 to 1. A doing that is praised far more often than they do it anyway is singled out.
    /// Praise for everything alike says nothing, and praise for what they do all day says little. Scolding is always clear.
    pub fn heed(&mut self, doing: usize, much: f32) -> f32 {
        if much <= 0.0 {
            return 1.0;
        }
        self.praised.iter_mut().for_each(|p| *p *= 0.95);
        self.praised[doing] += 1.0;
        self.clear(doing)
    }

    /// The same for a doing, without praising it.
    pub fn clear(&self, doing: usize) -> f32 {
        let all = |row: &[f32]| row.iter().sum::<f32>();
        // One doing in nine, until they have lived a little.
        let usual = (self.did[doing] + 1.0) / (all(&self.did) + self.did.len() as f32);
        let praised = (self.praised[doing] + usual * 0.2) / (all(&self.praised) + 0.2);
        ((praised / usual - 1.3) / 2.0).clamp(0.0, 1.0)
    }

    /// They did something, whatever came of it.
    pub fn has_done(&mut self, doing: usize) {
        self.did.iter_mut().for_each(|d| *d *= 0.98);
        self.did[doing] += 1.0;
        nature::practise(&mut self.skill, doing);
    }

    /// The god praised this thing, or scolded it.
    pub fn treasure(&mut self, doing: usize, known: &Known, much: f32, clear: f32) {
        if much > 0.0 && self.luck.unit() > clear {
            return;
        }
        let had = &mut self.treasure[doing];
        self.patience[doing] = PATIENCE;
        if much > 0.0 {
            *had = Some(known.clone());
        } else if had.as_ref().is_some_and(|k| k.work == known.work) {
            *had = None;
        }
    }

    /// They used something they have and now know what it does for them, here. It may not be the best after all.
    pub fn felt(&mut self, doing: usize, work: u32, gave: [f32; NEEDS]) {
        let row = &mut self.known[doing];
        let Some(used) = row.iter_mut().find(|k| k.work == work) else { return };
        used.gave = gave;
        row.sort_by(|a, b| b.worth().total_cmp(&a.worth()));
        row.retain(|k| k.worth() > WORTH_KEEPING);
    }

    pub fn digest(&self, digest: &mut Digest) {
        digest.number(u64::from(self.id));
        digest.number(self.born);
        self.brain.digest(digest);
        self.memory.digest(digest);
        self.nature.digest(digest);
        self.skill.iter().for_each(|s| digest.real(*s));
        self.puzzled.iter().chain(self.likes.iter().map(|l| &l.much)).for_each(|x| digest.real(*x));
        for (doing, row) in self.known.iter().enumerate() {
            for k in row {
                digest.number(doing as u64);
                digest.number(u64::from(k.work));
                k.gave.iter().for_each(|x| digest.real(*x));
                digest.number(k.shown_by.map_or(0, |p| u64::from(p) + 1));
            }
        }
        self.praised.iter().chain(&self.did).chain(&self.lately).for_each(|p| digest.real(*p));
        self.patience.iter().for_each(|p| digest.number(u64::from(*p)));
        for treasure in &self.treasure {
            digest.number(treasure.as_ref().map_or(0, |k| u64::from(k.work)));
        }
        for liking in &self.likes {
            digest.number(match liking.from {
                None => 0,
                Some(Source::God) => 1,
                Some(Source::Person(p)) => u64::from(p) + 2,
            });
            digest.real(liking.due);
        }
        if let Some(last) = &self.last {
            digest.number(last.doing as u64);
            digest.number(u64::from(last.known.work));
            digest.real(last.truth);
        }
        for (doing, looks) in &self.tried {
            digest.number(u64::from(*doing));
            digest.number(*looks);
        }
        digest.number(self.luck.clone().draw());
    }
}
