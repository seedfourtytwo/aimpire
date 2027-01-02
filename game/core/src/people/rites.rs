//! Gestures that people make when they lack something, and what they credit them with.
//!
//! Whoever needs something and can do nothing about it grows restless and moves about: arms up, a bow, a turn. If what they longed for comes soon
//! after, they think the moves brought it. Usually nothing did. The moves are drawn by chance, which of them survive is decided by what happened to
//! follow, and the young copy them with mistakes, so every people ends up with its own. The god can see them beg, and answer or not.
//!
//! Nothing here knows what a move means, and none of them does anything to the world. A pigeon fed at odd moments does the same
//! (Skinner, "Superstition in the pigeon", 1948).

use super::{
    body::far,
    bonds::SHUNS,
    life::{What, WALKS},
    names::Topic,
    senses::Sense,
    Act, Body, Busy, Goal, People,
};
use crate::{digest::Digest, land::Land, weather::DAY_STEPS, STEPS_PER_SECOND};
use serde::{Deserialize, Serialize};

/// What a body can do standing: arms up, bow, stamp, turn round, sway, crouch, beat the ground. Three of them make a rite.
pub const MOVES: u8 = 7;
pub type Moves = [u8; 3];
/// What is lacked: water, food, warmth, in the order of `NEEDS`, and last to be spared by the god.
pub const LACKS: usize = 4;
const SPARED: usize = 3;
/// How long a rite takes, in steps, apart from walking there.
const TAKES: u64 = 12 * STEPS_PER_SECOND;
/// How long they wait for what should follow, in steps, for each lack. Nobody connects a dance with rain three days later.
const WINDOW: [u64; LACKS] = [DAY_STEPS / 2, DAY_STEPS / 2, DAY_STEPS / 3, DAY_STEPS];
/// Steps until the same one is restless again.
const RESTS: u64 = DAY_STEPS * 7 / 10;
/// A lack begins to gnaw here. Above `URGENT` a body sees to itself and nothing else.
const GNAWS: f32 = 0.42;
const URGENT: f32 = 0.72;
/// Above this they leave a ring. It lies well above `URGENT`, or the thirsty would walk off moments after they began.
const DIRE: f32 = 0.88;
/// How likely somebody who could is restless, each time they think of what to do next.
const RESTLESS: f32 = 0.15;
/// Degrees it must grow warmer to seem an answer.
const WARMER: f32 = 2.5;
/// How much an answer adds to faith (share of what is missing), what is left of it after none, and how much those who join take over.
const GAINS: f32 = 0.35;
const FAILS: f32 = 0.82;
const JOINS: f32 = 0.6;
/// Below this a rite is forgotten, and above it somebody counts as holding to it.
const FAINT: f32 = 0.06;
pub const HOLDS: f32 = 0.2;
/// One in so many who copies a rite gets a move wrong.
const WRONG: f32 = 0.08;
/// From how far others join in, and how far apart they stand, in metres.
const NEAR: f32 = 16.0;
const APART: f32 = 1.8;
/// A place they love draws a rite from this far, in metres.
const DRAWN: f32 = 22.0;
/// How many rites one person, and how many customs one people remembers.
const KNOWS: usize = 6;
const CUSTOMS: usize = 40;

/// Moves somebody believes in.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Rite {
    pub moves: Moves,
    pub lack: u8,
    /// From 0 to 1.
    pub faith: f32,
}

/// Somebody has done their rite and looks out for an answer.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hope {
    pub moves: Moves,
    pub lack: u8,
    /// The step it began, and the step it ended: an answer may come in the middle.
    began: u64,
    pub since: u64,
    /// How warm it was, in degrees.
    heat: f32,
    /// The one who began counts for everybody.
    led: bool,
    /// Who that was.
    by: u32,
    /// What the one who began holds to, or what may come of this.
    pub creed: super::creed::Creed,
}

