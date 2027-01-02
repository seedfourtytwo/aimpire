//! Speech. Somebody off to do something may call others to it. Sounds mean nothing at first.
//!
//! What makes a word: a call says *where* by pointing, but only the sound says *what*. Whoever takes it to mean something they would
//! like to do comes along. If they guessed right, two do the same thing side by side, which goes better, and both hold on to the sound.
//! Those who only look on link the sound to what they see the caller do. Children hear and see it all from an arm.
//!
//! A god can carve a sound into the land. Whoever comes by reads it in the same way.

use super::{
    body::far,
    bonds,
    ground::{self, middle},
    hands::Hands,
    Body, Busy, Goal, People, SEES,
};
use crate::{
    craft::doings::DOINGS,
    digest::Digest,
    land::Land,
    minds::tongue::{Sound, SOUNDS},
    STEPS_PER_SECOND,
};
use serde::{Deserialize, Serialize};

/// How far a call carries, in metres, and how many seconds it stays in mind.
const HEARS: f32 = 10.0;
const MINDS: u64 = 15 * STEPS_PER_SECOND;
/// How much less than what draws them most a doing may draw them for a call to win them over.
const TEMPTED: f32 = 0.35;
/// How far they walk to join in, in metres.
const COMES: f32 = 10.0;
/// Seconds a caller waits for others, and seconds two take together.
const WAITS: f32 = 7.0;
const BOTH: u64 = 3 * STEPS_PER_SECOND;
/// How close two must be to help each other, in metres.
const BESIDE: f32 = 3.0;
/// How much more two get out of a doing side by side. Two drive animals and fish towards each other, keep each other warm and
/// give each other a leg up, and one digs or holds while the other fills. Eating and wearing are no better in company.
const TOGETHER: [f32; DOINGS] = [1.6, 1.6, 1.6, 1.8, 1.8, 1.5, 2.0, 1.0, 1.4, 1.0, 1.0];
/// How much is learnt from seeing what a call was about, and from being helped by it.
const SEEN: f32 = 0.25;
const HELPED: f32 = 0.3;
/// From how far a carving can be read, in metres, how often somebody who comes by takes it to heart, how much more often if they
/// trust the god fully (and less if they fear it), and how many carvings there can be.
pub(super) const READS: f32 = 9.0;
pub(super) const HEEDS: f32 = 0.5;
pub(super) const TRUSTS: f32 = 0.4;
const CARVINGS: usize = 12;
/// How many calls are kept for the page to show.
const KEEPS: usize = 40;

/// Settings that tests change to see what matters. The game uses the first.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum How {
    #[default]
    Words,
    /// They call and point, but every call sounds the same.
    OneSound,
    Mute,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Call {
    pub step: u64,
    pub who: u32,
    pub sound: Sound,
    /// What the caller had in mind. Nobody in the world can see this; it is here for the page and for tests.
    pub doing: usize,
    /// How many heard it, and how many of them took it to mean what the caller meant, or something else. The rest had no idea.
    pub heard: u8,
    pub right: u8,
    pub wrong: u8,
}

/// A sound somebody has in mind, where it pointed to and whose it was. A carving is nobody's.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Heard {
    pub from: Option<u32>,
    pub sound: Sound,
    pub cell: usize,
    pub step: u64,
    /// They have already decided whether to come.
    pub settled: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Carving {
    pub at: [f32; 2],
    pub sound: Sound,
}

/// Somebody read a carved word.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Reading {
    pub step: u64,
    pub who: u32,
    pub sound: Sound,
    /// What they took it to mean, if they had any idea.
    pub took: Option<usize>,
    /// They go and do it.
    pub went: bool,
}

#[derive(Default, Serialize, Deserialize)]
pub struct Speech {
    pub how: How,
    /// The latest calls, oldest first.
    pub calls: Vec<Call>,
    pub carvings: Vec<Carving>,
    /// The latest readings of carved words, oldest first.
    pub readings: Vec<Reading>,
    /// How often two helped each other.
    pub helped: u64,
    /// All the extra good that helping brought.
    pub extra: f32,
}

