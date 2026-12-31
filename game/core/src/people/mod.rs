//! People: blank minds with bodies, living on the island in small tribes.
//!
//! The minds in `minds/` decide; this part gives them legs, thirst, hunger, cold, children and an end. It says what is
//! possible where, and what it does to a body. It never says what is a good idea.
//! - `body.rs`: one body: where it is, what it lacks, how strong it is.
//! - `ground.rs`: what a stretch of land offers: what lies there, and where a doing can be done.
//! - `hands.rs`: the world's side of the minds' door.
//! - `tribe.rs`: where tribes begin, and what their land can make.
//! - `harm.rs`: stones, falls and the god's hand.
//! - `signs.rs`: what people make of what the god does.
//! - `life.rs`: birth, growing up, and death.
//!
//! They change the land they live on: feet wear a clearing around a home, fires take wood, food runs out where it is taken.
//!
//! What is simple here on purpose: there are no nights, animals only shy away and leave their dead, a thing is used where it was made up and never
//! wears out, and food is a share of what grows in a cell.

pub mod body;
pub mod ground;
mod hands;
mod harm;
mod life;
pub mod signs;
mod tribe;

pub use body::{Body, Busy, Goal};
pub use life::{How, Tale, What};
pub use signs::{About, Act, Carving, Reading, Sign, Spot};
pub use tribe::Tribe;

use crate::{
    chance::Chance,
    craft::Thing,
    deed::Deed,
    digest::Digest,
    land::Land,
    meet::Being,
    minds::{Habits, Minds, Tried, Work},
    part::{Part, Shared},
    STEPS_PER_SECOND,
};
use ground::Ground;
use hands::Hands;
use serde::{Deserialize, Serialize};

/// Steps between two turns: people move ten times a second.
const TURN: u64 = 6;
/// Seconds in one turn.
const SECONDS: f32 = TURN as f32 / STEPS_PER_SECOND as f32;
/// How far somebody sees what another does, in metres, and how many can look on at once.
const SEES: f32 = 6.0;
const LOOK_ON: usize = 3;
/// The doing that burns something, by its place in `craft/doings.rs`.
const BURNS: usize = 8;
/// How many tries somebody remembers. Enough for a third of a life, and it keeps saves small.
const REMEMBERS: usize = 400;

#[derive(Serialize, Deserialize)]
pub struct People {
    pub minds: Minds<Thing>,
    /// In order of birth, like the people in `minds`.
    pub bodies: Vec<Body>,
    pub tribes: Vec<Tribe>,
    pub ground: Ground,
    /// What was worth telling, oldest first.
    pub tales: Vec<Tale>,
    /// What the god did lately and what everybody made of it, oldest first.
    pub signs: Vec<Sign>,
    pub carvings: Vec<Carving>,
    luck: Chance,
}

impl People {
    pub fn new(seed: u64, land: &Land) -> Self {
        let mut people = Self {
            minds: Minds::new(
                seed,
                Habits {
                    remembers: REMEMBERS,
                    ..Habits::default()
                },
            ),
            bodies: vec![],
            tribes: vec![],
            ground: Ground::new(land),
            tales: vec![],
            signs: vec![],
            carvings: vec![],
            luck: Chance::new(seed, "people", 0),
        };
        people.settle(land);
        people
    }

    pub fn body(&self, id: u32) -> Option<&Body> {
        self.bodies.binary_search_by_key(&id, |b| b.id).ok().map(|i| &self.bodies[i])
    }

    /// The best work anyone alive in this tribe has for a doing.
    pub fn best(&self, tribe: u8, doing: usize) -> Option<(u32, &Work<Thing>)> {
        let own = self.bodies.iter().filter(|b| b.tribe == tribe).filter_map(|b| self.minds.person(b.id)?.known.get(doing)?.first());
        let best = own.max_by(|a, b| a.worth().total_cmp(&b.worth()).then(b.work.cmp(&a.work)))?;
        Some((best.work, &self.minds.works[&best.work]))
    }

