//! Names made of words they already know.
//!
//! Something turns up that nobody has a word for: a god, a neighbour, a thing that fell from the sky. Whoever speaks of it puts two words
//! together, and the others guess from the parts what is meant. What they go by is only what each of them has met it with: `Notion` holds, for
//! one thing, how often everything they have words for was part of it.
//!
//! Nobody has a rule for how words go together. Each only has a leaning which of the two says more, the first or the second. It starts even and
//! moves with what they find out was meant. Whoever speaks says what they would understand themselves.

use super::tongue::{Sound, Tongue};
use crate::{chance::Chance, digest::Digest, maths::pow};
use serde::{Deserialize, Serialize};

/// How far the leaning moves with one name they find out the meaning of.
const LEANS: f32 = 0.06;
/// How far it may go: the lesser word always says something.
const MOST: f32 = 0.85;
/// A doing nobody has met with anything counts as if it went with everything this much.
const COMMON: f32 = 0.05;
/// How sharply somebody tells a good fit from a bad one.
const KEEN: f32 = 1.5;
/// Nor if it is not yet clear to whoever makes it up.
const CLEAR: f32 = 0.5;
/// A word is only used for a name if it was part of the thing in this share of the meetings, or more.
const BELONGS: f32 = 0.1;
/// How many pairs somebody turns over in their mind before they speak.
const TURNS: usize = 24;

/// Two sounds, in the order they are said.
pub type Name = [Sound; 2];

/// What one thing goes with, for one person: for everything they could have a word for, in what share of the meetings it was there.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Notion(pub Vec<f32>);

impl Notion {
    /// They met it, and all of this was part of it, out of so many things they have words for. `much` is what this counts against all before.
    pub fn meet(&mut self, parts: &[usize], all: usize, much: f32) {
        if self.0.is_empty() {
            self.0 = vec![0.0; all];
            parts.iter().for_each(|p| self.0[*p] = 1.0);
        }
        for (d, v) in self.0.iter_mut().enumerate() {
            *v += (f32::from(u8::from(parts.contains(&d))) - *v) * much;
        }
    }
    fn of(&self, doing: usize) -> f32 {
        self.0.get(doing).copied().unwrap_or(0.0)
    }
}

/// The words somebody has: for what they do, and for what they sense. Meanings are counted through, doings first.
#[derive(Clone, Copy)]
pub struct Words<'a> {
    pub does: &'a Tongue,
    pub senses: &'a Tongue,
    pub doings: usize,
}

impl Words<'_> {
    pub fn understand(&self, sound: Sound) -> Option<usize> {
        let (a, b) = (self.does.understand(sound), self.senses.understand(sound).map(|u| (u.0 + self.doings, u.1)));
        a.into_iter().chain(b).reduce(|a, b| if b.1 > a.1 { b } else { a }).map(|u| u.0)
    }
    fn word_for(&self, what: usize) -> Option<Sound> {
        let word = if what < self.doings { self.does.word_for(what) } else { self.senses.word_for(what - self.doings) };
        word.filter(|w| w.1 > CLEAR).map(|w| w.0).filter(|s| self.understand(*s) == Some(what))
    }
}

/// How much each doing goes with things in general.
fn usual(things: &[&Notion]) -> Vec<f32> {
    let doings = things.iter().map(|t| t.0.len()).max().unwrap_or(0);
    (0..doings).map(|d| things.iter().map(|t| t.of(d)).sum::<f32>() / things.len() as f32).collect()
}

/// How somebody puts words together.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Habit {
    /// How much the first word says, from 0 to 1. The second says the rest.
    pub first: f32,
}

impl Default for Habit {
    fn default() -> Self {
        Self { first: 0.5 }
    }
}

impl Habit {
    /// How well two parts, in this order, fit a thing. What goes with everything says nothing, so each counts by how much more it belongs to
    /// this thing than to the others. Somebody who knows only one of the words goes by that.
    fn fits(&self, parts: [Option<usize>; 2], thing: &Notion, usual: &[f32]) -> f32 {
        let more = |p: Option<usize>, says: f32| p.map_or(1.0, |p| pow((thing.of(p) + COMMON) / (usual[p] + COMMON), 2.0 * KEEN * says));
        more(parts[0], self.first) * more(parts[1], 1.0 - self.first)
    }

    /// Which of the things they know of it must be, and how sure they are, 0 to 1. None if the words say nothing to them.
    pub fn guess(&self, name: Name, words: Words, things: &[&Notion]) -> Option<(usize, f32)> {
        self.pick(name.map(|n| words.understand(n)), things)
    }

    fn pick(&self, parts: [Option<usize>; 2], things: &[&Notion]) -> Option<(usize, f32)> {
        if parts == [None; 2] {
            return None;
        }
        let usual = usual(things);
        let fit: Vec<f32> = things.iter().map(|t| self.fits(parts, t, &usual)).collect();
        let best = (0..fit.len()).max_by(|a, b| fit[*a].total_cmp(&fit[*b]))?;
        Some((best, fit[best] / fit.iter().sum::<f32>()))
    }

    /// Two words for a thing that has none: of some that come to mind, those by which they would best know it themselves.
    pub fn coin(&self, thing: usize, things: &[&Notion], words: Words, taken: &[Name], luck: &mut Chance) -> Option<Name> {
        let doings = things[thing].0.len();
        let known: Vec<(usize, Sound)> = (0..doings).filter(|d| things[thing].of(*d) > BELONGS).filter_map(|d| Some((d, words.word_for(d)?))).collect();
        if known.len() < 2 {
            return None;
        }
        let usual = usual(things);
        let mut best: Option<(f32, Name)> = None;
        for _ in 0..TURNS {
            let (a, b) = (known[luck.below(known.len())], known[luck.below(known.len())]);
            if a.0 == b.0 || taken.contains(&[a.1, b.1]) {
                continue;
            }
            let parts = [Some(a.0), Some(b.0)];
            let Some((which, sure)) = self.pick(parts, things) else { continue };
            let worth = if which == thing { 1.0 + sure } else { self.fits(parts, things[thing], &usual) * 0.01 };
            if best.is_none_or(|(w, _)| worth > w) {
                best = Some((worth, [a.1, b.1]));
            }
        }
        best.map(|b| b.1)
    }

    /// They found out what a name meant. Whichever word said more about it, they listen to more from now on.
    pub fn learn(&mut self, name: Name, words: Words, thing: usize, things: &[&Notion]) {
        let (Some(a), Some(b)) = (words.understand(name[0]), words.understand(name[1])) else { return };
        let usual = usual(things);
        let says = |d: usize| things[thing].of(d) / (usual[d] + COMMON);
        let (a, b) = (says(a), says(b));
        if a + b <= 0.0 {
            return;
        }
        self.first = (self.first + LEANS * ((a - b) / (a + b) * 2.0).clamp(-1.0, 1.0)).clamp(1.0 - MOST, MOST);
    }

    pub fn digest(&self, digest: &mut Digest) {
        digest.real(self.first);
    }
}
