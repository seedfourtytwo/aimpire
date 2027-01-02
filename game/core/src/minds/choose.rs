//! How somebody decides: first what to do, then whether to use what they have or to change it.

use super::{
    body::{Body, NEEDS},
    nature::got,
    person::{Known, Person},
    thought::UNIT,
    Work,
};
use crate::maths;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// How many changes somebody imagines before trying one.
pub const IDEAS: usize = 24;
/// How often they think of working on a thing with another one.
const TOOLS: f32 = 0.25;
/// How often somebody goes on from what the god praised, if there is such a thing.
const GO_ON: f32 = 0.8;

/// Why somebody chose this doing. The shares let the game show the reason.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Why {
    /// No reason: now and then people just do something.
    pub whim: bool,
    pub need: f32,
    pub puzzled: f32,
    pub liking: f32,
    /// What they believe about doing this in such circumstances: above zero they expect it to go well.
    pub belief: f32,
    /// Somebody's call, or a carved word, brought them here.
    pub called: bool,
}

/// What somebody is about to try. The arrays are used again for every choice, so choosing makes no garbage.
pub struct Idea<T> {
    pub thing: T,
    pub from: Option<Known>,
    pub senses: Vec<f32>,
    pub(super) looks: u64,
    pub(super) good: bool,
    /// What the brain hoped for, without minding whether they tried it before.
    pub(super) hope: f32,
    /// What the thing they would change gives.
    pub(super) had: f32,
    /// It came to them in a dream.
    pub(super) dreamt: bool,
    /// What they would work on it with.
    pub(super) with: Option<u32>,
    new_to_it: bool,
}

/// And whether the last choice was made without weighing them.
pub struct Ideas<T>(pub Vec<Idea<T>>, pub bool);

impl<T> Default for Ideas<T> {
    fn default() -> Self {
        Self(vec![], false)
    }
}

impl Why {
    pub fn pull(&self) -> f32 {
        self.need + self.puzzled + self.liking + self.belief
    }
}

/// How much good something does this body now. A strong need counts far more than a mild one.
fn good_now(gave: &[f32; NEEDS], wants: &[f32; NEEDS]) -> f32 {
    gave.iter().zip(wants).map(|(g, w)| if *g > 0.0 { g.min(4.0) * (0.05 + 1.6 * w * w) } else { *g }).sum()
}

/// What draws them to one doing.
pub(super) fn why(person: &Person, wants: &[f32; NEEDS], d: usize) -> Why {
    Why {
        whim: false,
        need: person.known[d]
            .first()
            .filter(|_| !person.later[d])
            .map_or(0.05, |k| good_now(&got(k.gave, person.skill[d]).map(|g| g * person.lately[d]), wants)),
        puzzled: person.nature.puzzles() * person.puzzled[d].min(1.0),
        liking: person.likes[d].much.clamp(-0.6, 0.6),
        belief: person.leans[d],
        called: false,
    }
}

/// Would they rather do this than most other things right now? Somebody who is called asks themselves that.
/// `eager` is how much less than the best it may draw them.
pub fn tempted(person: &Person, wants: &[f32; NEEDS], doing: usize, eager: f32) -> Option<Why> {
    let all: Vec<f32> = (0..person.known.len()).map(|d| why(person, wants, d).pull()).collect();
    let top = all.iter().copied().fold(f32::MIN, f32::max);
    (all[doing] > top - eager).then(|| Why {
        called: true,
        ..why(person, wants, doing)
    })
}

/// Pick a doing: what the body needs and they have something for, what puzzles them, and what they like.
pub fn doing(person: &mut Person, wants: &[f32; NEEDS]) -> (usize, Why) {
    let doings = person.known.len();
    if person.luck.unit() < person.nature.whims() {
        let why = Why { whim: true, ..Why::default() };
        return (person.luck.below(doings), why);
    }
    let roll = person.luck.unit();
    let why = |d: usize| why(person, wants, d);
    let pull = |d: usize| why(d).pull();
    let top = (0..doings).map(pull).fold(f32::MIN, f32::max);
    let sways = person.nature.sways();
    let weight = |d: usize| maths::exp((pull(d) - top) / sways);
    let mut left = roll * (0..doings).map(weight).sum::<f32>();
    let mut pick = doings - 1;
    for d in 0..doings {
        left -= weight(d);
        if left <= 0.0 {
            pick = d;
            break;
        }
    }
    (pick, why(pick))
}

