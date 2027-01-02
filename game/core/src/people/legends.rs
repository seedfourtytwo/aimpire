//! What they tell each other about you, long after.
//!
//! A deed that strikes somebody stays with them as a story: who did it, to whom, over what, and whether it was a kindness. They tell it to
//! children and friends, sooner the more it moves them, and each time it is told it stays alive a little longer. Dull ones are soon forgotten.
//! Whoever tells it may get it wrong, and the next one has it wrong as well: then somebody of their own did what the god did, or it befell
//! another one, or it was about something else, or it was far more terrible. Where two versions meet, one may give way to the other, so a
//! people slowly comes to agree on a story that never happened quite like that.
//!
//! What they have heard is what they think of a god they never saw: a child begins with it, and everybody drifts towards it. Nothing here says
//! which story is worth keeping or what it should mean.

use super::{
    beliefs::{Belief, Cue},
    body::far,
    guess::kind,
    life::{What, GROWN, WALKS},
    signs::{About, Act},
    Body, People,
};
use crate::{chance::Chance, digest::Digest, weather::DAY_STEPS};
use serde::{Deserialize, Serialize};

/// How many stories somebody keeps.
const KEEPS: usize = 3;
/// How hard a deed must strike to become one, and how many deeds of its kind in living memory make the next one half as striking.
const STRIKES: f32 = 0.35;
const COMMON: f32 = 6.0;
/// Life and death never become quite ordinary.
const GRAVE: f32 = 0.6;
/// How much harder it strikes whoever it befalls, or who likes that one.
const CLOSE: f32 = 1.3;
/// What is left of a story after a day, and below what it is forgotten.
const LASTS: f32 = 0.985;
const FAINT: f32 = 0.1;
/// How much telling it keeps it alive, and hearing it again.
const RETOLD: f32 = 0.08;
const HEARD: f32 = 0.12;
/// How much of it a child takes up, and somebody grown.
const YOUNG: f32 = 0.9;
const OLD: f32 = 0.4;
/// How often something is changed when it is told, and how often somebody gives up their own version for another.
const TWISTS: f32 = 0.12;
const YIELDS: f32 = 0.25;
/// How far everybody's trust drifts in a day towards what the stories make of the god, and how much of that a child begins with.
const DRIFTS: f32 = 0.06;
const BEGINS: f32 = 0.9;
/// How much a story teaches about what the god likes.
const TEACHES: f32 = 0.1;
/// How near friends of another people must be to hear one, in metres.
const NEAR: f32 = 30.0;

/// What really happened. Nobody in the land can look it up, only the player.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Truth {
    pub id: u32,
    pub step: u64,
    pub act: Act,
    pub at: [f32; 2],
    /// The one it happened to.
    pub on: Option<u32>,
    /// What that one was doing.
    pub doing: Option<u8>,
    /// The people that saw it.
    pub tribe: u8,
    /// Everybody who saw it, also those it did not strike or who have long forgotten.
    pub saw: Vec<u32>,
    /// Peoples where half tell it though nobody alive has seen it.
    pub legend: Vec<u8>,
}

/// Who did it, as it is told.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Doer {
    God,
    /// One of them.
    Somebody(u32),
    /// Another people.
    Strangers(u8),
    /// It just happened.
    Nobody,
}

/// To whom it was done, as it is told.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Hero {
    Land,
    Somebody(u32),
    /// All of them.
    People(u8),
}

/// One story as one person tells it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Story {
    /// The truth it began with.
    pub of: u32,
    pub doer: Doer,
    pub hero: Hero,
    /// What it was about: a doing, or nothing anybody could say.
    pub about: Option<u8>,
    /// From -1, a terrible thing, to 1, a great kindness.
    pub feels: f32,
    /// How alive it is in this one, 0 to 1.
    pub strong: f32,
    /// Through how many mouths it came. Nobody told it to those who saw it.
    pub mouths: u16,
    pub from: Option<u32>,
}

impl Story {
    /// Whether two tell it alike: who did it, to whom, over what, and for good or ill.
    pub fn same(&self, other: &Story) -> bool {
        (self.doer, self.hero, self.about, self.feels > 0.0) == (other.doer, other.hero, other.about, other.feels > 0.0)
    }
    fn digest(&self, d: &mut Digest) {
        let doer = match self.doer {
            Doer::God => 0,
            Doer::Nobody => 1,
            Doer::Somebody(who) => 2 + u64::from(who) * 4,
            Doer::Strangers(t) => 3 + u64::from(t) * 4,
        };
        let hero = match self.hero {
            Hero::Land => 0,
            Hero::Somebody(who) => 1 + u64::from(who) * 4,
            Hero::People(t) => 2 + u64::from(t) * 4,
        };
        let about = self.about.map_or(0, |a| u64::from(a) + 1);
        [u64::from(self.of), doer, hero, about, u64::from(self.mouths), self.from.map_or(0, |f| u64::from(f) + 1)]
            .iter()
            .for_each(|n| d.number(*n));
        d.real(self.feels);
        d.real(self.strong);
    }
}

