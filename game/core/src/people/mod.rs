//! People: blank minds with bodies, living on the island in small tribes.
//!
//! The minds in `minds/` decide; this part gives them legs, thirst, hunger, cold, children and an end. It says what is
//! possible where, and what it does to a body. It never says what is a good idea.
//! - `beliefs.rs`: what people expect, why they think things go well or badly, and what they think the god likes.
//! - `bonds.rs`: who likes whom, and how a people that grows apart becomes two.
//! - `body.rs`: one body: where it is, what it lacks, how strong it is.
//! - `flame.rs`: getting something to burn: on a fire, from a fire far off, or by rubbing.
//! - `ground.rs`: what a stretch of land offers: what lies there, and where a doing can be done.
//! - `hands.rs`: the world's side of the minds' door.
//! - `heaps.rs`: what is left of meals, in heaps that grow and stay.
//! - `stores.rs`: food that is put by, and what they make of it later.
//! - `tribe.rs`: where tribes begin, and what their land can make.
//! - `speech.rs`: calling others, understanding calls, helping each other, and words carved by the god.
//! - `stars.rs`: fetching what fell from the sky, and how much of it each people has.
//! - `harm.rs`: stones, falls and the god's hand.
//! - `hunt.rs`: blows that reach an animal.
//! - `heed.rs`: whom people go by.
//! - `loans.rs`: a hand with the work and words, between peoples on good terms.
//! - `rites.rs`: gestures against a lack, and what people credit them with.
//! - `legends.rs`: what they tell of the god's deeds long after, and get wrong.
//! - `shouts.rs`: calling others to what has a name, and names the god carves.
//! - `senses.rs`: words for what they sense.
//! - `names.rs`: names for what has no word, made of two words they know.
//! - `guess.rs`: what they expect the god to do next, learnt from what it did.
//! - `creed.rs`: customs that take root in a spot, are handed on and outlive those who began them.
//! - `signs.rs`: what people make of what the god does.
//! - `life.rs`: birth, growing up, and death.
//!
//! They change the land they live on: feet wear a clearing around a home and trails to where they often go, fires take wood, food runs out where it is taken.
//!
//! What is simple here on purpose: nobody sleeps, a thing is used where it was made up and never
//! wears out, and food is a share of what grows in a cell.

pub mod adrift;
pub mod ages;
pub mod beliefs;
pub mod body;
pub mod bonds;
pub mod creed;
pub mod fare;
mod flame;
pub mod gifts;
pub mod ground;
pub mod guess;
mod hands;
mod harm;
pub mod heaps;
pub mod heed;
pub mod hunt;
pub mod insight;
pub mod legends;
mod life;
pub mod loans;
pub mod names;
pub mod omens;
pub mod rites;
pub mod senses;
pub mod shouts;
pub mod signs;
pub mod speech;
pub mod stars;
pub mod stores;
mod stories;
pub mod strangers;
mod tribe;

pub use body::{Body, Busy, Goal};
pub use gifts::Gift;
pub use life::{How, Tale, What};
pub use signs::{About, Act, Carving, Reading, Sign, Spot};
pub use tribe::Tribe;

use crate::{
    chance::Chance,
    craft::Thing,
    deed::Deed,
    digest::Digest,
    land::Land,
    marks::Standing,
    meet::Being,
    minds::{nature, Habits, Minds, Tried, Work},
    part::{Part, Shared},
    STEPS_PER_SECOND,
};
use ground::Ground;
use hands::Hands;
use serde::{Deserialize, Serialize};
use speech::Speech;

/// Steps between two turns: people move ten times a second.
const TURN: u64 = 6;
/// Seconds in one turn.
const SECONDS: f32 = TURN as f32 / STEPS_PER_SECOND as f32;
/// How far somebody sees what another does, in metres, and how many can look on at once.
const SEES: f32 = 6.0;
const LOOK_ON: usize = 3;
/// How much a spot has to give before anybody goes back to what stands there.
const BEARS: f32 = 0.2;
/// The doing that burns something, by its place in `craft/doings.rs`.
pub const BURNS: usize = 8;
/// The bit that wood has in `Kind::from`, by its place in `matter/nature.rs`.
const WOOD: u32 = 1 << 10;
/// The doing that hangs something around the shoulders.
pub const WEARS: usize = 9;
/// How many tries somebody remembers. Enough for a third of a life, and it keeps saves small.
const REMEMBERS: usize = 400;
/// How many lie under one length of a roof.
const FITS: f32 = 1.5;