/// What became of a rite in one people, for the player to see. Nobody in the land counts like this.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Custom {
    pub moves: Moves,
    pub lack: u8,
    /// Who began it, and when it was last done.
    pub by: u32,
    pub first: u64,
    pub last: u64,
    pub times: u32,
    /// How often what they longed for followed, and how often because of the god.
    pub came: u32,
    pub god: u32,
    /// How often the god praised or healed them instead. They take that for an answer too.
    pub kind: u32,
    /// It was held by half of them once, and the chronicle has told so.
    pub told: bool,
}

/// What somebody has to do with rites.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Devout {
    pub rites: Vec<Rite>,
    pub hope: Option<Hope>,
    /// The step of the last one.
    pub last: Option<u64>,
}

/// Moves and what they are for as one number.
pub(super) fn number(moves: Moves, lack: u8) -> u64 {
    moves.iter().fold(u64::from(lack), |all, m| all * 16 + u64::from(*m))
}

impl Hope {
    pub fn led(&self) -> bool {
        self.led
    }
}

impl Custom {
    pub(super) fn digest(&self, d: &mut Digest) {
        let counts = [self.times, self.came, self.god, self.kind, self.by, u32::from(self.told)];
        d.number(number(self.moves, self.lack));
        counts.iter().for_each(|n| d.number(u64::from(*n)));
        d.number(self.first);
        d.number(self.last);
    }
}

impl Devout {
    /// Trust in some moves goes towards 1 or towards 0.
    fn sway(&mut self, moves: Moves, lack: u8, up: f32, keeps: f32) {
        let new = |f: f32| (f * keeps + up * (1.0 - f * keeps)).clamp(0.0, 1.0);
        match self.rites.iter_mut().find(|r| r.moves == moves && r.lack == lack) {
            Some(r) => r.faith = new(r.faith),
            None if up > 0.0 => self.rites.push(Rite { moves, lack, faith: new(0.0) }),
            None => {}
        }
        self.rites.retain(|r| r.faith > FAINT);
        if self.rites.len() > KNOWS {
            let least = (0..self.rites.len()).min_by(|a, b| self.rites[*a].faith.total_cmp(&self.rites[*b].faith));
            least.map(|i| self.rites.remove(i));
        }
    }
    /// What they would do against a lack, and how much they believe in it.
    pub fn best(&self, lack: u8) -> Option<&Rite> {
        self.rites.iter().filter(|r| r.lack == lack).max_by(|a, b| a.faith.total_cmp(&b.faith))
    }
    pub(super) fn digest(&self, d: &mut Digest) {
        for r in &self.rites {
            d.number(number(r.moves, r.lack));
            d.real(r.faith);
        }
        if let Some(h) = &self.hope {
            [number(h.moves, h.lack), h.began, h.since, u64::from(h.led), u64::from(h.by)].iter().for_each(|n| d.number(*n));
            d.real(h.heat);
            h.creed.digest(d);
        }
        d.number(self.last.map_or(0, |l| l + 1));
    }
}

