//! The data: the twelve building blocks and how pairs of them act on each other.

use crate::chance::Chance;
use serde::{Deserialize, Serialize};

pub const COUNT: usize = 12;

/// The place of each block in a lump's list of weights.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[repr(usize)]
pub enum Block {
    Rock,
    Clay,
    Lime,
    Salt,
    Red,
    Pale,
    Grey,
    Ember,
    Slick,
    Life,
    Water,
    Breath,
}

/// Tonnes per cubic metre, hardness 0 to 10 when solid, and melting heat in degrees Celsius when pure.
pub struct About {
    pub dens: f64,
    pub hard: f64,
    pub melt: f64,
}

const fn about(dens: f64, hard: f64, melt: f64) -> About {
    About { dens, hard, melt }
}

/// In the order of [`Block`].
pub const ABOUT: [About; COUNT] = [
    about(2.65, 7.0, 1700.0), // Rock: hard and brittle, breaks to an edge
    about(2.6, 6.0, 1600.0),  // Clay: takes a shape when wet, fire makes it permanent
    about(2.9, 3.4, 2500.0),  // Lime: burn it, wet it, and it sets like stone
    about(2.2, 2.2, 850.0),   // Salt: dissolves, stops rot, helps earths melt
    about(8.9, 3.0, 1085.0),  // Red metal: soft, easiest to win
    about(7.3, 1.5, 232.0),   // Pale metal: melts over a small fire, hardens red
    about(7.9, 4.5, 1538.0),  // Grey metal: strong, needs a fierce fire, rusts
    about(1.6, 1.5, 3500.0),  // Ember: burns, and pulls breath out of ore
    about(0.92, 0.5, 45.0),   // Slick: fat, wax and resin
    about(1.3, 1.0, 3500.0),  // Life: feeds people, rots
    about(1.0, 0.5, 0.0),     // Water, locked inside. Free water is kept apart
    about(3.0, 4.0, 1500.0),  // Breath: the part of air that feeds fire and makes rust
];

/// An earth, and how easily its grains grip each other in heat (share of the melting heat).
pub const EARTHS: [(Block, f64); 4] = [(Block::Rock, 0.62), (Block::Clay, 0.36), (Block::Lime, 0.62), (Block::Salt, 0.8)];

pub struct Metal {
    pub block: Block,
    /// Kilograms of breath one kilogram holds as ore or rust.
    pub hold: f64,
    /// Degrees at which hot ember takes that breath away.
    pub strip: f64,
    /// How fast damp air rusts it.
    pub damp: f64,
}

/// The metal that clings hardest to breath comes first: when breath is short, it keeps it.
pub const METALS: [Metal; 3] = [
    Metal {
        block: Block::Grey,
        hold: 0.43,
        strip: 1080.0,
        damp: 1.0,
    },
    Metal {
        block: Block::Pale,
        hold: 0.27,
        strip: 900.0,
        damp: 0.03,
    },
    Metal {
        block: Block::Red,
        hold: 0.25,
        strip: 650.0,
        damp: 0.03,
    },
];

/// Two earths together melt lower than apart. `None` stands for any metal bound with breath.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Flux {
    pub a: Block,
    pub b: Option<Block>,
    pub pull: f64,
}

/// Two metals together are harder than either, up to `best`, the share of the second.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Alloy {
    pub a: Block,
    pub b: Block,
    pub best: f64,
    pub lift: f64,
    /// How far the melting heat drops.
    pub drop: f64,
}

/// Ember dissolved in grey metal: best share, hardness it adds, and extra when cooled fast.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Steel {
    pub best: f64,
    pub lift: f64,
    pub quench: f64,
}

/// The ways of one world: how its blocks act on each other.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Ways {
    pub flux: Vec<Flux>,
    pub alloy: Vec<Alloy>,
    pub steel: Steel,
    /// Laws switched off, one bit each in the order of `laws::LAWS`.
    pub off: u32,
}

impl Ways {
    pub fn earth() -> Self {
        use Block::*;
        let flux = [
            (Rock, Some(Salt), 3700.0),
            (Rock, Some(Lime), 2600.0),
            (Clay, Some(Lime), 2800.0),
            (Clay, Some(Salt), 2600.0),
            (Rock, Some(Clay), 300.0),
            (Rock, None, 2200.0),
            (Clay, None, 1600.0),
            (Lime, None, 1500.0),
        ];
        let alloy = [(Red, Pale, 0.13, 3.4, 500.0), (Red, Grey, 0.2, 0.8, 0.0), (Grey, Pale, 0.08, 0.9, 200.0)];
        Self {
            flux: flux.map(|(a, b, pull)| Flux { a, b, pull }).to_vec(),
            alloy: alloy.map(|(a, b, best, lift, drop)| Alloy { a, b, best, lift, drop }).to_vec(),
            steel: Steel { best: 0.009, lift: 2.2, quench: 1.6 },
            off: 0,
        }
    }

    /// A world where the best mix is not the one we know. `strange` 0 is Earth, 1 is as strange as it gets.
    pub fn strange(seed: u64, strange: f64) -> Self {
        let mut chance = Chance::new(seed, "matter", 0);
        let mut wobble = |by: f64| 1.0 + (f64::from(chance.unit()) * 2.0 - 1.0) * by * strange;
        let mut ways = Self::earth();
        ways.flux.iter_mut().for_each(|f| f.pull *= wobble(0.35));
        for a in &mut ways.alloy {
            a.best = (a.best * wobble(0.8)).min(0.45);
            a.lift *= wobble(0.8);
        }
        ways.steel.best *= wobble(0.5);
        ways.steel.lift *= wobble(0.6);
        ways.steel.quench *= wobble(0.6);
        ways
    }
}
