//! Beliefs: the seed of a science, and of a faith.
//!
//! Whoever uses a thing that worked before expects it to work again. When it goes clearly better or worse, they look for a reason among
//! what was different just then, or put it down to luck. That gives a belief such as "this goes badly when it rains". It may be wrong:
//! nobody here compares carefully. A belief changes what they choose, so a wrong one that keeps them away from something is
//! never put to the test. Beliefs pass from parents to children and between people who work in sight of each other.
//!
//! What pleases or angers the god is believed in the same way, and `signs.rs` reads the next act through it.
//!
//! The circumstances are only what a body can notice. Which of them matter is for the world to decide and for people to find out.
//! `record` keeps what really happened, so that the player, and nobody else, can see who is right.

use super::{body::far, signs::About, Body, People, SEES};
use crate::{craft::doings::DOINGS, digest::Digest, land::Land, weather::DAY_STEPS};
use serde::{Deserialize, Serialize};

/// What somebody can notice about a moment. New ones go at the end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Cue {
    /// Whatever the circumstances. Beliefs about the god use this.
    Always,
    Rain,
    Cold,
    Hot,
    Wind,
    Alone,
    Crowd,
    Strangers,
    /// The god did something nearby a short while ago.
    Shown,
}
pub const CUES: [Cue; 9] = [Cue::Always, Cue::Rain, Cue::Cold, Cue::Hot, Cue::Wind, Cue::Alone, Cue::Crowd, Cue::Strangers, Cue::Shown];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Belief {
    pub cue: Cue,
    pub doing: u8,
    /// False: how the doing goes then. True: how the god takes it.
    pub god: bool,
    /// From -1, surely bad, to 1, surely good.
    pub how: f32,
    /// Who told them. Empty if they worked it out themselves.
    pub from: Option<u32>,
}

impl Belief {
    pub fn digest(&self, d: &mut Digest) {
        d.number(self.cue as u64 * 1000 + u64::from(self.doing) * 10 + u64::from(self.god));
        d.real(self.how);
    }
    fn same(&self, other: &Belief) -> bool {
        (self.cue, self.doing, self.god) == (other.cue, other.doing, other.god)
    }
}

/// How often each doing was done in each circumstance, and how much the land gave: what a careful observer would write down.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Record {
    pub times: [[f32; DOINGS]; 9],
    pub gave: [[f32; DOINGS]; 9],
}

impl Record {
    /// How much more the land really gives for a doing in this circumstance than without it, or nothing if that was hardly ever seen.
    pub fn truth(&self, cue: Cue, doing: usize) -> Option<f32> {
        let (c, d) = (cue as usize, doing);
        let (with, all) = (self.times[c][d], self.times[0][d]);
        let without = all - with;
        (with >= 12.0 && without >= 12.0).then(|| self.gave[c][d] / with - (self.gave[0][d] - self.gave[c][d]) / without)
    }
}

/// A result must be this much better or worse than expected before anybody wonders why.
const STRANGE: f32 = 0.25;
/// The most beliefs somebody holds. The weakest goes first.
const HOLDS: usize = 8;
/// Below this a belief is forgotten.
const FAINT: f32 = 0.08;
/// How much a new reason counts, how fast a belief fades when it fails, and how readily people believe each other.
const LEARNS: f32 = 0.35;
const FAILS: f32 = 0.8;
const TELLS: f32 = 0.12;
/// How much a sure belief draws somebody to a doing or keeps them from it.
const WEIGHS: f32 = 0.35;

impl Body {
    fn holds(&self, cue: Cue, doing: u8, god: bool) -> f32 {
        self.beliefs.iter().find(|b| (b.cue, b.doing, b.god) == (cue, doing, god)).map_or(0.0, |b| b.how)
    }

