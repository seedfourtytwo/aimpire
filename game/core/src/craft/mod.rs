//! What people can hold, change and use, made of real matter. This is the world's side of the minds' door, [`Body`].
//!
//! - `kind.rs`: one stuff, with what hands and eyes notice of it worked out once.
//! - `thing.rs`: an arrangement of cells, each of some stuff and part of some piece, and plain physical facts about it.
//! - `change.rs`: the ways hands, fire and water can change a thing. Picked by chance; none of them is called an invention.
//! - `doings.rs`: what a body can do with a thing and what it gets from that.
//! - `keep.rs`: how long food lasts that is put in or on a thing.
//! - `kindle.rs`: what of a thing burns, and how hot its pieces get when they are rubbed together.
//! - `tool.rs`: working on one thing with another.
//! - `sense.rs`: what a person sees and feels of a change.

pub mod change;
pub mod doings;
pub mod keep;
pub mod kind;
pub mod kindle;
pub mod sense;
pub mod thing;
pub mod tool;

pub use kind::Kind;
pub use thing::Thing;

use crate::{
    chance::Chance,
    digest::Digest,
    matter::{Lump, Ways},
    minds::body::{Body, NEEDS},
};
use doings::DOINGS;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Where a tribe lives.
#[derive(Clone, Serialize, Deserialize)]
pub struct Place {
    pub ways: Ways,
    /// What lies around to pick up.
    pub around: Vec<Kind>,
    /// Whether a fire burns there to hold something in.
    pub fire: bool,
    /// How much each doing gives here.
    pub gives: [f32; DOINGS],
    /// How fast thirst, hunger and cold grow with every try.
    pub grows: [f32; NEEDS],
}

impl Place {
    pub fn new(ways: Ways, around: &[Lump]) -> Self {
        Self {
            around: around.iter().map(|t| Kind::new(t, &ways)).collect(),
            ways,
            fire: true,
            gives: [1.0; DOINGS],
            grows: [0.06, 0.09, 0.09],
        }
    }
}

/// What it costs in food to haul one cell: a little for everything, more for heavy stuff.
const HAUL: f32 = 0.006;

/// People's hands and bodies in one place.
#[derive(Clone)]
pub struct Bodies {
    pub place: Place,
    wants: BTreeMap<u32, [f32; NEEDS]>,
}

impl Bodies {
    pub fn new(place: Place) -> Self {
        Self { place, wants: BTreeMap::new() }
    }
    /// What this doing would give with this thing, here.
    pub fn outcome(&self, thing: &Thing, doing: usize) -> [f32; NEEDS] {
        outcome(thing, doing, self.place.gives[doing])
    }
}

/// What a doing gives with this thing where the land gives this much, and what hauling the thing costs.
pub fn outcome(thing: &Thing, doing: usize, gives: f32) -> [f32; NEEDS] {
    let mut gave = doings::outcome(thing, doing).map(|v| if v > 0.0 { v * gives } else { v });
    gave[1] -= haul(thing);
    gave
}

/// What it costs in food to bring a thing where it is used.
pub fn haul(thing: &Thing) -> f32 {
    HAUL * (thing.cells() as f32 + thing.weight())
}

/// A number that is the same for things a person could not tell apart.
pub fn looks(thing: &Thing) -> u64 {
    let mut d = Digest::new();
    for i in 0..thing::N {
        d.number(thing.at(i).map_or(0, |k| k.look));
    }
    d.end()
}

impl Body for Bodies {
    type Thing = Thing;
    fn doings(&self) -> usize {
        DOINGS
    }
    fn senses(&self) -> usize {
        sense::SENSES
    }
    fn nothing(&self) -> Thing {
        Thing::default()
    }
    fn change(&self, thing: &mut Thing, other: Option<&Thing>, _who: u32, luck: &mut Chance) -> bool {
        change::change(thing, other, &self.place, luck);
        thing.cells() > 0
    }
    fn shape(&self, thing: &mut Thing, tool: &Thing, luck: &mut Chance) -> bool {
        tool::shape(thing, tool, luck)
    }
    fn sense(&self, from: &Thing, to: &Thing, out: &mut [f32]) {
        sense::sense(from, to, out);
    }
    fn looks(&self, thing: &Thing) -> u64 {
        looks(thing)
    }
    fn wants(&self, who: u32) -> [f32; NEEDS] {
        self.wants.get(&who).copied().unwrap_or([0.5; NEEDS])
    }
    fn attempt(&mut self, who: u32, thing: &Thing, doing: usize) -> [f32; NEEDS] {
        let gave = self.outcome(thing, doing);
        let wants = self.wants.entry(who).or_insert([0.5; NEEDS]);
        for n in 0..NEEDS {
            wants[n] = (wants[n] + self.place.grows[n] - 0.3 * gave[n]).clamp(0.0, 1.0);
        }
        gave
    }
}