impl People {
    /// Restless with a lack they can do little about, somebody begins. True if this one does, and takes those near along.
    pub(super) fn begs(&mut self, i: usize, step: u64, land: &Land) -> bool {
        let b = &self.bodies[i];
        let since = b.devout.last.map_or(u64::MAX, |l| step - l);
        if !self.rites || b.swims || b.devout.hope.is_some() || b.wants.iter().any(|w| *w > URGENT) {
            return false;
        }
        let restless = self.luck.unit();
        let Some(lack) = self.lack(i, step, land) else { return false };
        // Whoever counts on an answer is quick to ask, whoever expects nothing or a blow hardly ever does. Nobody rests less than usual in between,
        // or a whole people stands in rings half as often again (`tests/guess.txt`).
        let minded = self.minded_to_ask(i, lack);
        if restless > RESTLESS * minded || (since as f32) < RESTS as f32 / minded.min(1.0) {
            return false;
        }
        let moves = self.choose_moves(i, lack);
        let b = &self.bodies[i];
        let faith = b.devout.rites.iter().find(|r| r.moves == moves && r.lack == lack).map_or(0.0, |r| r.faith);
        let (at, tribe) = (b.at, &self.tribes[b.tribe as usize]);
        let loved = tribe.spots.iter().filter(|s| s.feels > 0.1 && far(s.at, at) < DRAWN && land.footing(s.at[0], s.at[1]) > 0.0);
        let middle = loved.max_by(|a, b| a.feels.total_cmp(&b.feels)).map_or(at, |s| s.at);
        let creed = self.calls_to_mind(i, step, middle, moves, land);
        let (middle, moves) = (creed.at, creed.moves);
        let (b, home) = (&self.bodies[i], self.bodies[i].tribe as usize);
        let (at, faith) = (b.at, faith.max(creed.deep));
        let until = step + TAKES + (far(middle, at) / 1.8 * STEPS_PER_SECOND as f32) as u64;
        // Friends of another people may stand with them.
        let mut joins: Vec<usize> = self.company(i, NEAR).into_iter().filter(|j| self.would_join(*j, i, step)).collect();
        if creed.deep > 0.0 {
            // Whoever understands the name of the spot comes from further off.
            let more = self.shouts(i, step, Topic::Spot(creed.root.0, creed.root.1), middle);
            joins.extend(more.into_iter().filter(|j| far(self.bodies[*j].at, at) >= NEAR && self.bodies[*j].devout.hope.is_none()));
        }
        let many = joins.len() + 1;
        let who = self.bodies[i].id;
        for (n, j) in std::iter::once(i).chain(joins).enumerate() {
            let around = n as f32 / many as f32 * std::f32::consts::TAU;
            let wide = if many > 1 { APART.max(many as f32 * 0.35) } else { 0.0 };
            let stands = [middle[0] + crate::maths::cos(around) * wide, middle[1] + crate::maths::sin(around) * wide];
            let b = &mut self.bodies[j];
            b.devout.last = Some(step);
            let back = std::mem::replace(&mut b.goal, Goal::Think);
            b.goal = Goal::Rite {
                at: stands,
                moves,
                lack,
                began: step,
                until,
                faith,
                led: n == 0,
                by: who,
                creed: Box::new(creed.clone()),
                back: Box::new(back),
            };
        }
        self.tribes[home].custom(moves, lack, who, step).times += 1;
        true
    }

    /// What gnaws at somebody most, if it is anything moves could be for.
    fn lack(&self, i: usize, step: u64, land: &Land) -> Option<u8> {
        let b = &self.bodies[i];
        // The god struck or scolded within a day, and they did not take it well.
        let fears = |s: &super::Sign| step < s.step + DAY_STEPS && s.read.iter().any(|r| r.who == b.id && r.feels < -0.3);
        if b.trust < 0.0 && self.signs.iter().rev().take(12).any(fears) {
            return Some(SPARED as u8);
        }
        // Nobody begs for rain while it rains, or for warmth on a mild day.
        let sky = &land.island.sky;
        let open = [sky.rain <= 0.02, true, land.heat() < 14.0];
        let worst = (0..3).filter(|n| open[*n] && b.wants[*n] > GNAWS).max_by(|a, c| b.wants[*a].total_cmp(&b.wants[*c]))?;
        Some(worst as u8)
    }

    /// What they believe in most, more or less, or something new: a rite of theirs with one move changed, or whatever their body does.
    fn choose_moves(&mut self, i: usize, lack: u8) -> Moves {
        let own = self.bodies[i].devout.best(lack).cloned();
        let sure = own.as_ref().map_or(0.0, |r| r.faith);
        let other = self.bodies[i].devout.rites.iter().max_by(|a, b| a.faith.total_cmp(&b.faith)).map(|r| r.moves);
        if self.luck.unit() < 0.35 + 0.65 * sure {
            if let Some(r) = own {
                return r.moves;
            }
        }
        match other {
            Some(moves) => self.change(moves),
            None => [0; 3].map(|_| self.luck.below(MOVES as usize) as u8),
        }
    }
    fn change(&mut self, mut moves: Moves) -> Moves {
        moves[self.luck.below(3)] = self.luck.below(MOVES as usize) as u8;
        moves
    }

