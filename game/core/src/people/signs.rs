//! What people make of what the god does.
//!
//! Nothing here says what an act means. Everybody who sees one looks for what it was about, and there are only three places to look:
//! what they were doing themselves, what the one it happened to was doing, and the spot. Whoever already likes or dislikes a doing finds it
//! again more easily, so two people can take opposite lessons from the same act. Whether an unclear act was kind depends on how
//! much they trust the god by then.

use super::{
    body::{far, HALF},
    ground, Ground, People,
};
use crate::{
    craft::Thing,
    digest::Digest,
    land::Land,
    meet::{Being, Carved, Flung},
    minds::person::Known,
};
use serde::{Deserialize, Serialize};

/// How much of a liking a people must owe the god, on average, for a habit to count as still alive.
const OWED: f32 = 0.05;
/// How far an act is seen, in metres.
const SEEN: f32 = 14.0;
/// How many signs are remembered for the player, and how many carved stones and special spots there can be.
const SIGNS: usize = 160;
const STONES: usize = 24;
const SPOTS: usize = 6;
/// How far from a carved stone it can be read, in metres.
const READS: f32 = 5.0;
/// How far a special spot reaches, in metres.
const AROUND: f32 = 6.0;

/// What the god did, as anybody could see it. New ones go at the end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Act {
    Praised,
    Scolded,
    Lifted,
    Healed,
    Hurt,
    Killed,
    Carved,
    Rained,
    Struck,
    Grown,
    Moulded,
    Starred,
    /// The sun went dark. Nobody takes this for an everyday sign: see `omens.rs`.
    Darkened,
}

/// What somebody took an act to be about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum About {
    /// What they were doing themselves.
    Own(u8),
    /// What the one it happened to was doing.
    Theirs(u8),
    Spot,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Reading {
    pub who: u32,
    pub about: About,
    /// From -1, a punishment, to 1, a reward.
    pub feels: f32,
}

/// One act and what everybody who saw it made of it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sign {
    pub step: u64,
    pub act: Act,
    pub at: [f32; 2],
    /// The one it happened to, and their tribe.
    pub on: Option<(u32, u8)>,
    /// What that one was doing, or did last.
    pub doing: Option<u8>,
    pub read: Vec<Reading>,
}

/// A spot a tribe likes or shuns for what the god did there.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Spot {
    pub at: [f32; 2],
    pub feels: f32,
}

/// What the god carved into a stone: a thing somebody made, and what it was for.
#[derive(Clone, Serialize, Deserialize)]
pub struct Carving {
    pub stone: u32,
    pub doing: usize,
    pub known: Known,
    pub thing: Thing,
    pub maker: u32,
    pub step: u64,
    pub read_by: Vec<u32>,
}

/// How much more or less a tribe is drawn to a place because of its special spots.
pub fn drawn(spots: &[Spot], at: [f32; 2]) -> f32 {
    spots.iter().map(|s| s.feels * (1.0 - far(s.at, at) / AROUND).max(0.0)).sum()
}

impl People {
    /// How an act feels to somebody who sees it. `target` is true for the one it happens to.
    fn feels(&self, act: Act, i: usize, target: bool) -> f32 {
        let body = &self.bodies[i];
        match act {
            Act::Praised => 0.6,
            Act::Scolded => -0.6,
            Act::Healed => 0.9,
            Act::Killed => -1.0,
            Act::Hurt => {
                if target {
                    -1.0
                } else {
                    -0.6
                }
            }
            Act::Struck => -0.7,
            Act::Grown => 0.6,
            // These could mean anything. Whoever trusts the god, or thinks it likes what they were doing, takes them well.
            Act::Lifted | Act::Carved | Act::Moulded | Act::Starred | Act::Darkened => (body.trust * 0.6 + self.deserves(i) * 0.5).clamp(-0.6, 0.6),
            // Welcome to the thirsty, a nuisance to everybody else.
            Act::Rained => body.wants[0] - 0.35 + body.trust * 0.3,
        }
    }

    /// What somebody was at just now, or did last.
    pub(super) fn at_work(&self, i: usize) -> Option<usize> {
        self.bodies[i].last.as_ref().map(|l| l.0.doing)
    }

