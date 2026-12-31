//! What pushing and breaking need to know about one stuff.

use crate::{
    craft::Kind,
    matter::{feel, Ways},
};

/// Everything is about ten times weaker and springier than a solid bar of it on Earth, as if it were thin,
/// so that hands can bend and break things and an eye can see it happen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stuff {
    /// Kilograms in one cell.
    pub mass: f64,
    /// Newtons per square metre before a joint gives.
    pub strong: f64,
    /// Newtons per metre of a joint across a whole side.
    pub stiff: f64,
    /// How far it stays bent instead of breaking; 0 for what only springs back or snaps.
    pub gives: f64,
    /// Newtons per square metre that leave a dent.
    pub dent: f64,
    /// How much a dent weakens it.
    pub frail: f64,
    /// Newtons per square metre it holds on to another piece with.
    pub grip: f64,
}

impl Stuff {
    /// `side` is the width of a cell in metres.
    pub fn new(kind: &Kind, side: f64, ways: &Ways) -> Self {
        let f = feel(&kind.lump, ways);
        let (pull, hard) = (f64::from(kind.pull), f64::from(kind.hard));
        let strong = pull * pull * 6e4;
        // How far it stretches before it gives, as a share of its length.
        let far = 0.008 + 0.09 * f.bend;
        let mass = f64::from(kind.weight) * 1000.0 * side * side * side;
        Self {
            mass,
            strong,
            // Nothing may swing faster than the small steps of time can follow.
            stiff: (mass * 0.18 / (step(side) * step(side))).min(strong * side * 0.5 / far),
            gives: if f.shape > 0.15 { f.shape } else { 0.0 },
            dent: hard * hard * 6e5 + 5e4,
            frail: (1.1 - f.tough * 1.3).clamp(0.05, 1.0),
            grip: f64::from(kind.grip) * f64::from(kind.grip) / 16.0 * 4e5,
        }
    }
}

/// Seconds in one small step: a knock runs through big cells more slowly, so they need fewer steps.
pub fn step(side: f64) -> f64 {
    side / 300.0
}