    /// Whoever is near, likes the one who began and has nothing pressing to do joins in.
    fn would_join(&self, j: usize, i: usize, step: u64) -> bool {
        let (b, lead) = (&self.bodies[j], &self.bodies[i]);
        let free = matches!(&b.goal, Goal::Think | Goal::Walk { then: Busy::Try(_), .. } | Goal::Do { then: Busy::Try(_), .. });
        free && !(b.parent.is_some() && b.days(step) < WALKS)
            && !b.swims
            && b.strength > 0.3
            && b.wants.iter().all(|w| *w < URGENT)
            && b.devout.hope.is_none()
            && b.likes(lead.id) + b.heeds(lead.id) > SHUNS
    }

    /// A turn of somebody in a rite. At its end they begin to hope.
    pub(super) fn perform(&mut self, i: usize, step: u64, goal: Goal, land: &mut Land) {
        let Goal::Rite {
            at,
            moves,
            lack,
            began,
            until,
            faith,
            led,
            by,
            creed,
            back,
        } = goal
        else {
            return;
        };
        if step < until && self.bodies[i].wants.iter().any(|w| *w > DIRE) {
            // No moves are worth dying for.
            self.bodies[i].goal = Goal::Think;
            return;
        }
        if step < until {
            let b = &mut self.bodies[i];
            if !b.there(at) {
                b.walk(at, land, super::SECONDS);
            } else if step.is_multiple_of(STEPS_PER_SECOND) {
                // Feet that stamp in the same place wear it bare.
                land.marks.tread(&mut land.island, b.at);
            }
            b.goal = Goal::Rite {
                at,
                moves,
                lack,
                began,
                until,
                faith,
                led,
                by,
                creed,
                back,
            };
            return;
        }
        self.bodies[i].goal = match *back {
            Goal::Do { cell, until, then } => Goal::Do {
                cell,
                until: step + until.saturating_sub(began),
                then,
            },
            goal => goal,
        };
        let heat = land.heat();
        self.leaves_stone(&creed, self.bodies[i].tribe, step);
        if creed.deep > 0.0 {
            let of = [Sense::Water, Sense::Food, Sense::Cold, Sense::Pain][lack as usize];
            // What there is at the spot tells it from others.
            let place = |s: &Sense| matches!(s, Sense::Water | Sense::Stone | Sense::Fire | Sense::Beast | Sense::Rain);
            let mut senses: Vec<Sense> = self.senses(i, step, land).into_iter().filter(place).collect();
            senses.push(of);
            self.met_with(i, step, Topic::Spot(creed.root.0, creed.root.1), self.at_work(i), &senses);
        }
        self.bodies[i].devout.hope = Some(Hope {
            moves,
            lack,
            began,
            since: step,
            heat,
            led,
            by,
            creed: *creed,
        });
        // Whoever joined takes over some of the faith of the one who began, and not always the right moves.
        if !led && faith > 0.0 {
            let copied = if self.luck.unit() < WRONG { self.change(moves) } else { moves };
            self.bodies[i].devout.sway(copied, lack, faith * JOINS, 1.0);
        }
    }

