//! Names for what has no word: you, a people next door, a holy spot, a thing you gave, a star, the sea that took somebody.
//!
//! Everybody has met such a thing in their own life, and remembers what was being done when they did (`minds/coin.rs`). Whoever wants to speak of it
//! puts two of their words together. The others guess what is meant, and whoever guesses right comes to see. Those who come, and those who
//! hear it told in the evening, find out what it was and hold on to the name. So a name wins that many understood, and it stays when its
//! parts have long changed.

use super::{
    body::{far, Body, Busy, Goal},
    ground::cell,
    life::{What, GROWN, WALKS},
    senses::{Sense, SENSES},
    signs::Act,
    People, SEES,
};
use crate::{
    craft::doings::DOINGS,
    digest::Digest,
    minds::{
        coin::{Habit, Name, Notion, Words},
        tongue::{Tongue, SOUNDS},
    },
    weather::DAY_STEPS,
    STEPS_PER_SECOND,
};
use serde::{Deserialize, Serialize};

/// How many such things somebody keeps in mind.
const KNOWS: usize = 12;
/// How often they must have met something before they have anything to say about it.
const ENOUGH: u16 = 3;
/// The least that one more meeting counts against all before.
const MEETS: f32 = 0.04;
/// How far a shout carries, in metres, how long somebody shouts no other, and for how long the others come.
const SHOUTS: f32 = 22.0;
const RESTS: u64 = DAY_STEPS / 8;
const COMES: u64 = 20 * STEPS_PER_SECOND;
/// How much hearing what a name meant adds, what that takes from other names for it, and what using it oneself adds.
const HEARD: f32 = 0.3;
const SAID: f32 = 0.1;
/// Below this a name is forgotten, and what is left of one overnight.
const FAINT: f32 = 0.05;
const LASTS: f32 = 0.99;
/// How much of what the one who raises them knows a child takes over.
const RAISED: f32 = 0.7;
/// How many of a people must say it before it is their name.
const FEWEST: usize = 4;

/// Settings that tests change to see what matters. The game uses the first.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Names {
    #[default]
    Parts,
    /// Every new name is two sounds nobody knows.
    Fresh,
    Off,
}

/// Something worth a name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Topic {
    You,
    People(u8),
    /// A spot somebody holds to, by who began it and when.
    Spot(u64, u32),
    /// A gift, by its work.
    Gift(u32),
    Star,
    Sea,
}

impl Topic {
    /// Its place among the kinds of things, for counting.
    pub fn kind(self) -> usize {
        match self {
            Topic::You => 0,
            Topic::People(_) => 1,
            Topic::Spot(..) => 2,
            Topic::Gift(_) => 3,
            Topic::Star => 4,
            Topic::Sea => 5,
        }
    }

    fn number(self) -> u64 {
        match self {
            Topic::You => 0,
            Topic::Star => 1,
            Topic::Sea => 2,
            Topic::People(t) => 8 + u64::from(t),
            Topic::Gift(w) => 1 << 40 | u64::from(w),
            Topic::Spot(step, who) => 2 << 40 | step << 16 | u64::from(who),
        }
    }
}

/// What one person knows of a thing, and what they call it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Known {
    pub topic: Topic,
    pub notion: Notion,
    pub met: u16,
    pub last: u64,
    /// Names for it and how strong each is, 0 to 1.
    pub names: Vec<(Name, f32)>,
}

