//! What of a thing burns, and how hot it gets when its pieces are rubbed against each other.

use super::thing::{near, Thing, N};
use crate::matter::{hands::mix, Block, Lump};

/// Everything in it that burns, as one pile, in kilograms.
pub fn fuel(o: &Thing) -> Lump {
    let mut pile = Lump::default();
    for (n, k) in o.kinds.iter().enumerate().filter(|(_, k)| k.burns > 0.05) {
        let cells = o.stuff.iter().filter(|s| **s as usize == n + 1).count();
        let part = k.lump.scale(cells as f64 * f64::from(k.weight) / k.lump.mass());
        pile = if pile.mass() > 0.0 { mix(&pile, &part) } else { part };
    }
    pile
}

/// Degrees that a cell between two hands turning as fast as they can gains, for every cell the turned piece is long.
const TWIRL: f32 = 95.0;
/// A longer piece than this only wobbles.
const LONGEST: usize = 5;
/// At how many degrees fluff of fine fibre and solid wood start to glow.
const FLUFF: f32 = 330.0;
const SOLID: f32 = 430.0;

/// How close the warmest spot comes to glowing when the pieces are rubbed: 1 or more and it catches.
/// `dry` is how dry the day is, 0 to 1. Rubbing works where both sides keep the heat in, are dry, and are not slippery.
pub fn rub(o: &Thing, dry: f32) -> f32 {
    let long = |piece: u8| (0..N).filter(|i| o.full(*i) && o.piece[*i] == piece).count().min(LONGEST) as f32;
    // How well heat stays where it is made: wood holds it, stone and metal lead it away, water and grease spoil it.
    let holds = |i: usize| {
        o.at(i).map_or(0.0, |k| {
            let (damp, slick) = (k.lump.wet / k.lump.dry().max(1e-9), k.lump[Block::Slick] / k.lump.dry().max(1e-9));
            let lead = (f64::from(k.weight) - 0.7).max(0.0);
            ((1.0 - 3.0 * (damp - 0.1).max(0.0)) * (1.0 - 2.5 * (slick - 0.08).max(0.0)) * (1.0 - 0.7 * lead)).clamp(0.0, 1.0) as f32
        })
    };
    let mut best = 0.0f32;
    for i in (0..N).filter(|i| o.full(*i)) {
        for j in near(i).filter(|j| *j > i && o.full(*j) && o.piece[*j] != o.piece[i]) {
            let heat = 15.0 + TWIRL * long(o.piece[i]).max(long(o.piece[j])) * holds(i).min(holds(j)) * dry;
            // It catches in whatever burns there. Fine fibre glows sooner.
            let catches = |c: usize| {
                let k = o.at(c).filter(|k| k.burns > 0.25)?;
                Some(if k.lump.weave > 0.85 { FLUFF } else { SOLID })
            };
            let around = near(i).chain(near(j)).filter_map(catches);
            if let Some(at) = around.reduce(f32::min) {
                best = best.max(heat / at);
            }
        }
    }
    best
}