/// Imagine changes and pick one. Returns its place in `ideas`, or nothing if none was possible.
/// A dream is one more thing they imagine, and they weigh it like the others.
/// `blind` skips the brain: the first possible change is taken. Tests use it to prove that brains are worth having.
pub fn change<B: Body>(person: &mut Person, doing: usize, body: &B, works: &BTreeMap<u32, Work<B::Thing>>, ideas: &mut Ideas<B::Thing>, dream: Option<&B::Thing>, blind: bool) -> Option<usize> {
    let blind = blind || person.luck.unit() < 0.1;
    if ideas.0.is_empty() {
        ideas.0.extend((0..IDEAS).map(|_| Idea {
            thing: body.nothing(),
            from: None,
            senses: vec![0.0; body.senses() + 1],
            looks: 0,
            good: false,
            hope: 0.0,
            had: 0.0,
            dreamt: false,
            with: None,
            new_to_it: false,
        }));
    }
    ideas.1 = blind;
    let (nothing, best) = (body.nothing(), person.best(doing));
    let mut pick: Option<(usize, f32)> = None;
    for (i, idea) in ideas.0.iter_mut().enumerate() {
        // What the god praised comes first, whether it does any good yet or not.
        // Otherwise mostly build on something that already works, now and then on something made for another doing or on nothing.
        let row = person.known[doing].len();
        idea.dreamt = i == 0 && dream.is_some();
        idea.from = if idea.dreamt {
            person.known[doing].first().cloned()
        } else if person.treasure[doing].is_some() && person.luck.unit() < GO_ON {
            person.treasure[doing].clone()
        } else if person.luck.unit() >= 0.85 {
            None
        } else if row > 0 && person.luck.unit() < 0.8 {
            let at = person.luck.below(row);
            Some(person.known[doing][at].clone())
        } else {
            person.any_known().and_then(|w| person.known.iter().flatten().find(|k| k.work == w).cloned())
        };
        let from = idea.from.as_ref().map_or(&nothing, |k| &works[&k.work].thing);
        idea.thing.clone_from(from);
        // What was made for something else has never been tried for this.
        let own = idea.from.as_ref().filter(|k| works[&k.work].doing == doing);
        idea.had = own.map_or(0.0, Known::worth);
        idea.new_to_it = own.is_none() && idea.from.is_some();
        let changes = match idea.from {
            Some(_) => 1 + usize::from(person.luck.unit() < 0.3) + usize::from(person.luck.unit() < 0.1),
            None => 1 + person.luck.below(4),
        };
        idea.good = idea.dreamt;
        if let Some(dream) = dream.filter(|_| idea.dreamt) {
            idea.thing.clone_from(dream);
        }
        idea.with = None;
        for _ in 0..if idea.dreamt { 0 } else { changes } {
            let other = person.any_known();
            let thing = other.map(|w| &works[&w].thing);
            if let Some(tool) = thing.filter(|_| idea.with.is_none() && person.luck.unit() < TOOLS) {
                if body.shape(&mut idea.thing, tool, &mut person.luck) {
                    (idea.with, idea.good) = (other, true);
                    continue;
                }
            }
            idea.good = body.change(&mut idea.thing, thing, person.id, &mut person.luck);
        }
        if !idea.good {
            continue;
        }
        idea.looks = body.looks(&idea.thing);
        let again = person.tried.contains(&(doing as u8, idea.looks));
        if blind {
            // Even blind choice remembers what it tried, so the comparison is fair.
            if pick.is_none() || !again {
                pick = Some((i, 0.0));
            }
            if !again {
                break;
            }
            continue;
        }
        idea.feel(from, body);
        let (gain, doubt) = person.brain.weigh(doing, &idea.senses);
        idea.hope = idea.had + gain / UNIT - best;
        // What they cannot be sure of might turn out a leap, and that is worth more than a small gain they can count on.
        let hope = idea.hope + doubt / UNIT - if again { 0.3 } else { 0.0 };
        if pick.is_none_or(|(_, most)| hope > most) {
            pick = Some((i, hope));
        }
    }
    let (at, _) = pick?;
    let idea = &mut ideas.0[at];
    if blind {
        let from = idea.from.as_ref().map_or(&nothing, |k| &works[&k.work].thing);
        idea.feel(from, body);
        idea.hope = idea.had + person.brain.guess(doing, &idea.senses) / UNIT - best;
    }
    person.tried.insert((doing as u8, idea.looks));
    Some(at)
}

impl<T> Idea<T> {
    fn feel<B: Body<Thing = T>>(&mut self, from: &T, body: &B) {
        let last = self.senses.len() - 1;
        body.sense(from, &self.thing, &mut self.senses[..last]);
        self.senses[last] = f32::from(u8::from(self.new_to_it));
    }
}