impl Known {
    pub fn name(&self) -> Option<(Name, f32)> {
        self.names.iter().copied().reduce(|a, b| if b.1 > a.1 { b } else { a })
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Naming {
    pub habit: Habit,
    /// Words for what they sense, as `tongue` has words for what they do.
    pub senses: Tongue,
    pub known: Vec<Known>,
    shouted: Option<u64>,
}

impl Naming {
    pub fn of(&self, topic: Topic) -> Option<&Known> {
        self.known.iter().find(|k| k.topic == topic)
    }

    fn place(&mut self, step: u64, topic: Topic) -> &mut Known {
        if let Some(n) = self.known.iter().position(|k| k.topic == topic) {
            return &mut self.known[n];
        }
        if self.known.len() >= KNOWS {
            let old = (0..self.known.len()).min_by_key(|n| (self.known[*n].last, *n));
            old.map(|n| self.known.remove(n));
        }
        self.known.push(Known {
            topic,
            notion: Notion::default(),
            met: 0,
            last: step,
            names: vec![],
        });
        self.known.last_mut().expect("just put there")
    }

    fn meet(&mut self, step: u64, topic: Topic, parts: &[usize]) {
        let k = self.place(step, topic);
        k.notion.meet(parts, DOINGS + SENSES, (1.0 / f32::from(k.met + 1)).max(MEETS));
        (k.met, k.last) = (k.met.saturating_add(1), step);
    }

    /// The name was used for this. Other names for it fade, and so does the name for other things.
    fn hold(&mut self, step: u64, topic: Topic, name: Name, much: f32) {
        self.place(step, topic);
        for k in &mut self.known {
            for n in &mut k.names {
                if k.topic == topic && n.0 == name {
                    n.1 += (1.0 - n.1) * much;
                } else if (k.topic == topic) != (n.0 == name) {
                    n.1 *= 1.0 - much * 0.5;
                }
            }
            if k.topic == topic && k.names.iter().all(|n| n.0 != name) {
                k.names.push((name, much));
            }
            k.names.retain(|n| n.1 > FAINT);
        }
    }

    pub fn digest(&self, d: &mut Digest) {
        self.habit.digest(d);
        self.senses.digest(d);
        for k in &self.known {
            [k.topic.number(), u64::from(k.met), k.last].iter().for_each(|n| d.number(*n));
            k.notion.0.iter().for_each(|v| d.real(*v));
            for (name, strong) in &k.names {
                d.number(u64::from(name[0]) << 16 | u64::from(name[1]));
                d.real(*strong);
            }
        }
    }
}

/// Counted for the page and for measuring.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Tally {
    /// Names heard for the first time: how often, how often guessed right, guessed wrong, and the chance of a blind guess, summed up.
    pub first: [[f32; 4]; 6],
    /// Names shouted, ears that heard them, those who understood, and those who came.
    pub shouts: [u32; 4],
}

/// What a shout came to, for the page.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Shout {
    pub step: u64,
    pub who: u32,
    pub topic: Topic,
    pub name: Name,
    pub heard: u8,
    pub right: u8,
    pub wrong: u8,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Named {
    pub how: Names,
    pub tally: Tally,
    /// The latest shouts, oldest first.
    pub shouts: Vec<Shout>,
    /// What each people calls something, once told.
    pub told: Vec<(u8, Topic, Name)>,
}

impl Body {
    pub fn words(&self) -> Words<'_> {
        Words {
            does: &self.tongue,
            senses: &self.naming.senses,
            doings: DOINGS,
        }
    }

    /// What they take two sounds to mean. Names they know come first, otherwise they go by the parts. The last says that it was a guess.
    pub fn makes_of(&self, name: Name) -> Option<(Topic, f32, bool)> {
        let strong = |k: &Known| k.names.iter().find(|n| n.0 == name).map(|n| (k.topic, n.1));
        let known = self.naming.known.iter().filter_map(strong).reduce(|a, b| if b.1 > a.1 { b } else { a });
        if let Some((topic, strong)) = known {
            return Some((topic, 0.5 + 0.5 * strong, false));
        }
        let met: Vec<&Known> = self.naming.known.iter().filter(|k| k.met > 0).collect();
        let notions: Vec<&Notion> = met.iter().map(|k| &k.notion).collect();
        let (n, sure) = self.naming.habit.guess(name, self.words(), &notions)?;
        Some((met[n].topic, sure, true))
    }
}

impl People {
    /// Somebody meets something, and this was part of it: what was done, and what they sensed.
    pub(super) fn met_with(&mut self, i: usize, step: u64, topic: Topic, doing: Option<usize>, senses: &[Sense]) {
        let parts: Vec<usize> = doing.into_iter().chain(senses.iter().map(|s| DOINGS + *s as usize)).collect();
        if !parts.is_empty() && self.named.how != Names::Off {
            self.bodies[i].naming.meet(step, topic, &parts);
        }
    }

    /// What everybody who saw the god act was at, and what there was to sense of it.
    pub(super) fn met_you(&mut self, step: u64, act: Act, saw: &[usize], target: Option<usize>) {
        let senses: &[Sense] = match act {
            Act::Rained => &[Sense::Rain],
            Act::Struck => &[Sense::Fire, Sense::Pain],
            Act::Grown => &[Sense::Food],
            Act::Healed | Act::Hurt | Act::Killed => &[Sense::Pain],
            Act::Carved | Act::Moulded => &[Sense::Stone],
            Act::Starred => &[Sense::Fire, Sense::Stone],
            Act::Darkened => &[Sense::Dark],
            Act::Praised | Act::Scolded | Act::Lifted => &[],
        };
        for i in saw {
            self.met_with(*i, step, Topic::You, self.at_work(target.unwrap_or(*i)), senses);
        }
    }