impl Body {
    /// What the stories they know make of the god, from -1 to 1, and how much weight that has, 0 to 1.
    pub fn picture(&self) -> (f32, f32) {
        let own = self.stories.iter().filter(|s| s.doer == Doer::God);
        let (sum, all) = own.fold((0.0, 0.0f32), |a, s| (a.0 + s.strong * s.feels, a.1 + s.strong));
        (if all > 0.0 { sum / all } else { 0.0 }, all.min(1.0))
    }

    /// One more story, or the same one again. The faintest goes if there are too many.
    fn keep(&mut self, story: Story) {
        match self.stories.iter_mut().find(|s| s.of == story.of) {
            Some(s) => s.strong = s.strong.max(story.strong),
            None => self.stories.push(story),
        }
        if self.stories.len() > KEEPS {
            let least = (0..self.stories.len()).min_by(|a, b| self.stories[*a].strong.total_cmp(&self.stories[*b].strong));
            least.map(|n| self.stories.remove(n));
        }
    }
}

/// Draws one place by weight, or none if all weigh nothing.
fn draw(luck: &mut Chance, weights: impl Iterator<Item = f32> + Clone) -> Option<usize> {
    let all: f32 = weights.clone().sum();
    if all <= 0.0 {
        return None;
    }
    let mut left = luck.unit() * all;
    weights.clone().position(|w| {
        left -= w;
        left < 0.0
    })
}

impl People {
    /// The god did something, and those who saw it felt so about it and took it to be about that. Whom it strikes, will tell of it.
    pub(super) fn struck(&mut self, step: u64, act: Act, at: [f32; 2], on: Option<usize>, felt: &[(usize, f32, Option<About>)], saw: &[usize]) {
        if !self.tells {
            return;
        }
        let saw: Vec<u32> = saw.iter().map(|i| self.bodies[*i].id).collect();
        let who = on.map(|t| self.bodies[t].id);
        let grave = matches!(act, Act::Healed | Act::Killed | Act::Starred | Act::Darkened);
        for (i, feels, about) in felt {
            let (b, tribe) = (&self.bodies[*i], self.bodies[*i].tribe);
            let before = kind(act).map_or(0.0, |k| self.tribes[tribe as usize].watch.lately[k]);
            let rare = (COMMON / (COMMON + before)).max(if grave { GRAVE } else { 0.0 });
            let close = on == Some(*i) || who.is_some_and(|w| b.likes(w) > 0.3 || b.parent == Some(w));
            let strong = (feels.abs() * rare * if close { CLOSE } else { 1.0 }).min(1.0);
            if strong < STRIKES {
                continue;
            }
            // The same again within a day is the same story.
            let again = |t: &Truth| t.act == act && t.on == who && t.tribe == tribe && step < t.step + DAY_STEPS;
            let of = match self.truths.iter_mut().rev().find(|t| again(t)) {
                Some(t) => {
                    let more: Vec<u32> = saw.iter().copied().filter(|w| !t.saw.contains(w)).collect();
                    t.saw.extend(more);
                    t.id
                }
                None => {
                    // A number nothing ever had before, also when older ones are forgotten.
                    let id = self.truths.last().map_or(0, |t| t.id + 1).max(step as u32);
                    self.truths.push(Truth {
                        id,
                        step,
                        act,
                        at,
                        on: who,
                        doing: on.and_then(|t| self.bodies[t].last.as_ref().map(|l| l.0.doing as u8)),
                        tribe,
                        saw: saw.clone(),
                        legend: vec![],
                    });
                    id
                }
            };
            let story = Story {
                of,
                doer: Doer::God,
                hero: who.map_or(Hero::Land, Hero::Somebody),
                about: match about {
                    Some(About::Own(d) | About::Theirs(d)) => Some(*d),
                    _ => None,
                },
                feels: *feels,
                strong,
                mouths: 0,
                from: None,
            };
            self.bodies[*i].keep(story);
        }
    }