    /// Everybody near enough sees an act and makes something of it.
    pub(super) fn sign(&mut self, step: u64, act: Act, at: [f32; 2], on: Option<u32>) {
        self.at_their_spot(step, act, at);
        let target = on.and_then(|id| self.bodies.iter().position(|b| b.id == id));
        let (mut read, mut felt, mut saw) = (vec![], vec![], vec![]);
        let mut struck = vec![];
        for i in 0..self.bodies.len() {
            // The dead make nothing of it.
            if self.bodies[i].strength <= 0.0 || far(self.bodies[i].at, at) > SEEN || self.bodies[i].days(step) < super::life::WALKS && self.bodies[i].parent.is_some() {
                continue;
            }
            let feels = self.feels(act, i, Some(i) == target);
            saw.push(i);
            let moved = self.struck_by(i, act, feels);
            let trust = &mut self.bodies[i].trust;
            // Harm is remembered longer than kindness.
            *trust = (*trust + moved * feels * if feels < 0.0 { 0.35 } else { 0.2 } + if act == Act::Lifted { 0.03 } else { 0.0 }).clamp(-1.0, 1.0);
            if feels.abs() > 0.08 {
                felt.push((i, feels));
            }
            // Praise and scolding already say what they are about.
            if matches!(act, Act::Praised | Act::Scolded) {
                if let Some(doing) = target.and_then(|t| self.at_work(t)) {
                    let share = if Some(i) == target { 1.0 } else { 0.5 };
                    self.credit(i, About::Own(doing as u8), feels * share);
                }
                struck.push((i, feels, target.and_then(|t| self.at_work(t)).map(|d| About::Own(d as u8))));
                continue;
            }
            if feels.abs() < 0.08 {
                continue;
            }
            let Some(about) = self.read(i, target, feels) else { continue };
            struck.push((i, feels, Some(about)));
            self.credit(i, about, feels);
            let (who, tribe) = (self.bodies[i].id, self.bodies[i].tribe as usize);
            match about {
                About::Own(doing) | About::Theirs(doing) => self.minds.omen(who, doing as usize, feels),
                About::Spot => self.tribes[tribe].mark(at, feels * 0.5),
            }
            read.push(Reading { who, about, feels });
        }
        self.share(&felt);
        self.struck(step, act, at, target, &struck, &saw);
        self.guessed(step, act, at, &saw);
        self.met_you(step, act, &saw, target);
        let on = target.map(|t| (self.bodies[t].id, self.bodies[t].tribe));
        let doing = target.and_then(|t| self.at_work(t)).map(|d| d as u8);
        self.signs.push(Sign { step, act, at, on, doing, read });
        if self.signs.len() > SIGNS {
            self.signs.remove(0);
        }
    }

    /// Somebody is praised for what they did last: remember since when this people owes you its taste for that.
    pub(super) fn praised(&mut self, step: u64, who: u32) {
        let Some(tribe) = self.body(who).map(|b| b.tribe) else { return };
        let Some(doing) = self.minds.person(who).and_then(|p| p.last.as_ref()).map(|l| l.doing) else {
            return;
        };
        let taught = &mut self.tribes[tribe as usize].taught[doing];
        let owed: Vec<f32> = self
            .bodies
            .iter()
            .filter(|b| b.tribe == tribe)
            .filter_map(|b| self.minds.person(b.id))
            .map(|p| p.likes[doing].due)
            .collect();
        let holds = owed.iter().sum::<f32>() > OWED * owed.len() as f32;
        *taught = Some([taught.filter(|_| holds).map_or(step, |t| t[0]), step]);
    }

    /// The one place that decides what somebody takes an act to be about.
    fn read(&mut self, i: usize, target: Option<usize>, feels: f32) -> Option<About> {
        let mind = self.minds.person(self.bodies[i].id)?;
        let own = self.at_work(i);
        let theirs = target.filter(|t| *t != i).and_then(|t| self.at_work(t));
        // They find most easily what they half believed already.
        let fits = |doing: usize| (1.0 + (mind.likes[doing].much * feels).max(0.0) * 2.0) * self.expects_god(i, doing, feels);
        let chances = [
            (own.map(|d| About::Own(d as u8)), own.map_or(0.0, fits)),
            (theirs.map(|d| About::Theirs(d as u8)), theirs.map_or(0.0, |d| fits(d) * 1.5)),
            (Some(About::Spot), 0.8),
        ];
        let mut draw = self.luck.unit() * chances.iter().map(|c| c.1).sum::<f32>();
        for (about, chance) in chances {
            draw -= chance;
            if draw <= 0.0 {
                return about;
            }
        }
        Some(About::Spot)
    }

    /// The hand closes around somebody.
    pub(super) fn hold(&mut self, step: u64, who: u32, land: &mut Land) {
        let Some(b) = self.body(who).filter(|b| !Self::is_carried(b, step)) else { return };
        let at = [b.at[0], land.height(b.at[0], b.at[1]) + HALF, b.at[1]];
        land.meet.fling(Flung {
            held: true,
            god: true,
            ..Flung::new(Being::Person(who), at, HALF)
        });
        self.sign(step, Act::Lifted, [at[0], at[2]], Some(who));
    }

