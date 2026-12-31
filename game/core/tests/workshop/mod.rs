//! A small stand-in world to test minds in, until the real matter sits behind `Body`.
//! A thing is a side view on an 11 by 11 grid: each cell has a material and the piece it belongs to.
//! Ported from `prototypes/open-workshop` (`physics.js`, `body.js` and `edit` in `tribe.js`), so results can be compared.
#![allow(dead_code)]

pub mod grid;
pub mod hands;

use aimpire_core::{
    chance::Chance,
    minds::{
        body::{Body, NEEDS},
        Habits, Minds, Tried,
    },
};
use grid::*;
use std::collections::BTreeMap;

/// Where a tribe lives: which materials lie around, how much each doing gives there, and how fast thirst, hunger and cold grow.
#[derive(Clone)]
pub struct Place {
    pub stuff: &'static [u8],
    pub gives: [f32; 7],
    pub grows: [f32; NEEDS],
}
pub const PLAIN: Place = Place {
    stuff: &[1, 2, 3, 4, 5, 6],
    gives: [1.0; 7],
    grows: [0.06, 0.09, 0.09],
};

/// What each cell hauled costs in food.
const EFFORT: f32 = 0.012;

pub struct Workshop {
    pub place: Place,
    wants: BTreeMap<u32, [f32; NEEDS]>,
}

impl Workshop {
    pub fn new(place: Place) -> Self {
        Self { place, wants: BTreeMap::new() }
    }
    pub fn try_out(&self, thing: &Grid, doing: usize) -> [f32; NEEDS] {
        let mut gave = hands::outcome(thing, doing).map(|v| if v > 0.0 { v * self.place.gives[doing] } else { v });
        gave[1] -= EFFORT * thing.cells() as f32;
        gave
    }
}

impl Body for Workshop {
    type Thing = Grid;
    fn doings(&self) -> usize {
        7
    }
    fn senses(&self) -> usize {
        26
    }
    fn nothing(&self) -> Grid {
        Grid::default()
    }
    fn change(&self, thing: &mut Grid, other: Option<&Grid>, _who: u32, luck: &mut Chance) -> bool {
        hands::change(thing, other, self.place.stuff, luck);
        thing.cells() > 0
    }
    fn sense(&self, from: &Grid, to: &Grid, out: &mut [f32]) {
        hands::sense(from, to, out);
    }
    fn looks(&self, thing: &Grid) -> u64 {
        let mut d = aimpire_core::digest::Digest::new();
        d.bytes(&thing.stuff);
        d.end()
    }
    fn wants(&self, who: u32) -> [f32; NEEDS] {
        self.wants.get(&who).copied().unwrap_or([0.5; NEEDS])
    }
    fn attempt(&mut self, who: u32, thing: &Grid, doing: usize) -> [f32; NEEDS] {
        let gave = self.try_out(thing, doing);
        let wants = self.wants.entry(who).or_insert([0.5; NEEDS]);
        for n in 0..NEEDS {
            wants[n] = (wants[n] + self.place.grows[n] - 0.3 * gave[n]).clamp(0.0, 1.0);
        }
        gave
    }
}

/// Eight people. Each step one of them does something and two others may watch. Every 500 steps somebody dies and a child is born.
pub struct Tribe {
    pub minds: Minds<Grid>,
    pub shop: Workshop,
    pub luck: Chance,
    pub step: u64,
    /// Nobody watches anybody.
    pub alone: bool,
}

impl Tribe {
    pub fn new(seed: u64, habits: Habits) -> Self {
        let shop = Workshop::new(PLAIN);
        let mut minds = Minds::new(seed, habits);
        for _ in 0..8 {
            minds.birth(0, None, &shop);
        }
        Self {
            minds,
            shop,
            luck: Chance::new(seed, "tribe", 0),
            step: 0,
            alone: false,
        }
    }
    fn anybody(&mut self) -> u32 {
        self.minds.people[self.luck.below(self.minds.people.len())].id
    }
    pub fn pass(&mut self) -> Option<Tried> {
        self.step += 1;
        let who = self.anybody();
        let watchers = [self.anybody(), self.anybody()];
        let tried = self.minds.act(self.step, who, if self.alone { &[] } else { &watchers }, &mut self.shop);
        if self.step.is_multiple_of(500) {
            let (old, elder) = (self.anybody(), self.anybody());
            self.minds.birth(self.step, (!self.alone).then_some(elder), &self.shop);
            self.minds.death(old);
        }
        tried
    }
    /// The best anybody has for each doing.
    pub fn best(&self) -> [f32; 7] {
        std::array::from_fn(|d| self.minds.people.iter().map(|p| p.best(d)).fold(0.0, f32::max))
    }
}
