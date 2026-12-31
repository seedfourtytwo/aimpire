//! Minds. Everybody starts with a blank brain and learns for as long as they live.
//!
//! A person guesses one thing: *how much better than my best would this change be?* That question is the whole trick.
//! Brains that guess what a thing will do turn timid, and invent worse than blind luck (see `prototypes/open-workshop`).
//!
//! Minds never see the world itself, only what [`body::Body`] lets through. They give back [`Tried`] notes, which
//! hold the reason, the earlier thing and the example or praise behind every try, so the game can always show why.

pub mod body;
pub mod brain;
pub mod choose;
pub mod memory;
pub mod person;

use crate::digest::Digest;
use body::{Body, NEEDS};
use choose::{Ideas, Why};
use person::{Known, Last, Person, Source};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// How far praise and scolding pull a liking, for praise of size one.
const TASTE: f32 = 2.0;

/// Something somebody made that at least one person keeps, or that a kept thing grew from.
#[derive(Clone, Serialize, Deserialize)]
pub struct Work<T> {
    pub thing: T,
    pub doing: usize,
    pub maker: u32,
    /// The earlier work it was changed from.
    pub from: Option<u32>,
    pub gave: [f32; NEEDS],
    pub step: u64,
}

/// A note of one try, for the log, the drawings and the "why" view.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tried {
    pub step: u64,
    pub who: u32,
    pub doing: usize,
    /// The work that was used or made. It is only in [`Minds::works`] if somebody kept it.
    pub work: u32,
    /// False if they used a thing just as it was.
    pub changed: bool,
    /// The earlier work this one was changed from.
    pub from: Option<u32>,
    /// Whose example that earlier work was.
    pub shown_by: Option<u32>,
    pub why: Why,
    /// Who gave them their liking for this doing.
    pub liking_from: Option<Source>,
    pub gave: [f32; NEEDS],
    /// How much better it was than anything this person had. Zero or less if it was not.
    pub better: f32,
}

/// Settings that tests change to see what matters. The game uses the defaults.
#[derive(Clone, Serialize, Deserialize)]
pub struct Habits {
    /// Changes are picked by chance instead of by the brain.
    pub blind: bool,
    /// How many tries somebody remembers.
    pub remembers: usize,
}

impl Default for Habits {
    fn default() -> Self {
        Self { blind: false, remembers: 1500 }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(bound(serialize = "T: Serialize", deserialize = "T: serde::de::DeserializeOwned"))]
pub struct Minds<T> {
    seed: u64,
    pub habits: Habits,
    /// In order of birth.
    pub people: Vec<Person>,
    /// Kept works by number. A sorted map, so walking it is the same everywhere.
    pub works: BTreeMap<u32, Work<T>>,
    /// What each person made last, by person, even if nobody keeps it: the god may still praise it.
    pub last_made: BTreeMap<u32, Work<T>>,
    next_person: u32,
    next_work: u32,
    #[serde(skip)]
    ideas: Ideas<T>,
}

impl<T: Clone> Minds<T> {
    pub fn new(seed: u64, habits: Habits) -> Self {
        Self {
            seed,
            habits,
            people: vec![],
            works: BTreeMap::new(),
            last_made: BTreeMap::new(),
            next_person: 0,
            next_work: 1,
            ideas: Ideas::default(),
        }
    }

    fn at(&self, id: u32) -> Option<usize> {
        self.people.binary_search_by_key(&id, |p| p.id).ok()
    }

    pub fn person(&self, id: u32) -> Option<&Person> {
        self.at(id).map(|i| &self.people[i])
    }

    /// A child with a blank brain. If somebody raises it, it is shown some of the best things they have.
    pub fn birth<B: Body<Thing = T>>(&mut self, step: u64, raised_by: Option<u32>, body: &B) -> u32 {
        let id = self.next_person;
        self.next_person += 1;
        let mut child = Person::new(self.seed, id, step, body.doings(), body.senses(), self.habits.remembers);
        if let Some(elder) = raised_by.and_then(|e| self.person(e)) {
            for (doing, row) in elder.known.iter().enumerate() {
                if let Some(best) = row.first().filter(|_| child.luck.unit() < 0.6) {
                    child.keep(
                        doing,
                        Known {
                            shown_by: Some(elder.id),
                            ..best.clone()
                        },
                    );
                }
            }
            for (doing, treasure) in elder.treasure.iter().enumerate() {
                if let Some(known) = treasure.as_ref().filter(|_| child.luck.unit() < 0.6) {
                    child.treasure[doing] = Some(Known {
                        shown_by: Some(elder.id),
                        ..known.clone()
                    });
                }
            }
        }
        self.people.push(child);
        id
    }

    /// Somebody dies. What only they knew is lost, unless a thing others keep grew from it.
    pub fn death(&mut self, id: u32) {
        if let Some(i) = self.at(id) {
            self.people.remove(i);
            self.last_made.remove(&id);
            self.forget();
        }
    }

    /// Drop works that nobody keeps and that no kept work grew from.
    fn forget(&mut self) {
        let mut keep = std::collections::BTreeSet::new();
        // What somebody used last, or changed last, may still be praised.
        let last = |p: &Person| {
            [
                p.last.as_ref().map(|l| l.known.work).filter(|w| self.works.contains_key(w)),
                self.last_made.get(&p.id).and_then(|w| w.from),
            ]
        };
        let have = self.people.iter().flat_map(|p| p.known.iter().flatten().chain(p.treasure.iter().flatten())).map(|k| k.work);
        for work in have.chain(self.people.iter().flat_map(last).flatten()) {
            let mut next = Some(work);
            while let Some(work) = next.filter(|w| keep.insert(*w)) {
                next = self.works[&work].from;
            }
        }
        self.works.retain(|work, _| keep.contains(work));
    }