    pub(super) fn heal(&mut self, step: u64, who: u32) {
        let Some(i) = self.bodies.iter().position(|b| b.id == who) else { return };
        let b = &mut self.bodies[i];
        b.strength = 1.0;
        b.wants.iter_mut().for_each(|w| *w *= 0.6);
        let at = b.at;
        self.sign(step, Act::Healed, at, Some(who));
    }

    /// Carve what somebody made last. A stone carries one carving; a new one replaces the old.
    pub(super) fn carve(&mut self, step: u64, stone: u32, who: u32, land: &mut Land) {
        let Some((known, thing, doing)) = self.minds.keepsake(who) else { return };
        let had = self.carvings.iter().position(|c| c.stone == stone);
        // The oldest carving wears away if there are too many.
        if let Some(i) = had.or((self.carvings.len() >= STONES).then_some(0)) {
            let old = self.carvings.remove(i).stone;
            land.meet.carved.retain(|c| c.stone != old);
        }
        self.carvings.push(Carving {
            stone,
            doing,
            known,
            thing,
            maker: who,
            step,
            read_by: vec![who],
        });
        land.meet.carved.retain(|c| c.stone != stone);
        // `things.rs` knows where the stone lies and writes it here before anybody reads.
        land.meet.carved.push(Carved { stone, at: [1e6, 1e6] });
        self.keep_carved();
    }

    pub(super) fn keep_carved(&mut self) {
        self.minds.carved = self.carvings.iter().map(|c| c.known.work).chain(self.gifts.iter().map(|g| g.work)).collect();
        self.minds.carved.extend(self.tribes.iter().flat_map(|t| t.legacy.iter().map(|l| l.0)));
    }

    /// Somebody stands near a carved stone for the first time: they see the thing on it and may go on from it.
    pub(super) fn read_stones(&mut self, i: usize, land: &Land) {
        let (who, at) = (self.bodies[i].id, self.bodies[i].at);
        let tribe = self.bodies[i].tribe as usize;
        for c in &land.meet.carved {
            if far(c.at, at) > READS {
                continue;
            }
            let Some(carving) = self.carvings.iter_mut().find(|k| k.stone == c.stone && !k.read_by.contains(&who)) else {
                continue;
            };
            carving.read_by.push(who);
            let could = self.tribes[tribe].can(&carving.thing);
            self.minds.shown(who, carving.doing, &carving.known, could);
        }
    }

    pub(super) fn digest_signs(&self, d: &mut Digest) {
        for s in &self.signs {
            d.number(s.step << 8 | s.act as u64);
            s.read.iter().for_each(|r| d.real(r.feels));
        }
        for c in &self.carvings {
            d.number(u64::from(c.stone) << 32 | u64::from(c.known.work));
            d.number(c.read_by.len() as u64);
        }
        for s in self.tribes.iter().flat_map(|t| t.spots.iter().chain(&t.shuns)) {
            s.at.iter().chain([&s.feels]).for_each(|v| d.real(*v));
        }
    }
}

impl super::Tribe {
    /// Something happened here that the tribe will not forget soon.
    fn mark(&mut self, at: [f32; 2], feels: f32) {
        mark(&mut self.spots, at, feels);
    }

    /// Strangers drove somebody off here.
    pub(super) fn shun(&mut self, at: [f32; 2], feels: f32) {
        mark(&mut self.shuns, at, feels);
    }

    /// A day passes, and memories fade.
    pub(super) fn fade(&mut self) {
        self.spent.iter_mut().for_each(|s| *s *= 0.8);
        self.fare.fade();
        for (spots, left) in [(&mut self.spots, 0.97), (&mut self.shuns, 0.93)] {
            spots.iter_mut().for_each(|s| s.feels *= left);
            spots.retain(|s| s.feels.abs() > 0.05);
        }
    }
}

fn mark(spots: &mut Vec<Spot>, at: [f32; 2], feels: f32) {
    if let Some(s) = spots.iter_mut().find(|s| far(s.at, at) < AROUND / 2.0) {
        s.feels = (s.feels + feels).clamp(-1.0, 1.0);
        return;
    }
    spots.push(Spot { at, feels });
    if spots.len() > SPOTS {
        let least = (0..spots.len()).min_by(|a, b| spots[*a].feels.abs().total_cmp(&spots[*b].feels.abs()));
        least.map(|i| spots.remove(i));
    }
}

impl Ground {
    /// Away from a danger, as far as a few seconds of running go.
    pub(super) fn away(from: [f32; 2], at: [f32; 2]) -> [f32; 2] {
        let gone = far(from, at).max(0.1);
        let edge = Land::reach() - 2.0;
        [0, 1].map(|k| (at[k] + (at[k] - from[k]) / gone * 8.0).clamp(-edge, edge))
    }
}

/// The cell somebody runs to.
pub(super) fn refuge(from: [f32; 2], at: [f32; 2]) -> usize {
    ground::cell(Ground::away(from, at))
}