    /// What this one says for it. If they have no name yet, they make one up.
    fn puts_name(&mut self, i: usize, step: u64, topic: Topic) -> Option<Name> {
        let b = &self.bodies[i];
        let k = b.naming.of(topic)?;
        if let Some((name, _)) = k.name() {
            return Some(name);
        }
        if k.met < ENOUGH {
            return None;
        }
        let name = if self.named.how == Names::Fresh {
            [0; 2].map(|_| self.luck.below(SOUNDS as usize) as u16)
        } else {
            let met: Vec<&Known> = b.naming.known.iter().filter(|k| k.met > 0).collect();
            let thing = met.iter().position(|k| k.topic == topic)?;
            let notions: Vec<&Notion> = met.iter().map(|k| &k.notion).collect();
            let taken: Vec<Name> = b.naming.known.iter().flat_map(|k| k.names.iter().map(|n| n.0)).collect();
            b.naming.habit.coin(thing, &notions, b.words(), &taken, &mut self.luck)?
        };
        self.bodies[i].naming.hold(step, topic, name, HEARD);
        Some(name)
    }

    /// Somebody hears a name. Gives what they take it to mean.
    fn hears_name(&mut self, j: usize, name: Name, topic: Topic) -> Option<(Topic, f32)> {
        let b = &self.bodies[j];
        let took = b.makes_of(name);
        let new = b.naming.known.iter().all(|k| k.names.iter().all(|n| n.0 != name));
        if new && b.naming.of(topic).is_some_and(|k| k.met > 0) {
            let many = b.naming.known.iter().filter(|k| k.met > 0).count() as f32;
            let right = took.map(|t| t.0 == topic);
            let of = &mut self.named.tally.first[topic.kind()];
            of[0] += 1.0;
            of[1] += f32::from(u8::from(right == Some(true)));
            of[2] += f32::from(u8::from(right == Some(false)));
            of[3] += 1.0 / many;
        }
        took.map(|t| (t.0, t.1))
    }

    /// They found out what a name meant.
    fn finds_out(&mut self, j: usize, step: u64, name: Name, topic: Topic) {
        let b = &mut self.bodies[j];
        let met: Vec<&Known> = b.naming.known.iter().filter(|k| k.met > 0).collect();
        if let Some(thing) = met.iter().position(|k| k.topic == topic) {
            let notions: Vec<&Notion> = met.iter().map(|k| &k.notion).collect();
            let mut habit = b.naming.habit.clone();
            habit.learn(name, b.words(), thing, &notions);
            b.naming.habit = habit;
        }
        b.naming.hold(step, topic, name, HEARD);
    }

    /// Somebody shouts that it is here. Whoever understands and is free comes; whoever is near sees what was meant. Gives those who come.
    pub(super) fn shouts(&mut self, i: usize, step: u64, topic: Topic, at: [f32; 2]) -> Vec<usize> {
        let rests = self.bodies[i].naming.shouted.is_some_and(|s| step < s + RESTS);
        if self.named.how == Names::Off || rests {
            return vec![];
        }
        let Some(name) = self.puts_name(i, step, topic) else { return vec![] };
        let (who, tribe, from) = (self.bodies[i].id, self.bodies[i].tribe, self.bodies[i].at);
        let hear = |b: &Body| b.id != who && b.tribe == tribe && far(b.at, from) < SHOUTS && !Self::is_carried(b, step) && b.strength > 0.0;
        let ears: Vec<usize> = (0..self.bodies.len()).filter(|j| hear(&self.bodies[*j])).collect();
        if ears.is_empty() {
            return vec![];
        }
        self.bodies[i].naming.shouted = Some(step);
        self.bodies[i].naming.hold(step, topic, name, SAID);
        let mut shout = Shout {
            step,
            who,
            topic,
            name,
            heard: ears.len() as u8,
            right: 0,
            wrong: 0,
        };
        let mut come = vec![];
        for j in ears {
            let took = self.hears_name(j, name, topic);
            let sure = took.filter(|t| t.0 == topic).map_or(0.0, |t| t.1);
            shout.right += u8::from(sure > 0.0);
            shout.wrong += u8::from(took.is_some_and(|t| t.0 != topic));
            let comes = self.luck.unit() < sure && self.may_come(j, who, step);
            if comes || far(self.bodies[j].at, from) < SEES {
                self.finds_out(j, step, name, topic);
            }
            if comes {
                come.push(j);
                let b = &mut self.bodies[j];
                (b.called, b.with) = (None, None);
                b.goal = Goal::Visit { cell: cell(at), until: step + COMES };
            }
        }
        let t = &mut self.named.tally.shouts;
        *t = [t[0] + 1, t[1] + u32::from(shout.heard), t[2] + u32::from(shout.right), t[3] + come.len() as u32];
        self.named.shouts.push(shout);
        if self.named.shouts.len() > 20 {
            self.named.shouts.remove(0);
        }
        come
    }

