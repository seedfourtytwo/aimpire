//! The world's side of the minds' door: real matter from the ground they live on, and a body that feels what it does.

use super::{Body, Tribe};
use crate::{
    chance::Chance,
    craft::{change, doings::DOINGS, haul, looks, outcome, sense, tool, Thing},
    minds::{
        body::{self, NEEDS},
        nature::got,
    },
};

pub struct Hands<'a> {
    pub bodies: &'a mut [Body],
    pub tribes: &'a [Tribe],
    /// How much the spot gives where somebody is about to do something, 0 to 1.
    pub gives: f32,
    /// Whether the very thing stands there already, so nobody has to haul it.
    pub stands: bool,
    /// How practised whoever does it is, 0 to 1.
    pub skill: f32,
}

impl Hands<'_> {
    fn at(&self, who: u32) -> &Body {
        &self.bodies[self.bodies.binary_search_by_key(&who, |b| b.id).expect("every mind has a body")]
    }
    fn tribe(&self, who: u32) -> &Tribe {
        &self.tribes[self.at(who).tribe as usize]
    }
}

impl body::Body for Hands<'_> {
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
    fn change(&self, thing: &mut Thing, other: Option<&Thing>, who: u32, luck: &mut Chance) -> bool {
        let tribe = self.tribe(who);
        let was = thing.clone();
        change::change(thing, other, &tribe.place, luck);
        // Of what came from elsewhere there is only so much.
        if !tribe.can(thing) {
            *thing = was;
        }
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
    /// They can take over what they see only if everything in it once lay on their own land.
    fn within_reach(&self, who: u32, thing: &Thing) -> bool {
        self.tribe(who).can(thing)
    }
    fn wants(&self, who: u32) -> [f32; NEEDS] {
        self.at(who).wants
    }
    /// What food put by is good for shows when somebody eats it.
    fn waits(&self, doing: usize) -> bool {
        doing == super::stores::PUTS
    }
    fn place(&self) -> f32 {
        self.gives
    }
    fn attempt(&mut self, who: u32, thing: &Thing, doing: usize) -> [f32; NEEDS] {
        let mut gave = outcome(thing, doing, self.gives);
        if self.stands {
            gave[1] += haul(thing);
        }
        let i = self.bodies.binary_search_by_key(&who, |b| b.id).expect("every mind has a body");
        self.bodies[i].feel(got(gave, self.skill));
        gave
    }
}
