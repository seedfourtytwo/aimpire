//! Where stones, people, animals and the god's hand meet. Parts never reach into each other: whoever hits writes a blow here,
//! whoever can be hit reads it.

use crate::digest::Digest;
use serde::{Deserialize, Serialize};

/// Whatever the hand can hold, by its own number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Being {
    Stone(u32),
    Person(u32),
    Beast(u32),
}

/// Something hard or hot hit a spot.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Blow {
    pub at: [f32; 2],
    /// Metres around `at` in which it hurts.
    pub wide: f32,
    /// The share of a healthy body's strength that it takes. From 1 on it kills.
    pub force: f32,
    /// Metres a second it was moving, so whoever is hit is thrown that way.
    pub speed: [f32; 3],
    /// True if the god's hand was behind it.
    pub god: bool,
}

/// Somebody off their feet: held by the hand, thrown, falling or knocked over. `things.rs` moves them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Flung {
    pub who: Being,
    /// The middle of the body in metres, and how it is turned.
    pub at: [f32; 3],
    pub turn: [f32; 4],
    pub speed: [f32; 3],
    /// Half the length of the body in metres.
    pub half: f32,
    pub held: bool,
    /// The god took hold of them at some time in this flight.
    pub god: bool,
    /// Harm from hitting things, not yet felt. Counted like a blow's force.
    pub hurt: f32,
    /// Steps it has lain still.
    pub still: u16,
}

impl Flung {
    pub fn new(who: Being, at: [f32; 3], half: f32) -> Self {
        Self {
            who,
            at,
            turn: [0.0, 0.0, 0.0, 1.0],
            speed: [0.0; 3],
            half,
            held: false,
            god: false,
            hurt: 0.0,
            still: 0,
        }
    }
    /// Lying long enough to get up, or never thrown at all.
    pub fn landed(&self) -> bool {
        !self.held && self.still > 24
    }
}

/// A stone the god carved, so whoever stands near can read it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Carved {
    pub stone: u32,
    pub at: [f32; 2],
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Meetings {
    pub blows: Vec<Blow>,
    pub flung: Vec<Flung>,
    pub carved: Vec<Carved>,
}

impl Meetings {
    pub fn flung(&self, who: Being) -> Option<&Flung> {
        self.flung.iter().find(|f| f.who == who)
    }
    /// Off they go. If they were in the air already, they stay as they are and only the hand changes.
    pub fn fling(&mut self, new: Flung) {
        match self.flung.iter_mut().find(|f| f.who == new.who) {
            Some(f) => (f.held, f.god) = (new.held, f.god || new.god),
            None => self.flung.push(new),
        }
    }
    /// They are on their feet again, or gone.
    pub fn end(&mut self, who: Being) {
        self.flung.retain(|f| f.who != who);
    }

    pub fn digest(&self, d: &mut Digest) {
        for b in &self.blows {
            b.at.iter().chain([&b.wide, &b.force]).chain(&b.speed).for_each(|v| d.real(*v));
        }
        for f in &self.flung {
            f.at.iter().chain(&f.turn).chain(&f.speed).chain([&f.hurt]).for_each(|v| d.real(*v));
            d.number(u64::from(f.still) << 2 | u64::from(f.held) << 1 | u64::from(f.god));
        }
        self.carved.iter().for_each(|c| d.number(u64::from(c.stone)));
    }
}
