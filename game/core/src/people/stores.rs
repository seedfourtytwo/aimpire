//! Food that is put by.
//!
//! Whoever gets more food than they can eat has the rest in hand until the next morning. One doing leaves it at home with whatever thing
//! they made for it. It spoils by the laws in `craft/keep.rs`. Anybody hungry who lives there eats from it, and only then do they find
//! out that it was worth anything. Nobody is told that it is.

use super::{
    body::{far, STILLS},
    ground::cell,
    life::What,
    People,
};
use crate::{
    craft::{keep, looks, Thing},
    digest::Digest,
    land::Land,
    minds::Tried,
};
use serde::{Deserialize, Serialize};

/// The doing that leaves food somewhere, by its place in `craft/doings.rs`.
pub const PUTS: usize = 10;
/// How much somebody can have in hand, and how much they eat at once.
pub(super) const ARMS: f32 = 3.0;
const MEAL: f32 = 1.5;
/// Less than this is no meal and nobody walks to it.
pub(super) const SCRAPS: f32 = 0.3;
/// How far from home they know what is put by, in metres.
const KNOWN: f32 = 8.0;
/// How far the hungry go for what was left behind, in metres.
const RECALLS: f32 = 30.0;
/// The most places with food on a land. The emptiest makes room.
const MOST: usize = 120;

/// Food somewhere, and the thing that is to keep it.
#[derive(Clone, Serialize, Deserialize)]
pub struct Store {
    pub id: u32,
    pub at: [f32; 2],
    pub thing: Thing,
    pub work: u32,
    /// The work it was changed from, and how that change felt: what the maker learns from once it shows what it is worth.
    pub from: Option<u32>,
    pub senses: Vec<f32>,
    pub maker: u32,
    pub food: f32,
    /// How much was eaten from it so far.
    pub eaten: f32,
    /// How many days ago it was put there, on average, and how much of it is still good, 0 to 1.
    pub age: f32,
    pub good: f32,
    /// The best anybody saw of it: days it lay there, each counted as far as the food was still good.
    pub lasted: f32,
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Stores {
    pub all: Vec<Store>,
    next: u32,
    /// Put by, eaten or grabbed by strangers, gone bad, and given up for want of room, so far.
    pub tally: [f32; 4],
}

impl Stores {
    pub fn digest(&self, digest: &mut Digest) {
        for s in &self.all {
            digest.number(u64::from(s.id) << 32 | u64::from(s.work));
            digest.number(looks(&s.thing));
            digest.number(u64::from(s.maker) << 32 | u64::from(s.from.map_or(0, |f| f + 1)));
            s.senses.iter().for_each(|v| digest.real(*v));
            s.at.iter().chain([&s.food, &s.eaten, &s.age, &s.good, &s.lasted]).for_each(|v| digest.real(*v));
        }
        digest.number(u64::from(self.next));
        self.tally.iter().for_each(|v| digest.real(*v));
    }

    /// Where the most is put by around a home, if it is a meal, and how much of it somebody eats at once.
    pub fn near(&self, home: [f32; 2]) -> Option<(usize, f32)> {
        self.fullest(|s| far(s.at, home) < KNOWN).map(|n| (cell(self.all[n].at), self.all[n].food.min(MEAL)))
    }

    /// The store in this spot that somebody would eat from. Several often stand in one.
    pub fn at(&self, spot: usize) -> Option<usize> {
        self.fullest(|s| cell(s.at) == spot)
    }

    fn fullest(&self, fits: impl Fn(&Store) -> bool) -> Option<usize> {
        let meals = self.all.iter().enumerate().filter(|(_, s)| s.food > SCRAPS && fits(s));
        meals.max_by(|(_, a), (_, b)| a.food.total_cmp(&b.food).then(b.id.cmp(&a.id))).map(|(n, _)| n)
    }
}

/// How much of this food stays in hand, when this much is wanted.
pub(super) fn rest(food: f32, wants: f32) -> f32 {
    (food - wants / STILLS).max(0.0)
}

/// What they see in it: not that food was there, which it is in summer anywhere, but that it was still good after so many days.
fn worth(store: &Store) -> f32 {
    (store.lasted / 4.0).min(3.0)
}

impl People {
    pub(super) fn in_hand(&mut self, i: usize, rest: f32) {
        self.bodies[i].spare = (self.bodies[i].spare + rest).min(ARMS);
    }

