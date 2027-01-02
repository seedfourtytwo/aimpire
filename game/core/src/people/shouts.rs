//! Names put to use (`names.rs`): somebody shouts that the thing is here, and the god carves two words side by side.

use super::{
    body::{far, Body, Busy, Goal},
    ground::cell,
    life::{GROWN, WALKS},
    names::{Names, Topic, SAID},
    speech::{HEEDS, READS, TRUSTS},
    People, SEES,
};
use crate::{minds::coin::Name, weather::DAY_STEPS, STEPS_PER_SECOND};
use serde::{Deserialize, Serialize};

/// Two carved words this near to each other, in metres, are read as one name, the older word first. Nobody reads the same one again so soon.
const BESIDE: f32 = 3.0;
const AGAIN: u64 = DAY_STEPS / 2;
/// How many readings are kept.
const READ: usize = 60;
/// How far somebody goes to what they read about, in metres.
const GOES: f32 = 70.0;
/// How far a shout carries, in metres, how long somebody shouts no other, and for how long the others come.
const SHOUTS: f32 = 22.0;
const COMES: u64 = 20 * STEPS_PER_SECOND;
const RESTS: u64 = DAY_STEPS / 8;
/// What a people was called to lately is no news, and no more than so many come.
const STALE: u64 = DAY_STEPS * 2;
const COME: usize = 4;

/// Somebody read two words that stand side by side.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PairRead {
    pub step: u64,
    pub who: u32,
    pub name: Name,
    pub took: Option<Topic>,
    /// They go there.
    pub went: bool,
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

impl People {
    /// Somebody shouts that it is here. Whoever understands and is free comes; whoever is near sees what was meant. Gives those who come.
    pub(super) fn shouts(&mut self, i: usize, step: u64, topic: Topic, at: [f32; 2]) -> Vec<usize> {
        let rests = self.bodies[i].naming.shouted.is_some_and(|s| step < s + RESTS);
        if self.named.how == Names::Off || rests {
            return vec![];
        }
        self.named.cried.retain(|c| step < c.2 + STALE);
        if self.named.cried.iter().any(|c| (c.0, c.1) == (self.bodies[i].tribe, topic)) {
            return vec![];
        }
        let Some(name) = self.puts_name(i, step, topic) else { return vec![] };
        let (who, tribe, from) = (self.bodies[i].id, self.bodies[i].tribe, self.bodies[i].at);
        let hear = |b: &Body| b.id != who && b.tribe == tribe && far(b.at, from) < SHOUTS && !Self::is_carried(b, step) && b.strength > 0.0;
        let ears: Vec<usize> = (0..self.bodies.len()).filter(|j| hear(&self.bodies[*j])).collect();
        if ears.is_empty() {
            return vec![];
        }
        self.named.cried.push((tribe, topic, step));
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
            let comes = come.len() < COME && self.luck.unit() < sure && self.may_come(j, who, step);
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

    /// Two words the god carved side by side may be a name. Whoever comes by takes it for what they think it is, and may go there. True if so.
    pub(super) fn reads_pair(&mut self, i: usize, step: u64) -> bool {
        let all = &self.speech.carvings;
        let b = &self.bodies[i];
        if all.len() < 2 || self.named.how == Names::Off || b.days(step) < WALKS {
            return false;
        }
        let pairs = all.iter().enumerate().flat_map(|(n, a)| all[n + 1..].iter().map(move |c| (a, c)));
        let Some((a, c)) = pairs.into_iter().find(|(a, c)| far(a.at, c.at) < BESIDE && far(a.at, b.at) < READS) else {
            return false;
        };
        let name = [a.sound, c.sound];
        let who = b.id;
        if self.named.reads.iter().any(|r| r.who == who && r.name == name && step < r.step + AGAIN) || self.luck.unit() > HEEDS + TRUSTS * b.trust {
            return false;
        }
        let took = b.makes_of(name);
        let to = took.and_then(|t| self.whereabouts(i, t.0)).filter(|to| far(*to, self.bodies[i].at) < GOES);
        let went = to.is_some() && took.is_some_and(|t| self.luck.unit() < t.1) && self.may_come(i, who, step);
        self.named.reads.push(PairRead {
            step,
            who,
            name,
            took: took.map(|t| t.0),
            went,
        });
        if self.named.reads.len() > READ {
            self.named.reads.remove(0);
        }
        if let Some(to) = to.filter(|_| went) {
            self.bodies[i].goal = Goal::Visit {
                cell: cell(to),
                until: step + DAY_STEPS / 4,
            };
        }
        went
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
}