    /// The story as the next one hears it from this one: now and then something in it has changed.
    fn retold(&mut self, by: usize, story: &Story, strong: f32) -> Story {
        let b = &self.bodies[by];
        let mut told = Story {
            strong,
            mouths: story.mouths.saturating_add(1),
            from: Some(b.id),
            ..story.clone()
        };
        if self.luck.unit() >= TWISTS {
            return told;
        }
        let tribe = &self.tribes[b.tribe as usize];
        let theirs = tribe.voice.or(b.parent).filter(|w| *w != b.id);
        match self.luck.below(4) {
            0 => {
                // The one they dislike most did the bad things, and one of their own the good ones.
                // But nobody does it to themselves.
                let other = |t: &usize| *t != b.tribe as usize && told.hero != Hero::People(*t as u8);
                let theirs = theirs.filter(|w| told.hero != Hero::Somebody(*w));
                let worst = (0..self.tribes.len()).filter(other).min_by(|x, y| b.toward[*x].warm.total_cmp(&b.toward[*y].warm));
                told.doer = match (told.doer, worst.filter(|t| b.toward[*t].warm < 0.0)) {
                    (Doer::God, Some(t)) if told.feels < 0.0 => Doer::Strangers(t as u8),
                    (Doer::God, _) => theirs.filter(|_| told.feels > 0.0).map_or(Doer::Nobody, Doer::Somebody),
                    _ => Doer::God,
                };
            }
            1 => {
                let one = theirs.filter(|w| self.luck.unit() >= 0.5 && told.doer != Doer::Somebody(*w));
                let hero = one.map_or(Hero::People(b.tribe), Hero::Somebody);
                // Whoever tells it was not done to by their own people as a whole.
                if told.doer != Doer::Strangers(b.tribe) {
                    told.hero = hero;
                }
            }
            2 => told.about = b.last.as_ref().map(|l| l.0.doing as u8),
            // It grows or shrinks in the telling, towards what they think of the god anyway.
            _ => told.feels = (told.feels * self.luck.between(0.5, 1.4) + b.trust * 0.2).clamp(-1.0, 1.0),
        }
        told
    }

    /// Somebody tells another one of the stories they `held` at dusk.
    fn tells_one(&mut self, by: usize, held: &[Story], to: usize, step: u64) {
        let weigh = |s: &Story| s.strong * s.strong * (0.2 + s.feels.abs());
        let Some(n) = draw(&mut self.luck, held.iter().map(weigh)) else { return };
        let story = held[n].clone();
        // What moves nobody does not grow by being told.
        let alive = |s: &mut Story, much: f32| s.strong += (1.0 - s.strong) * much * s.feels.abs();
        self.bodies[by].stories.iter_mut().filter(|s| s.of == story.of).for_each(|s| alive(s, RETOLD));
        let young = self.bodies[to].days(step) < GROWN;
        let close = (0.6 + self.bodies[to].likes(self.bodies[by].id) + self.bodies[to].heeds(self.bodies[by].id)).clamp(0.2, 1.0);
        if let Some(k) = self.bodies[to].stories.iter().position(|s| s.of == story.of) {
            alive(&mut self.bodies[to].stories[k], HEARD);
            let own = &self.bodies[to].stories[k];
            // Who was there knows better, for as long as they live.
            let yields = YIELDS * close * story.strong / (story.strong + own.strong) * 2.0;
            if own.mouths > 0 && !own.same(&story) && self.luck.unit() < yields {
                let told = self.retold(by, &story, own.strong);
                self.bodies[to].stories[k] = told;
            }
            return;
        }
        let told = self.retold(by, &story, story.strong * if young { YOUNG } else { OLD } * close);
        if told.strong > FAINT {
            self.takes_in(to, told);
        }
    }

    fn takes_in(&mut self, to: usize, told: Story) {
        if let (Some(doing), Doer::God) = (told.about, told.doer) {
            let new = Belief {
                cue: Cue::Always,
                doing,
                god: true,
                how: told.feels.signum(),
                from: told.from,
            };
            self.bodies[to].believe(new, TEACHES * told.strong * told.feels.abs());
        }
        self.bodies[to].keep(told);
    }

    /// Whoever raises a child tells it everything they know. That is all it has to go by.
    pub(super) fn cradle(&mut self, parent: u32, child: usize) {
        let Some(by) = self.bodies.iter().position(|b| b.id == parent).filter(|_| self.tells) else {
            return;
        };
        for s in self.bodies[by].stories.clone() {
            let told = self.retold(by, &s, s.strong * YOUNG);
            self.takes_in(child, told);
        }
        let (picture, weight) = self.bodies[child].picture();
        self.bodies[child].trust = picture * weight * BEGINS;
    }