    /// One person decides, does it, feels it and learns. Those who watch learn too. `watchers` is up to the world: who is near and looking.
    pub fn act<B: Body<Thing = T>>(&mut self, step: u64, who: u32, watchers: &[u32], body: &mut B) -> Option<Tried> {
        let i = self.at(who)?;
        let person = &mut self.people[i];
        let (doing, why) = choose::doing(person, &body.wants(who));
        let liking_from = person.likes[doing].from.filter(|_| why.liking != 0.0);
        let mut note = Tried {
            step,
            who,
            doing,
            work: 0,
            changed: false,
            from: None,
            shown_by: None,
            why,
            liking_from,
            gave: [0.0; NEEDS],
            better: 0.0,
        };
        // Often what they have is good enough, and they just use it.
        if !person.known[doing].is_empty() && person.luck.unit() < 0.2 {
            let used = person.known[doing][0].clone();
            note.work = used.work;
            note.shown_by = used.shown_by;
            note.gave = body.attempt(who, &self.works[&used.work].thing, doing);
            person.felt(doing, note.gave);
            let used = Known { gave: note.gave, ..used };
            let thing = self.works[&used.work].thing.clone();
            person.last = Some(Last {
                doing,
                known: used.clone(),
                could_make: watchers.iter().copied().filter(|w| body.within_reach(*w, &thing)).collect(),
                senses: vec![],
                truth: 0.0,
                watched_by: watchers.to_vec(),
            });
            self.show(who, watchers, doing, &used, &thing, &[], body);
            return Some(note);
        }
        let at = choose::change(person, doing, body, &self.works, &mut self.ideas, self.habits.blind)?;
        let idea = &self.ideas.0[at];
        note.changed = true;
        note.from = idea.from.as_ref().map(|k| k.work);
        note.shown_by = idea.from.as_ref().and_then(|k| k.shown_by);
        note.work = self.next_work;
        self.next_work += 1;
        note.gave = body.attempt(who, &idea.thing, doing);
        let made = Known {
            work: note.work,
            gave: note.gave,
            shown_by: None,
        };
        note.better = made.worth() - person.best(doing);
        let truth = person.learn(&idea.senses, doing, made.worth(), 10);
        person.last = Some(Last {
            doing,
            known: made.clone(),
            could_make: watchers.iter().copied().filter(|w| body.within_reach(*w, &idea.thing)).collect(),
            senses: idea.senses.clone(),
            truth,
            watched_by: watchers.to_vec(),
        });
        person.keep(doing, made.clone());
        let work = Work {
            thing: idea.thing.clone(),
            doing,
            maker: who,
            from: note.from,
            gave: note.gave,
            step,
        };
        let senses = idea.senses.clone();
        self.show(who, watchers, doing, &made, &work.thing, &senses, body);
        if self.people.iter().any(|p| p.known[doing].iter().any(|k| k.work == note.work)) {
            self.works.insert(note.work, work.clone());
        }
        self.last_made.insert(who, work);
        Some(note)
    }

    /// Others watch: they learn from it, may take it over, and the younger ones pick up the elder's taste.
    #[allow(clippy::too_many_arguments)]
    fn show<B: Body<Thing = T>>(&mut self, who: u32, watchers: &[u32], doing: usize, known: &Known, thing: &T, senses: &[f32], body: &B) {
        let Some(i) = self.at(who) else { return };
        let (born, taste) = (self.people[i].born, self.people[i].likes[doing].much);
        for w in watchers.iter().filter(|w| **w != who) {
            let Some(j) = self.at(*w) else { continue };
            let watcher = &mut self.people[j];
            if !senses.is_empty() {
                watcher.learn(senses, doing, known.worth(), 3);
            }
            if watcher.born > born {
                watcher.likes[doing].drift(taste, 0.1, Source::Person(who));
            }
            if body.within_reach(*w, thing) {
                watcher.keep(doing, Known { shown_by: Some(who), ..known.clone() });
            }
        }
    }

    /// The god praises (above zero) or scolds (below zero) what somebody did last. Those who watched it take some of it in.
    ///
    /// Praise does two things: they come to like the doing, and they treasure the thing and go on from it, even if it does no good yet.
    /// That is how a god helps with things that only work once several steps are right.
    pub fn praise(&mut self, who: u32, much: f32) {
        let Some(i) = self.at(who) else { return };
        let person = &mut self.people[i];
        let Some(last) = person.last.clone() else { return };
        person.likes[last.doing].drift(much * TASTE, 0.2, Source::God);
        if !last.senses.is_empty() {
            person.brain.learn(&last.senses, last.truth + much);
            person.memory.add(&last.senses, last.truth + much);
        }
        person.treasure(last.doing, &last.known, much);
        for w in last.watched_by.iter().filter(|w| **w != who) {
            if let Some(j) = self.at(*w) {
                self.people[j].likes[last.doing].drift(much * TASTE, 0.1, Source::God);
                if last.could_make.contains(w) {
                    let known = Known {
                        shown_by: Some(who),
                        ..last.known.clone()
                    };
                    self.people[j].treasure(last.doing, &known, much);
                }
            }
        }
        if much > 0.0 && !self.works.contains_key(&last.known.work) {
            self.works.insert(last.known.work, self.last_made[&who].clone());
        }
    }

    /// Everything that makes these minds what they are, for the world's fingerprint.
    pub fn digest(&self, digest: &mut Digest) {
        digest.number(u64::from(self.next_work));
        for person in &self.people {
            person.digest(digest);
        }
        for (number, work) in &self.works {
            digest.number(u64::from(*number));
            digest.number(u64::from(work.from.unwrap_or(0)));
            work.gave.iter().for_each(|x| digest.real(*x));
        }
    }
}