    /// Move a belief towards `to`, or begin one.
    pub(super) fn believe(&mut self, new: Belief, share: f32) {
        match self.beliefs.iter_mut().find(|b| b.same(&new)) {
            Some(b) => {
                let was = b.how;
                b.how += (new.how - b.how) * share;
                // Whoever turned it around, or made up their own mind, owns it now.
                if was * b.how <= 0.0 || new.from.is_none() {
                    b.from = new.from;
                }
            }
            None => self.beliefs.push(Belief { how: new.how * share, ..new }),
        }
        self.beliefs.retain(|b| b.how.abs() > FAINT);
        if self.beliefs.len() > HOLDS {
            let weakest = (0..self.beliefs.len()).min_by(|a, b| self.beliefs[*a].how.abs().total_cmp(&self.beliefs[*b].how.abs()));
            weakest.map(|i| self.beliefs.remove(i));
        }
    }
}

/// From this much want on it pinches, and how much of a taste wears off with one try at the worst.
const PRESSED: f32 = 0.6;
const PINCHES: f32 = 0.25;

impl People {
    /// What somebody can notice right now, one flag for each of `CUES`.
    fn moment(&self, i: usize, step: u64, land: &Land) -> [bool; 9] {
        let (b, sky) = (&self.bodies[i], &land.island.sky);
        let near = |own: bool| self.bodies.iter().filter(|o| o.id != b.id && (o.tribe == b.tribe) == own && far(o.at, b.at) < SEES).count();
        let mates = near(true);
        let shown = self.signs.iter().any(|s| step < s.step + DAY_STEPS / 4 && far(s.at, b.at) < 14.0);
        [true, sky.rain > 0.02, sky.heat < 6.0, sky.heat > 20.0, sky.gust() > 0.6, mates == 0, mates > 3, near(false) > 0, shown]
    }

    /// Before they choose: what their beliefs say about each doing at this moment.
    pub(super) fn weigh_beliefs(&mut self, i: usize, step: u64, land: &Land) {
        let now = self.moment(i, step, land);
        let mut leans = vec![0.0f32; DOINGS];
        for b in self.bodies[i].beliefs.iter().filter(|b| !b.god && now[b.cue as usize]) {
            leans[b.doing as usize] += b.how * WEIGHS;
        }
        if !self.superstitious {
            leans.fill(0.0);
        }
        // With empty hands there is nothing to put by.
        if self.bodies[i].spare < super::stores::SCRAPS {
            leans[super::stores::PUTS] -= 1.0;
        }
        self.minds.lean(self.bodies[i].id, leans);
    }

    /// It went as expected or it did not. `went` is how much better than the last time with the same thing, as a share, and nothing if it
    /// was an experiment.
    pub(super) fn wonder(&mut self, i: usize, step: u64, doing: usize, went: Option<f32>, gives: f32, land: &Land) {
        let now = self.moment(i, step, land);
        let record = &mut self.tribes[self.bodies[i].tribe as usize].record;
        for c in (0..CUES.len()).filter(|c| now[*c]) {
            record.times[c][doing] += 1.0;
            record.gave[c][doing] += gives;
        }
        let common: Vec<f32> = (0..CUES.len()).map(|c| record.times[c].iter().sum::<f32>() / record.times[0].iter().sum::<f32>()).collect();
        let Some(went) = went else { return };
        let usual = &mut self.bodies[i].usual[doing];
        let better = went - *usual;
        *usual += (went.clamp(-1.0, 1.0) - *usual) * 0.15;
        let d = doing as u8;
        // What they believed would happen now, and didn't, they believe a little less.
        for b in self.bodies[i].beliefs.iter_mut().filter(|b| !b.god && b.doing == d && now[b.cue as usize]) {
            if better * b.how.signum() < STRANGE {
                b.how *= FAILS;
            }
        }
        if better.abs() > STRANGE {
            // What is seldom so stands out, and what they half believe already is found again most easily. It may also just be luck.
            let sign = better.signum();
            let stands_out = |c: usize| {
                if now[c] && c > 0 {
                    (1.0 - common[c]) * (1.0 + 3.0 * (self.bodies[i].holds(CUES[c], d, false) * sign).max(0.0))
                } else {
                    0.0
                }
            };
            let chances: Vec<f32> = (0..CUES.len()).map(stands_out).collect();
            let mut draw = self.luck.unit() * (chances.iter().sum::<f32>() + 1.0);
            for (c, chance) in chances.iter().enumerate() {
                draw -= chance;
                if draw <= 0.0 && *chance > 0.0 {
                    let new = Belief {
                        cue: CUES[c],
                        doing: d,
                        god: false,
                        how: sign,
                        from: None,
                    };
                    self.bodies[i].believe(new, LEARNS);
                    break;
                }
            }
        }
    }

