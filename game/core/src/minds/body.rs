//! The only door between minds and the world. Minds know nothing else about matter, land or weather.
//!
//! Whoever builds the world implements [`Body`]. Nothing in here may tell a mind what is a good idea:
//! it lists what is possible, what can be sensed, and what a real try felt like.

use crate::chance::Chance;

/// Water, food and warmth.
pub const NEEDS: usize = 3;

pub trait Body {
    /// Something a person can hold, change or lie under.
    type Thing: Clone;

    /// How many different doings a body has, such as swinging, climbing or lying down. Must stay the same for a whole world.
    fn doings(&self) -> usize;

    /// How many numbers [`Body::sense`] fills in. Must stay the same for a whole world.
    fn senses(&self) -> usize;

    /// Bare hands: what a person starts from when building on nothing.
    fn nothing(&self) -> Self::Thing;

    /// Make one possible change to `thing`, picked by chance. `other` is something else this person has, to join on.
    /// Returns false if the result is nothing at all.
    fn change(&self, thing: &mut Self::Thing, other: Option<&Self::Thing>, who: u32, luck: &mut Chance) -> bool;

    /// Work on `thing` with something else this person has. Returns false if that does nothing to it.
    fn shape(&self, _thing: &mut Self::Thing, _tool: &Self::Thing, _luck: &mut Chance) -> bool {
        false
    }

    /// What a person sees and feels of the change from one thing to another: where, how much, what stuff, what it touches.
    /// Each number should stay roughly between -2 and 2. This is called for every imagined change, so it must be quick.
    fn sense(&self, from: &Self::Thing, to: &Self::Thing, out: &mut [f32]);

    /// A number that is the same for things a person could not tell apart.
    fn looks(&self, thing: &Self::Thing) -> u64;

    /// Could this person get or make such a thing where they live? If not, they may learn from seeing it, but cannot take it over.
    fn within_reach(&self, _who: u32, _thing: &Self::Thing) -> bool {
        true
    }

    /// How badly this person's body wants water, food and warmth right now, from 0 to 1.
    fn wants(&self, who: u32) -> [f32; NEEDS];

    /// How good the spot is where they are about to do it, from 0 to 1, as anybody can see: bare ground gives no roots to the best stick.
    fn place(&self) -> f32 {
        1.0
    }

    /// Whether what comes of a doing shows only later. Then [`super::Minds::proved`] tells them.
    fn waits(&self, _doing: usize) -> bool {
        false
    }

    /// Really do it. Returns how much water, food and warmth it gave. Below zero it cost more than it gave.
    fn attempt(&mut self, who: u32, thing: &Self::Thing, doing: usize) -> [f32; NEEDS];
}
