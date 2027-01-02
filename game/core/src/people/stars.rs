//! What a people has from elsewhere. Pieces of a star that fell are counted: whoever fetches one has it, and nobody else.
//!
//! Whoever lacks nothing and has nothing to do may walk to where one came down, pick up a piece and carry it home. A people can only make things
//! of as much of it as it has, and if it loses some, it loses what it made of it. What the last of a people leave lies where they lived.

use super::{
    body::far,
    ground::{cell, middle},
    life::GROWN,
    names::Topic,
    senses::Sense,
    tribe::{kinds, KINDS},
    Body, Goal, People, Tribe, What,
};
use crate::{
    craft::Thing,
    land::Land,
    weather::{star::Star, DAY_STEPS},
};
use serde::{Deserialize, Serialize};

/// The iron of stars, by its place in `nature::ALL`.
pub const STAR: usize = 19;
/// How likely somebody who could sets out to a star, each time they think of what to do next.
const FETCHES: f32 = 0.05;
/// Nobody goes who lacks more than this of anything, or is weaker than this. Above `SPENT` they give up on the way.
const LACKS: f32 = 0.5;
/// Beside it they lack so much more and go all the same: people seldom lack nothing. It is a short way for `DETOUR` metres.
const EAGER: f32 = 0.25;
const DETOUR: f32 = 30.0;
const STRONG: f32 = 0.7;
const SPENT: f32 = 0.8;
/// How much a people wants what it never had, for what it might be. In units of good, as what a thing gives.
pub(super) const WONDERS: f32 = 0.3;
/// How fast they learn what it is worth to them, a day.
const LEARNS: f32 = 0.1;
/// How near is there, in metres, and how long a way may take, in steps.
const NEAR: f32 = 2.0;
const LONG: u64 = DAY_STEPS * 3 / 4;

/// Where somebody is going.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Errand {
    /// To a star that fell there.
    Star { cell: u32 },
    /// Home again, with what they carry.
    Home,
}

impl Tribe {
    /// Everything they can make things of: what their own land ever had, and what came from elsewhere.
    pub fn own(&self) -> u32 {
        (0..KINDS).filter(|k| self.have[*k] > 0).fold(self.seen, |all, k| all | 1 << k)
    }
    /// Whether they have what it takes to make this.
    pub fn can(&self, thing: &Thing) -> bool {
        if thing.kinds.iter().all(|k| k.from & !self.seen == 0) {
            return true;
        }
        let cells = |bit: usize| thing.stuff.iter().filter(|s| **s > 0 && thing.kinds[**s as usize - 1].from >> bit & 1 == 1).count();
        (0..KINDS).all(|k| self.seen >> k & 1 == 1 || cells(k) <= self.have[k] as usize)
    }
    /// What lies around to work with, and what they have at home.
    pub(super) fn reach(&mut self) {
        let around = self.place.around.iter().fold(0, |all, k| all | k.from) & self.seen;
        let have = (0..KINDS).filter(|k| self.have[*k] > 0).fold(around, |all, k| all | 1 << k);
        self.place.around = kinds().iter().filter(|k| k.from & have != 0).cloned().collect();
    }
}

impl Body {
    /// Somebody free to go so far, in metres: grown, strong, and lacking little, or not much if it is near.
    fn free(&self, step: u64, way: f32) -> bool {
        let lacks = LACKS + EAGER * (1.0 - way / DETOUR).max(0.0);
        self.days(step) >= GROWN && self.strength > STRONG && !self.swims && self.wants.iter().all(|w| *w < lacks)
    }
}

impl People {
    /// Somebody sets out to a star, if they feel like it. Whoever still carries a piece goes home with it.
    pub(super) fn sets_out(&mut self, i: usize, step: u64, land: &Land) -> bool {
        if self.bodies[i].carries {
            self.bodies[i].goal = Goal::Trip { errand: Errand::Home, since: step };
            return true;
        }
        if land.island.stars.is_empty() || land.light() < 0.5 {
            return false;
        }
        let at = self.bodies[i].at;
        let away = |s: &&Star| far(middle(s.cell as usize), at);
        let here = cell(at);
        let Some(s) = land.island.stars.iter().filter(|s| land.reaches(here, s.cell as usize)).min_by(|a, b| away(a).total_cmp(&away(b))) else {
            return false;
        };
        if !self.bodies[i].free(step, away(&s)) {
            return false;
        }
        let bold = self.minds.person(self.bodies[i].id).map_or(1.0, |p| crate::maths::exp(p.nature.curious * 0.7));
        // Whoever has no use for it seldom goes again.
        let wants = self.tribes[self.bodies[i].tribe as usize].prizes / WONDERS;
        if self.luck.unit() > FETCHES * bold * wants.clamp(0.1, 3.0) {
            return false;
        }
        self.quiet(i);
        self.bodies[i].goal = Goal::Trip {
            errand: Errand::Star { cell: s.cell },
            since: step,
        };
        true
    }