#[derive(Serialize, Deserialize)]
pub struct People {
    pub minds: Minds<Thing>,
    /// In order of birth, like the people in `minds`.
    pub bodies: Vec<Body>,
    pub tribes: Vec<Tribe>,
    pub ground: Ground,
    /// What was worth telling, oldest first.
    pub tales: Vec<Tale>,
    pub speech: Speech,
    pub stores: stores::Stores,
    pub heaps: heaps::Heaps,
    pub between: strangers::Between,
    /// Whether beliefs change what people choose. Tests turn it off to see what beliefs cost or bring.
    pub superstitious: bool,
    /// Whether people find out whose word is worth following. Tests turn it off to see what that changes.
    pub listens: bool,
    /// Whether people make moves against a lack. Tests turn it off to see what it costs.
    pub rites: bool,
    /// Whether customs take root in a spot and are handed on. Tests turn it off to see what that costs or changes.
    pub creeds: bool,
    /// Whether people learn to guess what the god will do. Tests turn it off to see what that costs or changes.
    pub reads: bool,
    /// Whether they tell each other what the god did. Tests turn it off to see what that costs or changes.
    pub tells: bool,
    /// What really happened, for every story somebody still tells.
    pub truths: Vec<legends::Truth>,
    /// Heaps of stones where people hold to a spot, or once did.
    pub cairns: Vec<creed::Cairn>,
    /// Whether people of different peoples deal with each other. Tests turn it off to see what that costs or brings.
    pub mingles: bool,
    /// Tests turn it on to see whether it matters who did what: then likings change as much, but towards anybody.
    pub shuffled: bool,
    /// What likings come from, in the order of `bonds::Tie`. Tests turn one off to see what it does.
    pub ties: [bool; 4],
    /// What the god did lately and what everybody made of it, oldest first.
    pub signs: Vec<Sign>,
    pub carvings: Vec<Carving>,
    pub gifts: Vec<Gift>,
    pub omen: omens::Omen,
    /// Whether anybody ever lived across the sea.
    pub crossed: bool,
    /// What they call things that have no word, and how well that is understood.
    pub named: names::Named,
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
            speech: Speech::default(),
            stores: stores::Stores::default(),
            heaps: heaps::Heaps::default(),
            between: strangers::Between::default(),
            superstitious: true,
            rites: true,
            creeds: true,
            reads: true,
            tells: true,
            truths: vec![],
            cairns: vec![],
            listens: true,
            mingles: true,
            shuffled: false,
            ties: [true; 4],
            signs: vec![],
            carvings: vec![],
            gifts: vec![],
            omen: omens::Omen::default(),
            crossed: false,
            named: names::Named::default(),
            luck: Chance::new(seed, "people", 0),
        };
        people.settle(0, land);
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
    fn onlookers(&self, i: usize, land: &Land) -> Vec<u32> {
        let (here, tribe) = (self.bodies[i].at, self.bodies[i].tribe);
        // In the dark they see little, unless a fire lights it up.
        let lit = land
            .light()
            .max(land.fires.nearest(here[0], here[1]).map_or(0.0, |(f, away)| (f.power * 3.0 - away * 0.5).clamp(0.0, 1.0)));
        let sees = SEES * (0.3 + 0.7 * lit);
        let mut near: Vec<(f32, u32)> = self
            .bodies
            .iter()
            .enumerate()
            .filter(|(j, b)| *j != i && b.tribe == tribe)
            .map(|(_, b)| (body::far(b.at, here), b))
            .filter(|(far, _)| *far < sees)
            // Friends look on from further back, and those who can't stand them look away.
            .map(|(far, b)| (far, b.id, b.likes(self.bodies[i].id)))
            .filter(|n| n.2 > bonds::SHUNS)
            .map(|(far, id, likes)| (far * (1.0 - 0.5 * likes), id))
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
        // They stand and look up, unless they swim for their life.
        if (self.gazes(step) || self.stares(i, step)) && !self.bodies[i].swims {
            return;
        }
        match std::mem::replace(&mut self.bodies[i].goal, Goal::Think) {
            Goal::Think if self.meets(i, step, land) || self.sets_out(i, step, land) || self.finds(i) || self.visits(i, step, land) || self.answers(i, step, land) || self.begs(i, step, land) => {}
            Goal::Trip { errand, since } => self.goes(i, step, errand, since, land),
            rite @ Goal::Rite { .. } => self.perform(i, step, rite, land),
            Goal::Think => self.think(i, step, land),
            Goal::Adrift { thing, since, lost } => self.drifts(i, step, (thing, since, lost), land, SECONDS),
            Goal::Flee { cell, until } => {
                if step < until && self.bodies[i].run(ground::middle(cell), land, SECONDS) {
                    self.bodies[i].goal = Goal::Flee { cell, until };
                }
            }
            Goal::Walk { cell, tries, then } => {
                let stuck = !self.bodies[i].walk(ground::middle(cell), land, SECONDS);
                let b = &self.bodies[i];
                land.marks.tread(&mut land.island, b.at);
                if let Some(f) = land.fires.held(b.id) {
                    [f.x, f.z] = b.at;
                }
                self.bodies[i].goal = if stuck && tries < 3 {
                    match self.ground.pick(land, &self.tribes[self.bodies[i].tribe as usize], self.bodies[i].at, then.seeks(), &mut self.luck) {
                        Some(cell) => Goal::Walk { cell, tries: tries + 1, then },
                        None => Goal::Think,
                    }
                } else if stuck {
                    // Whatever they try, the sea lies between. Then they swim for it, rather than stand there until they die. But nobody
                    // swims out to where no shore is near.
                    if land.reaches(ground::cell(self.bodies[i].at), cell) {
                        self.bodies[i].swims = true;
                        Goal::Walk { cell, tries, then }
                    } else {
                        Goal::Think
                    }
                } else if self.bodies[i].there(ground::middle(cell)) {
                    let seconds = self.arrive(i, step, then.doing());
                    Goal::Do {
                        cell,
                        until: step + (seconds * STEPS_PER_SECOND as f32) as u64,
                        then,
                    }
                } else {
                    Goal::Walk { cell, tries, then }
                };
            }
            Goal::Look { cell, plan } => {
                if self.bodies[i].there(ground::middle(cell)) {
                    self.set_out(i, step, Busy::Try(plan), land);
                } else if self.bodies[i].walk(ground::middle(cell), land, SECONDS) {
                    self.bodies[i].goal = Goal::Look { cell, plan };
                }
            }
            Goal::Visit { cell, until } => {
                // They look whom they meet there.
                let near = body::far(self.bodies[i].at, ground::middle(cell)) < strangers::ARRIVES;
                if step < until && !near && self.bodies[i].wants[0] < 0.75 && self.bodies[i].walk(ground::middle(cell), land, SECONDS) {
                    land.marks.tread(&mut land.island, self.bodies[i].at);
                    self.bodies[i].goal = Goal::Visit { cell, until };
                }
            }
            Goal::Do { until, cell, then } if step < until => self.bodies[i].goal = Goal::Do { until, cell, then },
            Goal::Do { cell, then, .. } => self.finish(i, step, cell, then, land),
        }
    }

    fn home(&self, i: usize) -> [f32; 2] {
        self.tribes[self.bodies[i].tribe as usize].home
    }

    /// Decide what to do next and where to go for it.
    fn think(&mut self, i: usize, step: u64, land: &Land) {
        self.weigh_beliefs(i, step, land);
        let known = self.minds.person(self.bodies[i].id).map(|p| &p.known);
        let urge = self.bodies[i].urge(known);
        let kept = urge.filter(|n| *n == 1).and_then(|_| self.stores.near(self.home(i)).or_else(|| self.left_behind(i)));
        let then = match urge {
            Some(need) => {
                // Whoever starves reaches for what they know works here, and only without that for bare hands.
                let (home, raw) = (self.home(i), Busy::Urge(need).seeks());
                let hands = body::BARE[need as usize] * self.ground.around(land, home, raw);
                // What is put by is worth the walk if nothing fresh gives more.
                let bare = hands.max(kept.map_or(0.0, |k| k.1));
                let place = |doing| {
                    if doing == BURNS {
                        1.0
                    } else if doing == stores::PUTS {
                        0.0 // That feeds nobody now.
                    } else {
                        self.ground.around(land, home, doing)
                    }
                };
                match self.minds.rely(self.bodies[i].id, need as usize, bare, place) {
                    Some(plan) => Busy::Try(Box::new(plan)),
                    None => {
                        if let Some((cell, _)) = kept.filter(|k| k.1 > hands) {
                            self.quiet(i);
                            self.bodies[i].goal = Goal::Walk {
                                cell,
                                tries: 0,
                                then: Busy::Urge(need),
                            };
                            return;
                        }
                        Busy::Urge(need)
                    }
                }
            }
            None => {
                let hands = Hands {
                    bodies: &mut self.bodies,
                    tribes: &self.tribes,
                    gives: 0.0,
                    stands: false,
                    skill: 0.0,
                };
                let id = hands.bodies[i].id;
                match self.minds.plan(id, &hands) {
                    Some(plan) => Busy::Try(Box::new(plan)),
                    None => return,
                }
            }
        };
        self.set_out(i, step, then, land);
    }

    /// Find a place for what they want to do, and go there.
    fn set_out(&mut self, i: usize, step: u64, then: Busy, land: &Land) {
        let (tribe, at) = (&self.tribes[self.bodies[i].tribe as usize], self.bodies[i].at);
        // Where nothing fits they try it where they stand, and learn that it does nothing there.
        // Under a roof there is room for so many. Whoever finds it full lies down elsewhere, or builds.
        let heads = |b: &Body, c: usize| matches!(b.goal, Goal::Walk { cell, .. } | Goal::Do { cell, .. } if cell == c);
        let fits = |s: &&Standing| {
            let here = ground::cell(s.at);
            s.doing != 1 || (self.bodies.iter().enumerate().filter(|(o, b)| *o != i && heads(b, here)).count() as f32) < s.long * FITS
        };
        let own = match then.doing() {
            BURNS => Some(flame::seek(land, tribe.home, at)),
            doing => {
                // What stands there already is used where it stands.
                let stands = match &then {
                    Busy::Try(plan) => {
                        // Unless that spot is picked bare.
                        let bears = |s: &&Standing| self.ground.gives(land, ground::cell(s.at), doing) > BEARS;
                        land.marks.same(&plan.thing, doing, tribe.home, ground::RANGE).filter(bears).filter(fits)
                    }
                    Busy::Urge(need) => land.marks.best(*need as usize, tribe.home, ground::RANGE, fits).filter(|s| {
                        let left = self.ground.gives(land, ground::cell(s.at), s.doing as usize);
                        s.gives(*need as usize) * left > body::BARE[*need as usize]
                    }),
                };
                stands.map(|s| ground::cell(s.at)).or_else(|| self.ground.pick(land, tribe, at, then.seeks(), &mut self.luck))
            }
        };
        let told = if matches!(then, Busy::Urge(_)) { self.told(i, step, then.doing()) } else { None };
        let gives = |c: &usize| self.ground.gives(land, *c, then.seeks());
        let found = own.filter(|c| told.is_none() || gives(c) > 0.5);
        let cell = found.or(told).or(own).unwrap_or(ground::cell(at));
        // They call for what is known to work, not for every experiment, and when a strong need found a good place.
        self.quiet(i);
        let calls = match &then {
            Busy::Try(plan) => !plan.changed(),
            Busy::Urge(_) => self.ground.gives(land, cell, then.seeks()) > 0.5,
        };
        if calls {
            self.call(i, step, then.doing(), cell);
        }
        self.bodies[i].goal = Goal::Walk { cell, tries: 0, then };
    }

    /// The moment something is done: the land gives, the body feels it, the mind learns and others see.
    fn finish(&mut self, i: usize, step: u64, cell: usize, then: Busy, land: &mut Land) {
        let doing = then.doing();
        if let Busy::Urge(need) = then {
            (self.bodies[i].called, self.bodies[i].with) = (None, None);
            if need == 1 && self.eat_kept(i, step, cell) {
                return;
            }
        }
        let hungry = self.bodies[i].wants[1];
        let gives = match &then {
            Busy::Try(plan) if doing == BURNS => match self.set_alight(i, step, &plan.thing, land) {
                flame::Lit::Here(gives) => gives,
                flame::Lit::Carry(home) => {
                    self.bodies[i].goal = Goal::Walk { cell: home, tries: 0, then };
                    return;
                }
            },
            _ => self.ground.gives(land, cell, then.seeks()),
        };
        let took = match then {
            Busy::Urge(need) => {
                // Bare hands, or something that stands here and does better.
                let (n, at) = (need as usize, ground::middle(cell));
                let stands = land.marks.best(n, at, 1.0, |_| true).map_or(0.0, |s| s.gives(n) * self.ground.gives(land, cell, s.doing as usize));
                let own = body::BARE[n] * gives;
                land.marks.tally.used += u32::from(stands > own);
                let took = self.bodies[i].bare(need, own.max(stands));
                // Bare hands bring fruit, or roots when none hangs.
                let kind = if need == 1 {
                    heaps::scraps(if self.ground.gives(land, cell, 5) > 0.3 { 5 } else { 4 })
                } else {
                    None
                };
                self.throw_away(i, land, cell, kind, took);
                took
            }
            Busy::Try(plan) => {
                let (id, onlookers) = (self.bodies[i].id, self.onlookers(i, land));
                let (thing, senses) = (plan.thing.clone(), plan.senses.clone());
                let expected = plan.from.clone().filter(|_| !plan.changed());
                let best = self.minds.person(id).map_or(0.0, |p| p.best(doing));
                let stands = land.marks.same(&thing, doing, ground::middle(cell), 1.0).is_some();
                land.marks.tally.used += u32::from(stands);
                let skill = self.minds.person(id).map_or(0.0, |p| p.skill[doing]);
                let mut hands = Hands {
                    bodies: &mut self.bodies,
                    tribes: &self.tribes,
                    gives,
                    stands,
                    skill,
                };
                let Some(tried) = self.minds.carry_out(step, id, *plan, &onlookers, &mut hands) else { return };
                if !tried.changed {
                    let good = self.used_gift(i, step, doing, tried.work, tried.gave, best);
                    self.speaks_of_gift(i, step, doing, tried.work, good, &onlookers);
                }
                let food = nature::got(tried.gave, skill)[1] + self.helped(i, tried.doing, tried.gave);
                self.tribes[self.bodies[i].tribe as usize].spent[tried.doing] += 1.0;
                self.tribes[self.bodies[i].tribe as usize].fare.gave[tried.doing] += food.max(0.0);
                if tried.doing == BURNS && gives > 0.5 {
                    Ground::cut(land, self.home(i), ground::FIREWOOD, &mut self.luck);
                }
                if doing == stores::PUTS {
                    self.put_by(i, ground::middle(cell), &tried, &thing, senses);
                }
                let went = expected
                    .filter(|_| doing != stores::PUTS)
                    .map(|k| (tried.gave.iter().sum::<f32>() - k.worth()) / k.worth().abs().max(0.3));
                self.wonder(i, step, tried.doing, went, gives, land);
                self.pinched(i, tried.doing, tried.gave);
                self.talk(i, tried.doing, &onlookers);
                if gives > 0.3 {
                    let tribe = self.bodies[i].tribe as usize;
                    let built = land.marks.leave(ground::middle(cell), &thing, doing, self.tribes[tribe].home, tribe, stands);
                    if built > 0.0 && thing.kinds.iter().any(|k| k.from & WOOD != 0) {
                        Ground::cut(land, self.home(i), ground::TIMBER * built.min(1.0), &mut self.luck);
                    }
                }
                if tried.doing == WEARS {
                    self.bodies[i].dress(&thing, tried.gave[2]);
                }
                self.carried_off(i, step, tried.doing, &thing, land);
                if hunt::strikes(tried.doing) {
                    self.hit(i, step, &thing, tried.doing, land);
                }
                self.throw_away(i, land, cell, heaps::scraps(tried.doing), tried.gave[1]);
                if let Some(who) = tried.shown_by.filter(|_| doing != stores::PUTS) {
                    self.follows(i, who, if tried.gave.iter().sum::<f32>() > 0.3 { heed::SHOWED } else { 0.0 });
                }
                self.remember(i, &tried);
                self.bodies[i].last = Some((tried, thing));
                food
            }
        };
        self.in_hand(i, stores::rest(took, hungry));
        if (2..=7).contains(&doing) {
            self.begrudges(i, cell);
        }
        self.ground.take(cell, doing, took);
        Ground::leave_behind(land, cell, self.home(i), doing, took);
        // The seeds of fruit are in them until tomorrow.
        if took > 0.0 && (doing == 5 || doing == ground::RAW && self.ground.gives(land, cell, 5) > 0.1) {
            self.bodies[i].seeds = 1.0;
        }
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

/// Where a deed happened, in metres.
fn metres(at: &crate::deed::Spot) -> [f32; 2] {
    [at[0], at[2]].map(|v| v as f32 / 1000.0)
}

impl Part for People {
    fn every(&self) -> u64 {
        TURN
    }

    fn deed(&mut self, deed: &Deed, shared: &mut Shared) {
        let step = shared.step;
        match deed {
            Deed::Praise { who, much } if self.sways(step, *who, (*much).clamp(-1000, 1000) as f32 / 1000.0) => {}
            Deed::Praise { who, much } => {
                if *much > 0 {
                    self.praised(step, *who);
                }
                self.minds.praise(step, *who, (*much).clamp(-1000, 1000) as f32 / 1000.0);
                self.through(*who, (*much).clamp(-1000, 1000) as f32 / 1000.0);
                if let Some(at) = self.body(*who).map(|b| b.at) {
                    self.sign(step, if *much > 0 { Act::Praised } else { Act::Scolded }, at, Some(*who));
                }
            }
            Deed::HoldPerson { who } => self.hold(step, *who, shared.land),
            Deed::Heal { who } => self.heal(step, *who),
            Deed::Carve { stone, who } => self.carve(step, *stone, *who, shared.land),
            // What these do to the land is in `weather/acts.rs`; here is only what people make of them.
            Deed::Rain { at } => self.sign(step, Act::Rained, metres(at), None),
            Deed::Bolt { at } => self.sign(step, Act::Struck, metres(at), None),
            Deed::Grow { at } => {
                self.ground.bless(metres(at));
                self.sign(step, Act::Grown, metres(at), None)
            }
            Deed::Mould { at, .. } | Deed::Lead { at } => {
                let act = if matches!(deed, Deed::Lead { .. }) { Act::Rained } else { Act::Moulded };
                // One long pull is one act to whoever watches.
                let still = |s: &signs::Sign| s.act == act && step < s.step + 15 * STEPS_PER_SECOND;
                if !self.signs.iter().any(still) {
                    self.sign(step, act, metres(at), None);
                }
            }
            Deed::Star { at } if shared.land.island.fell == Some(shared.land.island.day) => self.sign(step, Act::Starred, metres(at), None),
            Deed::Give { at, cells } => self.give(step, metres(at), cells, shared.land),
            Deed::Dream { who, doing, cells } => self.dream(step, *who, *doing as usize, cells),
            Deed::Forget { tribe, doing } => self.unlearn(*tribe, *doing as usize),
            Deed::Wake => self.wake(step, shared.land),
            Deed::Darken => self.darken(step, shared.land),
            Deed::Word { x, z, sound } => self.carve_word([*x, *z].map(|v| v as f32 / 1000.0), *sound),
            _ => {}
        }
    }

    fn turn(&mut self, shared: &mut Shared) {
        let (step, land) = (shared.step, &mut *shared.land);
        if self.ground.day != land.island.day {
            self.ground.new_day(land);
            self.cut_off(step, land);
            self.move_on(step, land);
            self.drift_apart(step, land);
            self.tell_stories(step, land);
            self.customs(step);
            self.ponder(step);
            self.reckon(step);
            self.tell_of_you(step);
            self.speak_of_things(step);
            self.tell_of_strangers(step);
            self.weigh_stars();
            self.borrows(step);
            self.listen(step);
            self.look_around(land);
            self.spoil(step, land);
            self.heaps.rot(land);
            self.bodies.iter_mut().for_each(Body::fray);
            self.day_of_meals();
            for (t, tribe) in self.tribes.iter_mut().enumerate() {
                tribe.fade();
                let many = self.bodies.iter().filter(|b| b.tribe as usize == t).count();
                Ground::tread(land, tribe.home, many);
                Ground::heap_up(land, tribe.home, many);
            }
        }
        self.make_of_it(step);
        if step % omens::EARNS == 0 {
            self.earns(step);
        }
        self.fall_asleep(step);
        // Animals keep away from people, whatever people have in mind.
        self.harm(step, land);
        land.beasts.frights = self.seen();
        self.mind_fires(step, land);
        if step.is_multiple_of(STEPS_PER_SECOND) {
            self.watch_god(step);
            self.look_out(step, land);
            self.sow(land);
            self.remarks(step, land);
        }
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
        self.speech.digest(digest);
        self.stores.digest(digest);
        self.heaps.digest(digest);
        self.digest_signs(digest);
        self.digest_gifts(digest);
        self.digest_strangers(digest);
        self.bodies.iter().for_each(|b| b.digest_heed(digest));
        for (work, doing) in self.tribes.iter().flat_map(|t| &t.legacy) {
            digest.number(u64::from(*work) << 8 | u64::from(*doing));
        }
        self.digest_omen(digest);
        self.digest_creeds(digest);
        self.digest_legends(digest);
        self.digest_names(digest);
        digest.number(self.tales.len() as u64);
        digest.number(u64::from(self.crossed));
        digest.number(self.luck.clone().draw());
    }
}
