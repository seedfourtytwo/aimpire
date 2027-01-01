//! What becomes of food that is put by in, on or under a thing.
//!
//! A stand-in until the laws of matter say it: shade and a tight roof keep rain and warmth off, a floor keeps the damp of the ground away.

use super::thing::{spot, Thing, S};

/// The share of the food that goes bad in a day. `heat` in degrees, `rain` is how hard it falls and `ground` how wet the soil is, 0 to 1.
pub fn spoils(thing: &Thing, heat: f32, rain: f32, ground: f32) -> f32 {
    let o = thing.stand(0.0);
    let tight = |x: usize, y: usize| o.full(spot(x, y)) && !o.leaks(spot(x, y));
    // Columns with something tight high up keep rain off; something tight at the bottom keeps the ground off.
    let share = |ys: std::ops::Range<usize>| (0..S).filter(|x| ys.clone().any(|y| tight(*x, y))).count() as f32 / S as f32;
    let (roof, floor) = (share(2..S), share(0..1));
    let damp = (rain * (1.0 - 1.4 * roof).max(0.1) + ground * (1.0 - 1.4 * floor).max(0.1)).min(1.0);
    let warm = ((heat + 2.0) / 20.0).clamp(0.05, 1.0);
    (0.01 + 0.45 * damp * warm + 0.05 * (1.0 - roof)).min(1.0)
}

/// How much food it keeps, in the same measure as food in `doings`. A heap on bare ground is soon lost.
pub fn holds(thing: &Thing) -> f32 {
    1.0 + thing.stand(0.0).cells() as f32 * 1.5
}