    /// Somebody leaves what they have in hand here, with this thing. One like it that has room is filled up first.
    pub(super) fn put_by(&mut self, i: usize, at: [f32; 2], tried: &Tried, thing: &Thing, senses: Vec<f32>) {
        let (maker, spare) = (self.bodies[i].id, self.bodies[i].spare);
        if spare <= 0.0 {
            return;
        }
        let holds = keep::holds(thing);
        // If the one they have is full, they put up another like it.
        let room = |s: &Store| s.work == tried.work && far(s.at, at) < KNOWN && s.food + SCRAPS < holds;
        let had = self.stores.all.iter().position(room);
        let at = match had {
            Some(n) => n,
            None => {
                if self.stores.all.len() >= MOST {
                    let least = (0..MOST).min_by(|a, b| self.stores.all[*a].food.total_cmp(&self.stores.all[*b].food)).unwrap_or(0);
                    self.tally_lost(least);
                    self.give_up(tried.step, least);
                }
                self.stores.next += 1;
                self.stores.all.push(Store {
                    id: self.stores.next,
                    at,
                    thing: thing.clone(),
                    work: tried.work,
                    from: tried.from,
                    senses,
                    maker,
                    food: 0.0,
                    eaten: 0.0,
                    age: 0.0,
                    good: 1.0,
                    lasted: 0.0,
                });
                self.stores.all.len() - 1
            }
        };
        let store = &mut self.stores.all[at];
        let put = spare.min(holds - store.food).max(0.0);
        let old = store.food / (store.food + put).max(0.001);
        store.age *= old;
        store.good = 1.0 + (store.good - 1.0) * old;
        store.food += put;
        self.bodies[i].spare -= put;
        self.stores.tally[0] += put;
    }

    /// A hungry one eats what is put by here. Returns false if there is nothing.
    pub(super) fn eat_kept(&mut self, i: usize, step: u64, spot: usize) -> bool {
        let Some(n) = self.stores.at(spot) else {
            return false;
        };
        let lack = self.bodies[i].wants[1];
        let store = &mut self.stores.all[n];
        let food = MEAL.min(store.food).min(lack / STILLS);
        store.food -= food;
        store.eaten += food;
        store.lasted = store.lasted.max(store.age * store.good);
        self.stores.tally[1] += food;
        let store = store.clone();
        self.bodies[i].feel([0.0, food, 0.0]);
        // The one who eats and the one who put it there both see what it was good for.
        for who in [self.bodies[i].id, store.maker] {
            self.minds.proved(step, who, PUTS, (store.work, store.maker, store.from), &store.thing, [0.0, worth(&store), 0.0], lack);
        }
        if let Some(m) = self.bodies.iter().position(|b| b.id == store.maker) {
            self.bond(i, m, super::bonds::Tie::Help, super::bonds::FED);
        }
        let tribe = self.bodies[i].tribe;
        if !std::mem::replace(&mut self.tribes[tribe as usize].kept, true) {
            self.tell(
                step,
                tribe,
                What::Kept {
                    who: self.bodies[i].id,
                    maker: store.maker,
                },
            );
        }
        true
    }

    /// Where the most lies that nobody lives beside any more, and how much of it somebody eats at once. They remember where people lived.
    pub(super) fn left_behind(&self, i: usize) -> Option<(usize, f32)> {
        let lived_in = |t: usize| self.bodies.iter().any(|b| b.tribe as usize == t);
        let homes: Vec<[f32; 2]> = (0..self.tribes.len()).filter(|t| lived_in(*t)).map(|t| self.tribes[t].home).collect();
        let (at, all) = (self.bodies[i].at, &self.stores);
        all.fullest(|s| far(s.at, at) < RECALLS && homes.iter().all(|h| far(s.at, *h) >= KNOWN))
            .map(|n| (cell(all.all[n].at), all.all[n].food.min(MEAL)))
    }

    fn tally_lost(&mut self, n: usize) {
        let food = std::mem::take(&mut self.stores.all[n].food);
        self.stores.tally[3] += food;
    }

    /// Nothing more comes of it. Whoever made it learns from what it was worth.
    fn give_up(&mut self, step: u64, n: usize) {
        let store = self.stores.all.remove(n);
        self.stores.tally[2] += store.food;
        if !store.senses.is_empty() {
            self.minds.came_of(step, store.maker, PUTS, &store.senses, worth(&store));
        }
    }

    /// Each morning what is in hand is gone, and what is put by has gone a little bad.
    pub(super) fn spoil(&mut self, step: u64, land: &Land) {
        self.bodies.iter_mut().for_each(|b| b.spare = 0.0);
        let sky = &land.island.sky;
        for s in &mut self.stores.all {
            let i = cell(s.at);
            let l = &land.island;
            // Snow keeps food dry.
            let rain = if sky.heat < 0.0 { 0.0 } else { (sky.rain * 6.0).min(1.0) };
            let ground = if l.pool[i] > 0.1 { 1.0 } else { (l.damp[i] / l.soil[i].max(0.05)).clamp(0.0, 1.0) };
            let share = keep::spoils(&s.thing, sky.heat, rain, ground).clamp(0.0, 1.0);
            let lost = s.food * share;
            s.good *= 1.0 - share;
            s.food -= lost;
            s.age += 1.0;
            self.stores.tally[2] += lost;
        }
        for n in (0..self.stores.all.len()).rev() {
            if self.stores.all[n].food < SCRAPS {
                self.give_up(step, n);
            }
        }
    }
}