impl Speech {
    pub fn digest(&self, digest: &mut Digest) {
        digest.number(self.helped);
        digest.number(self.calls.last().map_or(0, |c| c.step * 4000 + u64::from(c.sound)));
        digest.number(self.readings.last().map_or(0, |r| r.step * 4000 + u64::from(r.sound)));
        for c in &self.carvings {
            c.at.iter().for_each(|x| digest.real(*x));
            digest.number(u64::from(c.sound));
        }
    }
}

impl People {
    /// They begin something new, so nobody is called or beside them.
    pub(super) fn quiet(&mut self, i: usize) {
        (self.bodies[i].called, self.bodies[i].with) = (None, None);
    }

    /// Off to do something: call the others to it, if calling for this has been worth it.
    pub(super) fn call(&mut self, i: usize, step: u64, doing: usize, cell: usize) {
        if self.speech.how == How::Mute || self.luck.unit() > self.bodies[i].pays[doing].max(0.05) {
            return;
        }
        let mates = self.company(i, HEARS);
        if mates.is_empty() {
            return;
        }
        let sound = match self.speech.how {
            How::OneSound => 0,
            _ => self.bodies[i].tongue.say(doing, DOINGS, &mut self.luck),
        };
        let from = self.bodies[i].id;
        self.bodies[i].called = Some(sound);
        let mut call = Call {
            step,
            who: from,
            sound,
            doing,
            heard: mates.len() as u8,
            right: 0,
            wrong: 0,
        };
        for j in mates {
            match self.bodies[j].tongue.understand(sound) {
                Some((d, _)) if d == doing => call.right += 1,
                Some(_) => call.wrong += 1,
                None => {}
            }
            self.bodies[j].heard = Some(Heard {
                from: Some(from),
                sound,
                cell,
                step,
                settled: false,
            });
            // Somebody already on their way with something of their own may think again, if this is nearer.
            let at = self.bodies[j].at;
            let nearer = match &self.bodies[j].goal {
                Goal::Walk { cell: own, then: Busy::Try(plan), .. } => !plan.why.called && far(at, middle(cell)) < far(at, middle(*own)),
                _ => false,
            };
            if nearer && self.bodies[j].called.is_none() {
                self.bodies[j].goal = Goal::Think;
            }
        }
        self.speech.calls.push(call);
        if self.speech.calls.len() > KEEPS {
            self.speech.calls.remove(0);
        }
    }

    /// Do they come to what they heard or read? True if they are on their way.
    pub(super) fn answers(&mut self, i: usize, step: u64, land: &Land) -> bool {
        if self.reads_pair(i, step) {
            return true;
        }
        self.notice(i, step);
        let known = self.minds.person(self.bodies[i].id).map(|p| &p.known);
        let urge = self.bodies[i].urge(known).is_some();
        let Some(heard) = &mut self.bodies[i].heard else { return false };
        if heard.settled || urge || step > heard.step + MINDS {
            return false;
        }
        heard.settled = true;
        let heard = heard.clone();
        let Some((doing, sure)) = self.bodies[i].tongue.understand(heard.sound) else { return false };
        if heard.from.is_some() && far(self.bodies[i].at, middle(heard.cell)) > COMES {
            return false;
        }
        if self.luck.unit() > sure {
            return false;
        }
        // A carved word weighs more the more they trust the god.
        let eager = match heard.from {
            // They come for a friend more easily than for somebody they can't stand.
            Some(who) => TEMPTED * (1.0 + self.bodies[i].likes(who) + 2.0 * self.bodies[i].heeds(who)),
            None => (0.7 + 0.6 * self.bodies[i].trust).max(0.0),
        };
        let hands = Hands {
            bodies: &mut self.bodies,
            tribes: &self.tribes,
            gives: 0.0,
            stands: false,
            skill: 0.0,
        };
        let id = hands.bodies[i].id;
        let Some(plan) = self.minds.answer(id, doing, eager, &hands) else { return false };
        let cell = match heard.from {
            Some(_) => heard.cell,
            // A carving says what to do around it, not exactly where.
            None => match self.ground.pick_around(land, middle(heard.cell), &[], middle(heard.cell), doing, &mut self.luck) {
                Some(cell) => cell,
                None => return false,
            },
        };
        if heard.from.is_none() {
            self.speech.readings.iter_mut().rev().find(|r| r.who == id).into_iter().for_each(|r| r.went = true);
        }
        self.quiet(i);
        self.bodies[i].goal = Goal::Walk {
            cell,
            tries: 0,
            then: Busy::Try(Box::new(plan)),
        };
        true
    }