    /// Those of the tribe near enough to see what this one does, nearest first. Strangers are watched too warily to learn from:
    /// even one lesson in a thousand from outside makes two tribes the same in the end (`tests/drift.txt`).
    fn onlookers(&self, i: usize) -> Vec<u32> {
        let (here, tribe) = (self.bodies[i].at, self.bodies[i].tribe);
        let mut near: Vec<(f32, u32)> = self
            .bodies
            .iter()
            .enumerate()
            .filter(|(j, b)| *j != i && b.tribe == tribe)
            .map(|(_, b)| (body::far(b.at, here), b.id))
            .filter(|(far, _)| *far < SEES)
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        near.truncate(LOOK_ON);
        near.into_iter().map(|n| n.1).collect()
    }

    /// One person's turn: go on with what they were doing, or think of something new.
    fn live(&mut self, i: usize, step: u64, land: &mut Land) {
        if self.carried(i, step) || land.meet.flung(Being::Person(self.bodies[i].id)).is_some() {
            return;
        }
        match std::mem::replace(&mut self.bodies[i].goal, Goal::Think) {
            Goal::Think => self.think(i, land),
            Goal::Flee { cell, until } => {
                if step < until && self.bodies[i].run(ground::middle(cell), land, SECONDS) {
                    self.bodies[i].goal = Goal::Flee { cell, until };
                }
            }
            Goal::Walk { cell, tries, then } => {
                let stuck = !self.bodies[i].walk(ground::middle(cell), land, SECONDS);
                self.bodies[i].goal = if stuck && tries < 3 {
                    match self.ground.pick(land, &self.tribes[self.bodies[i].tribe as usize], self.bodies[i].at, then.doing(), &mut self.luck) {
                        Some(cell) => Goal::Walk { cell, tries: tries + 1, then },
                        None => Goal::Think,
                    }
                } else if stuck {
                    Goal::Think
                } else if self.bodies[i].there(ground::middle(cell)) {
                    let seconds = self.luck.between(2.5, 5.0);
                    Goal::Do {
                        cell,
                        until: step + (seconds * STEPS_PER_SECOND as f32) as u64,
                        then,
                    }
                } else {
                    Goal::Walk { cell, tries, then }
                };
            }
            Goal::Do { until, cell, then } if step < until => self.bodies[i].goal = Goal::Do { until, cell, then },
            Goal::Do { cell, then, .. } => self.finish(i, step, cell, then, land),
        }
    }

    fn home(&self, i: usize) -> [f32; 2] {
        self.tribes[self.bodies[i].tribe as usize].home
    }

    /// Decide what to do next and where to go for it.
    fn think(&mut self, i: usize, land: &Land) {
        let known = self.minds.person(self.bodies[i].id).map(|p| &p.known);
        let then = match self.bodies[i].urge(known) {
            Some(need) => Busy::Urge(need),
            None => {
                let hands = Hands {
                    bodies: &mut self.bodies,
                    tribes: &self.tribes,
                    gives: 0.0,
                };
                let id = hands.bodies[i].id;
                match self.minds.plan(id, &hands) {
                    Some(plan) => Busy::Try(Box::new(plan)),
                    None => return,
                }
            }
        };
        let (tribe, at) = (&self.tribes[self.bodies[i].tribe as usize], self.bodies[i].at);
        // Where nothing fits they try it where they stand, and learn that it does nothing there.
        let cell = self.ground.pick(land, tribe, at, then.doing(), &mut self.luck).unwrap_or(ground::cell(at));
        self.bodies[i].goal = Goal::Walk { cell, tries: 0, then };
    }

