//! Animals. They get hungry, eat, run, tire, breed, age and die, one by one.
//!
//! No herd size, hunt or famine is written down. Leaves feed grazers and grazers thin the leaves; hunters feed on whom they catch.
//! - `kind.rs`: the kinds, as plain numbers.
//! - `live.rs`: what one animal does in a moment, and what a day does to it.
//! - `remains.rs`: the dead, as real matter.
//!
//! The one thing from outside: now and then a pair swims over from another land, so no kind stays away for ever.
//! Known shortcuts: no males and females, no illness, and everyone is awake all day.

pub mod kind;
mod live;
pub mod remains;

pub use kind::{Kind, KINDS};
pub use remains::Remains;

use crate::{
    chance::Chance,
    digest::Digest,
    land::{Land, GAP, SIDE},
    matter::Ways,
    part::{Part, Shared},
    weather::{Island, DAY_STEPS},
};
use serde::{Deserialize, Serialize};

/// Steps between two moments of the animals: two seconds.
pub const MOMENT: u64 = 2 * crate::STEPS_PER_SECOND;
const MOMENTS: f32 = (DAY_STEPS / MOMENT) as f32;
/// The land never holds more than this, whatever they eat.
pub const MOST: usize = 240;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Beast {
    pub id: u32,
    pub kind: u8,
    pub x: f32,
    pub z: f32,
    /// The way it faces, in radians.
    pub way: f32,
    /// Days.
    pub age: f32,
    /// Kilograms without fat, and the fat it lives on when there is nothing to eat.
    pub kg: f32,
    pub fat: f32,
    /// 1 rested, 0 out of breath.
    pub breath: f32,
    /// How much it fears people, 0 to 1. It learns that from hunts nearby and forgets it slowly; young ones learn it from their parent.
    pub wary: f32,
    /// Its age when it last had young.
    bred: f32,
}

/// How much an animal fears people it has never met.
const STRANGE: f32 = 0.3;
/// Metres within which others see or hear a hunt, and how much warier a blow and a death make them.
const HEARS: f32 = 16.0;
const STRUCK: f32 = 0.03;
const KILLED: f32 = 0.25;

/// How animals came to their end, counted for whoever wants to know. The animals never read it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Tally {
    pub born: u32,
    pub came: u32,
    pub starved: u32,
    pub aged: u32,
    pub caught: u32,
    pub burnt: u32,
    pub struck: u32,
    /// Brought down by people.
    pub hunted: u32,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Beasts {
    chance: Chance,
    pub all: Vec<Beast>,
    pub remains: Vec<Remains>,
    /// Places that frighten grazers and hunters alike in the coming moment. People write theirs here.
    /// The third number is how much of its sight an animal needs to notice them, 1 for somebody who does not hide.
    pub frights: Vec<[f32; 3]>,
    /// Where small fires burn. They keep animals away too.
    pub fires: Vec<[f32; 2]>,
    /// Those who hang from the god's hand or fly through the air. They can do nothing for now.
    pub held: Vec<u32>,
    pub tally: Tally,
    next: u32,
    #[serde(skip, default = "Ways::earth")]
    ways: Ways,
}

/// The cell of the island at a spot in metres.
pub fn cell(x: f32, z: f32) -> usize {
    let k = |v: f32| ((v + Land::reach()) / GAP + 0.5).clamp(0.0, (SIDE - 1) as f32) as usize;
    k(z) * SIDE + k(x)
}
fn spot(i: usize) -> (f32, f32) {
    ((i % SIDE) as f32 * GAP - Land::reach(), (i / SIDE) as f32 * GAP - Land::reach())
}

impl Beasts {
    pub fn new(seed: u64, island: &Island) -> Self {
        let mut all = Self {
            chance: Chance::new(seed, "beasts", 0),
            all: vec![],
            remains: vec![],
            frights: vec![],
            fires: vec![],
            held: vec![],
            tally: Tally::default(),
            next: 0,
            ways: Ways::earth(),
        };
        for (k, kind) in KINDS.iter().enumerate() {
            // Herds start out here and there, loners apart.
            let mut home = all.somewhere(island);
            for n in 0..(kind.start as f32 * island.nature.animals[k]).round() as usize {
                if all.chance.unit() > kind.herd || n % (kind.company + 1) == 0 {
                    home = all.somewhere(island);
                }
                let age = all.chance.between(0.3, 0.6) * kind.old;
                all.put(k, home, age);
            }
        }
        all
    }