    /// Nobody leaves a need or a friend's work for a shout.
    fn may_come(&self, j: usize, who: u32, step: u64) -> bool {
        let b = &self.bodies[j];
        let free = matches!(&b.goal, Goal::Think | Goal::Walk { then: Busy::Try(_), .. });
        free && !b.swims && b.strength > 0.3 && b.days(step) >= GROWN && b.wants.iter().all(|w| *w < 0.5) && b.likes(who) > super::bonds::SHUNS
    }

    /// In the evening everybody listens to one of their own, who speaks of something that lately was on their mind.
    pub(super) fn speak_of_things(&mut self, step: u64) {
        if self.named.how == Names::Off {
            return;
        }
        for b in &mut self.bodies {
            b.naming.known.iter_mut().flat_map(|k| &mut k.names).for_each(|n| n.1 *= LASTS);
        }
        for i in 0..self.bodies.len() {
            let me = &self.bodies[i];
            if me.days(step) < WALKS {
                continue;
            }
            let other = |j: &usize| *j != i && self.bodies[*j].tribe == me.tribe && self.bodies[*j].days(step) >= WALKS;
            let others: Vec<usize> = (0..self.bodies.len()).filter(other).collect();
            if others.is_empty() {
                continue;
            }
            let j = others[self.luck.below(others.len())];
            let told = self.bodies[j].naming.known.iter().filter(|k| k.met >= ENOUGH || !k.names.is_empty());
            let fresh: Vec<Topic> = told.filter(|k| step < k.last + 10 * DAY_STEPS || k.topic == Topic::You).map(|k| k.topic).collect();
            if fresh.is_empty() {
                continue;
            }
            let topic = fresh[self.luck.below(fresh.len())];
            let Some(name) = self.puts_name(j, step, topic) else { continue };
            self.hears_name(i, name, topic);
            self.finds_out(i, step, name, topic);
        }
        self.settles_names(step);
    }

    /// What most of a people call something, how many do, and how many have any name for it.
    pub fn name_of(&self, tribe: u8, topic: Topic) -> Option<(Name, usize, usize)> {
        let all: Vec<Name> = self.bodies.iter().filter(|b| b.tribe == tribe).filter_map(|b| b.naming.of(topic)?.name()).map(|n| n.0).collect();
        let count = |n: &Name| all.iter().filter(|o| *o == n).count();
        let most = all.iter().copied().max_by_key(|n| (count(n), *n))?;
        Some((most, count(&most), all.len()))
    }

    /// Has a name become what half of a people says?
    fn settles_names(&mut self, step: u64) {
        for t in 0..self.tribes.len() as u8 {
            let own = || self.bodies.iter().filter(|b| b.tribe == t);
            let many = own().count();
            let topics: std::collections::BTreeSet<Topic> = own().flat_map(|b| b.naming.known.iter().map(|k| k.topic)).collect();
            for topic in topics {
                let Some((name, say, _)) = self.name_of(t, topic) else { continue };
                if say < FEWEST || say * 2 < many || self.named.told.contains(&(t, topic, name)) {
                    continue;
                }
                let had = self.named.told.iter().any(|n| (n.0, n.1) == (t, topic));
                self.named.told.retain(|n| (n.0, n.1) != (t, topic));
                self.named.told.push((t, topic, name));
                // Only the first name is news.
                if !had {
                    self.tell(step, t, What::Named { topic, name });
                }
            }
        }
    }

    /// A child grows up with the names it hears, and with what those who raise it know of the things.
    pub(super) fn taught_names(&mut self, parent: u32, child: usize) {
        let Some((known, senses)) = self.body(parent).map(|p| (p.naming.known.clone(), p.naming.senses.clone())) else {
            return;
        };
        (self.bodies[child].naming.known, self.bodies[child].naming.senses) = (known, senses);
        self.bodies[child].naming.known.iter_mut().flat_map(|k| &mut k.names).for_each(|n| n.1 *= RAISED);
    }

    /// Where such a thing is, for somebody who wants to go there.
    pub(super) fn whereabouts(&self, i: usize, topic: Topic) -> Option<[f32; 2]> {
        match topic {
            Topic::People(t) => self.bodies.iter().any(|b| b.tribe == t).then(|| self.tribes[t as usize].home),
            Topic::Spot(step, who) => self.bodies[i].creed.as_ref().filter(|c| c.root == (step, who)).map(|c| c.at),
            Topic::Gift(work) => self.gifts.iter().find(|g| g.work == work).map(|g| g.at),
            _ => None,
        }
    }

    pub(super) fn digest_names(&self, d: &mut Digest) {
        self.bodies.iter().for_each(|b| b.naming.digest(d));
        d.number(self.named.told.len() as u64);
    }
}