    /// In the evening everybody listens to one of their own, and friends of other peoples who are near tell each other something as well.
    pub(super) fn tell_of_you(&mut self, step: u64) {
        if !self.tells || self.truths.is_empty() {
            return;
        }
        for i in 0..self.bodies.len() {
            self.bodies[i].stories.iter_mut().for_each(|s| s.strong *= LASTS);
            self.bodies[i].stories.retain(|s| s.strong > FAINT);
        }
        // Everybody tells what they held at dusk, so a story goes one step an evening, to older and younger alike.
        let dusk: Vec<Vec<Story>> = self.bodies.iter().map(|b| b.stories.clone()).collect();
        for i in 0..self.bodies.len() {
            let me = &self.bodies[i];
            if me.days(step) < WALKS {
                continue;
            }
            let weigh = |(j, b): (usize, &Body)| {
                if j == i || dusk[j].is_empty() {
                    0.0
                } else if b.tribe == me.tribe {
                    (0.15 + me.likes(b.id) + me.heeds(b.id)).max(0.0) * if b.born < me.born { 1.0 } else { 0.4 }
                } else {
                    let near = far(b.at, me.at) < NEAR;
                    (me.toward[b.tribe as usize].warm - 0.1).max(0.0) * if near { 0.5 } else { 0.0 }
                }
            };
            let who = draw(&mut self.luck, self.bodies.iter().enumerate().map(weigh));
            if let Some(j) = who {
                self.tells_one(j, &dusk[j], i, step);
            }
        }
        for b in &mut self.bodies {
            let (picture, weight) = b.picture();
            b.trust += (picture - b.trust) * DRIFTS * weight;
        }
        self.truths.retain(|t| self.bodies.iter().any(|b| b.stories.iter().any(|s| s.of == t.id)));
        self.outlives(step);
    }

    /// How many are alive who saw it.
    pub fn saw(&self, truth: &Truth) -> usize {
        truth.saw.iter().filter(|w| self.body(**w).is_some()).count()
    }

    /// Half of a people tells of something that nobody alive has seen.
    fn outlives(&mut self, step: u64) {
        for n in 0..self.truths.len() {
            let of = self.truths[n].id;
            let knows = |b: &&Body| b.stories.iter().any(|s| s.of == of);
            if self.saw(&self.truths[n]) > 0 {
                continue;
            }
            for t in 0..self.tribes.len() as u8 {
                let own = self.bodies.iter().filter(|b| b.tribe == t);
                let (tell, all) = (own.clone().filter(knows).count(), own.count());
                if tell < 4 || tell * 2 < all || self.truths[n].legend.contains(&t) {
                    continue;
                }
                self.truths[n].legend.push(t);
                let what = What::Legend {
                    act: self.truths[n].act,
                    on: self.truths[n].on,
                    day: (self.truths[n].step / DAY_STEPS) as u32,
                };
                self.tell(step, t, what);
            }
        }
    }

    /// How most of a people tell a story, how many tell it just so, and how many tell it at all.
    pub fn version(&self, tribe: u8, of: u32) -> Option<(&Story, usize, usize)> {
        let all: Vec<&Story> = self.bodies.iter().filter(|b| b.tribe == tribe).filter_map(|b| b.stories.iter().find(|s| s.of == of)).collect();
        let same = |s: &Story| all.iter().filter(|o| o.same(s)).count();
        let best = all.iter().copied().fold(None, |best: Option<(&Story, usize)>, s| {
            let many = same(s);
            if best.is_none_or(|b| many > b.1) {
                Some((s, many))
            } else {
                best
            }
        })?;
        Some((best.0, best.1, all.len()))
    }

    pub(super) fn digest_legends(&self, d: &mut Digest) {
        for t in &self.truths {
            let (on, doing) = (t.on.map_or(0, |o| u64::from(o) + 1), t.doing.map_or(0, |d| u64::from(d) + 1));
            [u64::from(t.id), t.step, t.act as u64, on, doing, u64::from(t.tribe)].iter().for_each(|n| d.number(*n));
            t.at.iter().for_each(|v| d.real(*v));
            // How many come first, so that the two lists cannot run into each other.
            d.number((t.saw.len() as u64) << 32 | t.legend.len() as u64);
            t.saw.iter().for_each(|w| d.number(u64::from(*w)));
            t.legend.iter().for_each(|p| d.number(u64::from(*p)));
        }
        for b in self.bodies.iter().filter(|b| !b.stories.is_empty()) {
            d.number(u64::from(b.id));
            b.stories.iter().for_each(|s| s.digest(d));
        }
    }
}