    /// Whether anything came that they could take for an answer. Looked at once a second.
    pub(super) fn look_out(&mut self, step: u64, land: &Land) {
        let (rain, heat) = (land.island.sky.rain > 0.02, land.heat());
        for i in 0..self.bodies.len() {
            let Some(hope) = self.bodies[i].devout.hope.clone() else { continue };
            let (id, tribe) = (self.bodies[i].id, self.bodies[i].tribe as usize);
            // What the god did since, and how this one felt about it. Praise names nobody who looked on, so for that the place counts.
            let saw = |s: &&super::Sign| s.step > hope.began && far(s.at, self.bodies[i].at) < 16.0;
            let acts: Vec<(Act, f32)> = self
                .signs
                .iter()
                .rev()
                .take(12)
                .filter(saw)
                .map(|s| (s.act, s.read.iter().find(|r| r.who == id).map_or(0.0, |r| r.feels)))
                .collect();
            let gave = |act: Act| act == Act::Rained && hope.lack == 0 || act == Act::Grown && hope.lack == 1;
            let fresh = hope.since + DAY_STEPS / 8 > step;
            let god = acts.iter().any(|a| gave(a.0));
            let kind = acts.iter().any(|a| a.0 == Act::Healed || a.0 == Act::Praised && fresh);
            let angry = acts.iter().any(|a| a.0 == Act::Scolded && fresh || a.1 < -0.3);
            let caught = || {
                self.tales
                    .iter()
                    .rev()
                    .take(40)
                    .any(|t| t.step > hope.began && t.tribe as usize == tribe && matches!(t.what, What::Caught { .. }))
            };
            let over = step >= hope.since + WINDOW[hope.lack as usize];
            let came = god
                || match hope.lack {
                    0 => rain,
                    1 => caught(),
                    2 => heat > hope.heat + WARMER,
                    _ => over,
                };
            if !angry && !came && !kind && !over {
                continue;
            }
            let good = (came || kind) && !angry;
            if !good && !angry {
                self.let_down(i, step, hope.lack, hope.led);
            }
            self.learns(i, &hope, good, god || kind, angry);
            let b = &mut self.bodies[i];
            b.devout.hope = None;
            if self.listens && !hope.led {
                b.followed(hope.by, if good { super::heed::ANSWERED } else { 0.0 });
            }
            if good {
                b.devout.sway(hope.moves, hope.lack, GAINS, 1.0);
                if god || kind {
                    b.trust = (b.trust + 0.08).min(1.0);
                }
                if hope.led {
                    let c = self.tribes[tribe].custom(hope.moves, hope.lack, id, step);
                    c.came += u32::from(came);
                    c.times = c.times.max(c.came);
                    c.god += u32::from(god);
                    c.kind += u32::from(kind && !came);
                }
            } else {
                b.devout.sway(hope.moves, hope.lack, 0.0, if angry { FAILS * FAILS } else { FAILS });
            }
        }
    }

    /// Once a day: has a rite become what half of a people does?
    pub(super) fn customs(&mut self, step: u64) {
        for t in 0..self.tribes.len() {
            let own: Vec<&Body> = self.bodies.iter().filter(|b| b.tribe as usize == t).collect();
            let holds = |c: &Custom| own.iter().filter(|b| b.devout.best(c.lack).is_some_and(|r| r.moves == c.moves && r.faith > HOLDS)).count();
            let new = self.tribes[t].customs.iter().position(|c| !c.told && holds(c) >= 4 && holds(c) * 2 >= own.len());
            if let Some(n) = new {
                let c = &mut self.tribes[t].customs[n];
                c.told = true;
                let (who, lack, moves) = (c.by, c.lack, c.moves);
                self.tell(step, t as u8, What::Custom { who, lack, moves });
            }
        }
    }
}

impl super::Tribe {
    fn custom(&mut self, moves: Moves, lack: u8, by: u32, step: u64) -> &mut Custom {
        let at = self.customs.iter().position(|c| c.moves == moves && c.lack == lack).unwrap_or_else(|| {
            if self.customs.len() >= CUSTOMS {
                // What was done least, and longest ago, is forgotten first.
                let least = (0..self.customs.len()).min_by_key(|i| (self.customs[*i].told, self.customs[*i].came, self.customs[*i].last));
                least.map(|i| self.customs.remove(i));
            }
            let new = Custom {
                moves,
                lack,
                by,
                first: step,
                last: step,
                times: 0,
                came: 0,
                god: 0,
                kind: 0,
                told: false,
            };
            self.customs.push(new);
            self.customs.len() - 1
        });
        self.customs[at].last = step;
        &mut self.customs[at]
    }
}