    /// The place they were told of for this, if they understood it so and it is still in mind.
    pub(super) fn told(&self, i: usize, step: u64, doing: usize) -> Option<usize> {
        let heard = self.bodies[i].heard.as_ref().filter(|h| h.from.is_some() && step < h.step + 4 * MINDS)?;
        let (d, _) = self.bodies[i].tongue.understand(heard.sound)?;
        (d == doing).then_some(heard.cell)
    }

    /// A carving nearby comes to mind, unless a call is still fresh.
    fn notice(&mut self, i: usize, step: u64) {
        let fresh = self.bodies[i].heard.as_ref().is_some_and(|h| !h.settled && step < h.step + MINDS);
        if fresh || self.speech.carvings.is_empty() || self.speech.how == How::Mute {
            return;
        }
        let at = self.bodies[i].at;
        let seen: Vec<&Carving> = self.speech.carvings.iter().filter(|c| far(c.at, at) < READS).collect();
        if seen.is_empty() || self.luck.unit() > HEEDS + TRUSTS * self.bodies[i].trust {
            return;
        }
        let one = seen[self.luck.below(seen.len())];
        self.bodies[i].heard = Some(Heard {
            from: None,
            sound: one.sound,
            cell: ground::cell(one.at),
            step,
            settled: false,
        });
        let (who, sound) = (self.bodies[i].id, one.sound);
        let took = self.bodies[i].tongue.understand(sound).map(|u| u.0);
        self.speech.readings.push(Reading { step, who, sound, took, went: false });
        if self.speech.readings.len() > KEEPS {
            self.speech.readings.remove(0);
        }
    }

    /// Somebody is where they wanted to be and begins. Returns how many seconds it takes.
    /// Whoever heard their call now sees what it was about, and somebody doing the same nearby joins in.
    pub(super) fn arrive(&mut self, i: usize, step: u64, doing: usize) -> f32 {
        let (id, called) = (self.bodies[i].id, self.bodies[i].called);
        for j in self.company(i, SEES) {
            if self.bodies[j].heard.as_ref().is_some_and(|h| h.from == Some(id)) {
                self.learn(j, doing);
            }
            let busy = match &self.bodies[j].goal {
                Goal::Do { then, .. } => Some(then.doing()),
                _ => None,
            };
            if let Some(does) = busy {
                let other = self.bodies[j].id;
                if self.bodies[i].heard.as_ref().is_some_and(|h| h.from == Some(other)) {
                    self.learn(i, does);
                }
                let beside = far(self.bodies[i].at, self.bodies[j].at) < BESIDE;
                if does == doing && beside && self.bodies[j].with.is_none() && self.bodies[i].with.is_none() {
                    (self.bodies[i].with, self.bodies[j].with) = (Some(other), Some(id));
                    if let Goal::Do { until, .. } = &mut self.bodies[j].goal {
                        *until = step + BOTH;
                    }
                }
            }
        }
        self.see_carved(i, doing);
        if self.bodies[i].with.is_some() {
            BOTH as f32 / STEPS_PER_SECOND as f32
        } else if called.is_some() && self.coming(i) {
            WAITS
        } else {
            self.luck.between(2.5, 5.0)
        }
    }

