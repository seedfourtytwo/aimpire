//! Kinds of animals, as plain numbers. What they do with each other follows from these; no kind has a rule of its own.
//! To add one, write a line at the end of `KINDS`. Names are for us; people in the world never see them.

use crate::maths::pow;

pub struct Kind {
    pub name: &'static str,
    /// Kilograms when full grown and lean.
    pub kg: f32,
    /// It lives on what it can catch or find dead; otherwise on leaves and grass.
    pub meat: bool,
    /// Metres a second when it runs for its life.
    pub fast: f32,
    /// Metres it can see over open ground.
    pub sight: f32,
    /// How many are born at once, and days until they are grown.
    pub young: u32,
    pub grown: f32,
    /// Days after which age begins to tell.
    pub old: f32,
    /// 0 keeps to itself, 1 stays close to its own kind.
    pub herd: f32,
    /// How many of its kind it likes within `AMONG` metres. With more, the leaves run short and it drifts off.
    pub company: usize,
    /// How readily it turns on whoever strikes it, and how much of a person's strength it takes when it does, both 0 to 1.
    pub fights: (f32, f32),
    /// It has no young while more grown ones of its kind than this live within so many metres.
    pub room: (usize, f32),
    /// How many live on a fresh island.
    pub start: u32,
}

/// Metres within which an animal counts its company.
pub const AMONG: f32 = 10.0;

#[rustfmt::skip]
pub const KINDS: [Kind; 4] = [
    Kind { name: "hare", kg: 3.0, meat: false, fast: 3.4, sight: 9.0, young: 3, grown: 40.0, old: 420.0, herd: 0.1, company: 3, fights: (0.0, 0.0), room: (6, 20.0), start: 30 },
    Kind { name: "deer", kg: 60.0, meat: false, fast: 3.6, sight: 12.0, young: 2, grown: 110.0, old: 1100.0, herd: 0.8, company: 5, fights: (0.1, 0.15), room: (14, 20.0), start: 22 },
    Kind { name: "ox", kg: 300.0, meat: false, fast: 2.4, sight: 10.0, young: 1, grown: 220.0, old: 2200.0, herd: 0.6, company: 3, fights: (0.5, 0.4), room: (8, 25.0), start: 6 },
    Kind { name: "wolf", kg: 30.0, meat: true, fast: 3.8, sight: 14.0, young: 2, grown: 120.0, old: 900.0, herd: 0.5, company: 4, fights: (0.6, 0.25), room: (2, 60.0), start: 4 },
];

/// Kilograms of fat a body of this size burns in a day. Big bodies need more, but less for every kilogram.
pub fn burns(kg: f32) -> f32 {
    0.008 * pow(kg, 0.75)
}
/// Kilograms of fat it can carry.
pub fn stores(kg: f32) -> f32 {
    0.2 * kg
}