    /// The moment something is done: the land gives, the body feels it, the mind learns and others see.
    fn finish(&mut self, i: usize, step: u64, cell: usize, then: Busy, land: &mut Land) {
        let doing = then.doing();
        let gives = self.ground.gives(land, cell, doing);
        let took = match then {
            Busy::Urge(need) => self.bodies[i].bare(need, gives),
            Busy::Try(plan) => {
                let (id, onlookers) = (self.bodies[i].id, self.onlookers(i));
                let thing = plan.thing.clone();
                let mut hands = Hands {
                    bodies: &mut self.bodies,
                    tribes: &self.tribes,
                    gives,
                };
                let Some(tried) = self.minds.carry_out(step, id, *plan, &onlookers, &mut hands) else { return };
                let food = tried.gave[1];
                self.tribes[self.bodies[i].tribe as usize].spent[tried.doing] += 1.0;
                if tried.doing == BURNS && tried.gave[2] > 0.0 {
                    Ground::cut(land, self.home(i), &mut self.luck);
                }
                self.remember(i, &tried);
                self.bodies[i].last = Some((tried, thing));
                food
            }
        };
        self.ground.take(cell, doing, took);
        self.read_stones(i, land);
    }

    /// Note it when a tribe has never done so well at something, or when strangers looked on.
    fn remember(&mut self, i: usize, tried: &Tried) {
        let tribe = self.bodies[i].tribe;
        let worth: f32 = tried.gave.iter().sum();
        let best = &mut self.tribes[tribe as usize].best[tried.doing];
        if tried.changed && worth > *best + 0.25 {
            *best = worth;
            self.tell(
                tried.step,
                tribe,
                What::Better {
                    who: tried.who,
                    doing: tried.doing as u8,
                    work: tried.work,
                },
            );
        }
        let here = self.bodies[i].at;
        let stranger = self.bodies.iter().find(|b| b.tribe != tribe && body::far(b.at, here) < SEES).map(|b| b.tribe);
        if let Some(other) = stranger {
            let met = &mut self.tribes[tribe as usize].met;
            if met.is_none_or(|last| tried.step > last + crate::weather::DAY_STEPS * 5) {
                self.tell(tried.step, tribe, What::Met { other });
            }
            self.tribes[tribe as usize].met = Some(tried.step);
        }
    }
}

impl Part for People {
    fn every(&self) -> u64 {
        TURN
    }

    fn deed(&mut self, deed: &Deed, shared: &mut Shared) {
        let step = shared.step;
        match deed {
            Deed::Praise { who, much } => {
                self.minds.praise(*who, (*much).clamp(-1000, 1000) as f32 / 1000.0);
                if let Some(at) = self.body(*who).map(|b| b.at) {
                    self.sign(step, if *much > 0 { Act::Praised } else { Act::Scolded }, at, Some(*who));
                }
            }
            Deed::HoldPerson { who } => self.hold(step, *who, shared.land),
            Deed::Heal { who } => self.heal(step, *who),
            Deed::Carve { stone, who } => self.carve(step, *stone, *who, shared.land),
            _ => {}
        }
    }

    fn turn(&mut self, shared: &mut Shared) {
        let (step, land) = (shared.step, &mut *shared.land);
        if self.ground.day != land.island.day {
            self.ground.new_day(land);
            self.move_on(step, land);
            self.look_around(land);
            for (t, tribe) in self.tribes.iter_mut().enumerate() {
                tribe.fade();
                Ground::tread(land, tribe.home, self.bodies.iter().filter(|b| b.tribe as usize == t).count());
            }
        }
        // Animals keep away from people, whatever people have in mind.
        self.harm(step, land);
        land.beasts.frights = self.bodies.iter().map(|b| b.at).collect();
        for i in 0..self.bodies.len() {
            self.live(i, step, land);
        }
        self.age(step, land);
    }

    fn digest(&self, digest: &mut Digest) {
        self.minds.digest(digest);
        self.bodies.iter().for_each(|b| b.digest(digest));
        self.tribes.iter().for_each(|t| t.digest(digest));
        self.ground.digest(digest);
        self.digest_signs(digest);
        digest.number(self.tales.len() as u64);
        digest.number(self.luck.clone().draw());
    }
}