    /// Is somebody walking up to them because of their call?
    fn coming(&self, i: usize) -> bool {
        let (me, here) = (self.bodies[i].id, ground::cell(self.bodies[i].at));
        let to = |b: &Body| matches!(&b.goal, Goal::Walk { cell, then: Busy::Try(plan), .. } if plan.why.called && *cell == here);
        self.bodies.iter().any(|b| b.id != me && to(b))
    }

    /// They now know what the sound in their mind was about.
    fn learn(&mut self, i: usize, doing: usize) {
        let Some(heard) = self.bodies[i].heard.take() else { return };
        let tongue = &mut self.bodies[i].tongue;
        if let Some((guess, _)) = tongue.understand(heard.sound).filter(|g| g.0 != doing) {
            tongue.doubt(heard.sound, guess);
        }
        tongue.link(heard.sound, doing, DOINGS, SEEN);
    }

    /// What is done beside a carving rubs off on what it seems to say.
    fn see_carved(&mut self, i: usize, doing: usize) {
        let at = self.bodies[i].at;
        let sound = self.speech.carvings.iter().find(|c| far(c.at, at) < BESIDE).map(|c| c.sound);
        if let Some(sound) = sound.filter(|_| self.speech.how == How::Words) {
            self.bodies[i].tongue.link(sound, doing, DOINGS, SEEN * 0.4);
        }
    }

    /// It is done. If somebody did the same beside them, their body gets more out of it, and they hold on to the word.
    /// The minds don't hear of the extra, or they would think their tool was better than it is. Returns the extra food.
    pub(super) fn helped(&mut self, i: usize, doing: usize, gave: [f32; 3]) -> f32 {
        let with = self.bodies[i].with.take();
        let called = self.bodies[i].called.take();
        let more = if with.is_some() { TOGETHER[doing] - 1.0 } else { 0.0 };
        let extra = gave.map(|g| g.max(0.0) * more);
        self.bodies[i].feel(extra);
        let felt = extra.iter().sum::<f32>() > 0.05;
        if let Some(j) = with.filter(|_| felt).and_then(|w| self.bodies.iter().position(|b| b.id == w)) {
            if self.bodies[i].tribe == self.bodies[j].tribe {
                self.bond(i, j, bonds::Tie::Help, bonds::HELPED);
            } else {
                self.worked_beside(i, j);
            }
        }
        self.speech.helped += u64::from(more > 0.0);
        self.speech.extra += extra.iter().sum::<f32>();
        let Some(sound) = called else { return extra[1] };
        let id = self.bodies[i].id;
        let body = &mut self.bodies[i];
        body.pays[doing] += (f32::from(u8::from(felt)) - body.pays[doing]) * 0.1;
        if felt {
            body.tongue.link(sound, doing, DOINGS, HELPED);
            if let Some(other) = with.and_then(|w| self.bodies.iter_mut().find(|b| b.id == w)) {
                other.tongue.link(sound, doing, DOINGS, HELPED);
            }
        }
        // Whoever came to the call found out whether it was worth it.
        if let Some(j) = with.and_then(|w| self.bodies.iter().position(|b| b.id == w)) {
            self.follows(j, id, if felt { super::heed::CALLED } else { 0.0 });
        }
        extra[1]
    }

    /// The god carves a sound. The oldest carving wears away if there are too many.
    pub(super) fn carve_word(&mut self, at: [f32; 2], sound: Sound) {
        if sound >= SOUNDS || !at.iter().all(|v| v.abs() <= Land::reach()) {
            return;
        }
        self.speech.carvings.retain(|c| far(c.at, at) > 1.0);
        self.speech.carvings.push(Carving { at, sound });
        if self.speech.carvings.len() > CARVINGS {
            self.speech.carvings.remove(0);
        }
    }
}