    /// Somebody in bad need did this, and it did not help. What they like about it wears off, and so does the belief that the god wants it: nobody
    /// starves for a habit for long. It is the same for every doing and every need.
    pub(super) fn pinched(&mut self, i: usize, doing: usize, gave: [f32; 3]) {
        let b = &mut self.bodies[i];
        let (need, much) = b.wants.iter().copied().enumerate().fold((0, 0.0), |a, w| if w.1 > a.1 { w } else { a });
        let share = PINCHES * ((much - PRESSED) / (1.0 - PRESSED)) * (1.0 - gave[need].clamp(0.0, 1.0));
        if share <= 0.0 {
            return;
        }
        b.beliefs.iter_mut().filter(|x| x.god && x.doing as usize == doing && x.how > 0.0).for_each(|x| x.how *= 1.0 - share);
        let id = b.id;
        self.minds.pinch(id, doing, share);
    }

    /// People at work in sight of each other talk about what they do. `who` tells the onlookers what they believe about it most.
    pub(super) fn talk(&mut self, i: usize, doing: usize, onlookers: &[u32]) {
        let who = self.bodies[i].id;
        let about = self.bodies[i].beliefs.iter().filter(|b| b.doing as usize == doing);
        let Some(most) = about.max_by(|a, b| a.how.abs().total_cmp(&b.how.abs())).cloned() else { return };
        for o in onlookers {
            let roll = self.luck.unit();
            if let Ok(j) = self.bodies.binary_search_by_key(o, |b| b.id) {
                let heeds = self.bodies[j].heeds(who);
                if roll > most.how.abs() * (1.0 + heeds) {
                    continue;
                }
                let holds = self.bodies[j].holds(most.cue, most.doing, most.god);
                if !self.compare(i, j, most.how, holds) {
                    continue;
                }
                let told = Belief { from: Some(who), ..most.clone() };
                self.bodies[j].believe(told, TELLS * (1.0 + 2.0 * heeds));
            }
        }
    }

    /// A child grows up with most of what its parent believes.
    pub(super) fn hand_down(&mut self, parent: u32, child: usize) {
        let Some(p) = self.bodies.iter().find(|b| b.id == parent) else { return };
        let told: Vec<Belief> = p
            .beliefs
            .iter()
            .map(|b| Belief {
                from: Some(parent),
                how: b.how * 0.8,
                ..b.clone()
            })
            .collect();
        for b in told {
            if self.luck.unit() < 0.7 {
                self.bodies[child].beliefs.push(b);
            }
        }
    }

    /// How likely somebody is to see the god's mind in this doing: twice or more if they thought so already.
    pub(super) fn expects_god(&self, i: usize, doing: usize, feels: f32) -> f32 {
        1.0 + 3.0 * (self.bodies[i].holds(Cue::Always, doing as u8, true) * feels.signum()).max(0.0)
    }

    /// An unclear act is taken for what they expect of the god: kind to those who do what it likes.
    pub(super) fn deserves(&self, i: usize) -> f32 {
        self.bodies[i].last.as_ref().map_or(0.0, |l| self.holds_god(i, l.0.doing))
    }

    /// How they believe the god takes a doing, from -1 to 1.
    pub(super) fn holds_god(&self, i: usize, doing: usize) -> f32 {
        self.bodies[i].holds(Cue::Always, doing as u8, true)
    }

    /// They took an act of the god to be about something, and believe it a little more now.
    pub(super) fn credit(&mut self, i: usize, about: About, feels: f32) {
        if let About::Own(doing) | About::Theirs(doing) = about {
            let new = Belief {
                cue: Cue::Always,
                doing,
                god: true,
                how: feels.signum(),
                from: None,
            };
            self.bodies[i].believe(new, feels.abs().min(1.0) * LEARNS);
        }
    }
}