    /// A dry spot with something green, if a few looks find one.
    fn somewhere(&mut self, island: &Island) -> usize {
        let mut at = 0;
        for _ in 0..30 {
            at = island.order.get(self.chance.below(island.order.len().max(1))).map_or(0, |i| *i as usize);
            if live::walkable(island, at) && island.plant[at] > 0.15 {
                break;
            }
        }
        at
    }

    /// A grown one of this kind at a cell.
    pub fn put(&mut self, kind: usize, at: usize, age: f32) {
        if self.all.len() >= MOST {
            return;
        }
        let (kg, (x, z)) = (KINDS[kind].kg, spot(at));
        let c = &mut self.chance;
        self.next += 1;
        self.all.push(Beast {
            id: self.next,
            kind: kind as u8,
            x: x + c.between(-0.9, 0.9),
            z: z + c.between(-0.9, 0.9),
            way: c.unit() * 6.3,
            age,
            kg,
            fat: kind::stores(kg) * 0.6,
            breath: 1.0,
            wary: STRANGE,
            bred: age,
        });
    }

    pub fn count(&self, kind: usize) -> usize {
        self.all.iter().filter(|b| b.kind as usize == kind).count()
    }

    /// Whatever hits these spots within `wide` metres kills what stands there. Returns how many it hit.
    pub fn strike(&mut self, x: f32, z: f32, wide: f32) -> u32 {
        let hit = |b: &Beast| (b.x - x) * (b.x - x) + (b.z - z) * (b.z - z) < wide * wide;
        let dead: Vec<usize> = (0..self.all.len()).rev().filter(|i| hit(&self.all[*i])).collect();
        dead.iter().for_each(|i| self.die(*i));
        self.tally.struck += dead.len() as u32;
        dead.len() as u32
    }

    /// A fall or a throw was the end of this one.
    pub fn kill(&mut self, id: u32) {
        if let Some(i) = self.all.iter().position(|b| b.id == id) {
            self.die(i);
            self.tally.struck += 1;
        }
    }

    /// People struck at an animal here, and whoever was near knows it now.
    pub fn alarm(&mut self, x: f32, z: f32, killed: bool) {
        let near = |b: &&mut Beast| (b.x - x) * (b.x - x) + (b.z - z) * (b.z - z) < HEARS * HEARS;
        let more = if killed { KILLED } else { STRUCK };
        self.all.iter_mut().filter(near).for_each(|b| b.wary = (b.wary + more).min(1.0));
    }

    /// People brought this one down.
    pub fn hunted(&mut self, id: u32) {
        if let Some(i) = self.all.iter().position(|b| b.id == id) {
            let (x, z) = (self.all[i].x, self.all[i].z);
            self.die(i);
            self.alarm(x, z, true);
            self.tally.hunted += 1;
        }
    }

    /// It leaves its body where it stood.
    fn die(&mut self, i: usize) {
        let b = self.all.remove(i);
        self.remains.push(Remains::new(b.kind, b.x, b.z, b.kg, b.fat));
    }

    pub fn digest(&self, d: &mut Digest) {
        d.number(self.chance.clone().draw());
        for b in &self.all {
            d.number(u64::from(b.id) << 8 | u64::from(b.kind));
            [b.x, b.z, b.way, b.age, b.kg, b.fat, b.breath, b.bred, b.wary].iter().for_each(|v| d.real(*v));
        }
        for r in &self.remains {
            [r.x, r.z].iter().for_each(|v| d.real(*v));
            r.of.iter().for_each(|t| d.number(t.mass().to_bits()));
        }
        self.frights.iter().flatten().for_each(|v| d.real(*v));
    }
}

/// Lets the animals live. They are in `Shared`, with the land, because people and stones will meet them.
pub struct Wild;

impl Part for Wild {
    fn every(&self) -> u64 {
        MOMENT
    }
    fn turn(&mut self, shared: &mut Shared) {
        let Land { island, beasts, fires, .. } = shared.land;
        beasts.fires = fires.all.iter().map(|f| [f.x, f.z]).collect();
        beasts.moment(island);
        if shared.step.is_multiple_of(DAY_STEPS) {
            beasts.day(island);
        }
    }
    fn digest(&self, _: &mut Digest) {}
}