    /// A turn on the way.
    pub(super) fn goes(&mut self, i: usize, step: u64, errand: Errand, since: u64, land: &mut Land) {
        // Somebody took it from them on the way.
        if errand == Errand::Home && !self.bodies[i].carries {
            return;
        }
        let to = match errand {
            Errand::Star { cell } => middle(cell as usize),
            Errand::Home => self.home(i),
        };
        if far(self.bodies[i].at, to) < NEAR {
            return match errand {
                Errand::Star { cell } => self.picks_up(i, step, cell, land),
                Errand::Home => {
                    self.bodies[i].carries = false;
                    self.gains(self.bodies[i].tribe);
                }
            };
        }
        let b = &mut self.bodies[i];
        let goes = b.walk(to, land, super::SECONDS);
        land.marks.tread(&mut land.island, b.at);
        let spent = b.wants.iter().any(|w| *w > SPENT);
        match errand {
            // Who can't go on drops it, for whoever comes by. Home they swim, if they must.
            Errand::Home if spent => return self.lets_fall(i, land),
            Errand::Home => b.swims |= !goes,
            // The sea lies between, or it takes too long. They turn back.
            Errand::Star { .. } if !goes || spent || step > since + LONG => return,
            Errand::Star { .. } => {}
        }
        b.goal = Goal::Trip { errand, since };
    }

    fn picks_up(&mut self, i: usize, step: u64, cell: u32, land: &mut Land) {
        for k in self.company(i, super::SEES).into_iter().chain([i]) {
            self.met_with(k, step, Topic::Star, None, &[Sense::Stone, Sense::Fire]);
        }
        self.shouts(i, step, Topic::Star, self.bodies[i].at);
        // Nothing, if others were faster or what was left is buried.
        let Some(s) = land.island.stars.iter_mut().find(|s| s.cell == cell && s.left > 0) else { return };
        s.left -= 1;
        // What somebody let fall lies there like a star, and is no news.
        let (left, fell) = (s.left, s.day > 0);
        land.island.stars.retain(|s| s.left > 0);
        let b = &mut self.bodies[i];
        (b.carries, b.goal) = (true, Goal::Trip { errand: Errand::Home, since: step });
        let (who, tribe) = (b.id, b.tribe);
        if fell {
            self.tell(step, tribe, What::Fetched { who, left });
        }
    }

    /// A piece more at home.
    pub(super) fn gains(&mut self, tribe: u8) {
        let t = &mut self.tribes[tribe as usize];
        t.have[STAR] = t.have[STAR].saturating_add(1);
        t.reach();
    }

    /// A people has a piece less, and no longer what it made of more. False if it had none.
    pub(super) fn loses(&mut self, tribe: u8) -> bool {
        let t = &mut self.tribes[tribe as usize];
        if t.have[STAR] == 0 {
            return false;
        }
        t.have[STAR] -= 1;
        t.reach();
        self.keep_possible(tribe);
        true
    }

    /// How much good a piece is to somebody: what it did for their people so far, and more to the curious.
    pub(super) fn prizes(&self, i: usize) -> f32 {
        let bold = self.minds.person(self.bodies[i].id).map_or(1.0, |p| crate::maths::exp(p.nature.curious * 0.4));
        (self.tribes[self.bodies[i].tribe as usize].prizes * bold).min(1.0)
    }

    /// In the evening a people that has some knows a little better what it is good for: how much more the best thing made of it gives them
    /// than the best without. Whoever lost all of it remembers.
    pub(super) fn weigh_stars(&mut self) {
        for t in 0..self.tribes.len() {
            if self.tribes[t].have[STAR] == 0 {
                continue;
            }
            let of = |work: u32| self.minds.works.get(&work).is_some_and(|w| w.thing.kinds.iter().any(|k| k.from >> STAR & 1 == 1));
            let mut best = vec![[0.0f32; 2]; self.tribes[t].best.len()];
            for p in self.bodies.iter().filter(|b| b.tribe as usize == t).filter_map(|b| self.minds.person(b.id)) {
                for (best, known) in best.iter_mut().zip(&p.known) {
                    for k in known {
                        let n = usize::from(of(k.work));
                        best[n] = best[n].max(k.worth());
                    }
                }
            }
            let gain = best.iter().map(|b| b[1] - b[0]).fold(0.0, f32::max);
            let t = &mut self.tribes[t];
            t.prizes += (gain - t.prizes) * LEARNS;
        }
    }

    fn keep_possible(&mut self, tribe: u8) {
        let t = &self.tribes[tribe as usize];
        for b in self.bodies.iter().filter(|b| b.tribe == tribe) {
            self.minds.keep_only(b.id, |thing| t.can(thing));
        }
    }

    /// When a people parts, each half takes its share along.
    pub(super) fn shares_out(&mut self, old: u8, new: u8) {
        let half = self.tribes[old as usize].have.map(|n| n / 2);
        for (k, n) in half.into_iter().enumerate() {
            self.tribes[old as usize].have[k] -= n;
            self.tribes[new as usize].have[k] = n;
        }
        self.tribes[new as usize].prizes = self.tribes[old as usize].prizes;
        for t in [old, new] {
            self.tribes[t as usize].reach();
            self.keep_possible(t);
        }
    }

    /// A piece falls out of somebody's hands and lies there.
    pub(super) fn lets_fall(&mut self, i: usize, land: &mut Land) {
        if std::mem::take(&mut self.bodies[i].carries) {
            lie(land, cell(self.bodies[i].at), 1);
        }
    }

    /// What a people had stays where it lived, when the last of it is gone.
    pub(super) fn leaves_behind(&mut self, tribe: u8, land: &mut Land) {
        let t = &mut self.tribes[tribe as usize];
        let left = std::mem::take(&mut t.have)[STAR];
        lie(land, cell(t.home), left);
    }
}

/// Pieces lie here, for whoever comes by. Lost if this is the sea.
fn lie(land: &mut Land, cell: usize, left: u8) {
    if left == 0 || !land.island.is_land(cell) {
        return;
    }
    match land.island.stars.iter_mut().find(|s| s.cell as usize == cell) {
        Some(s) => s.left += left,
        None => land.island.stars.push(Star { cell: cell as u32, day: 0, left }),
    }
}
