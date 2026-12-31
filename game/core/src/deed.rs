//! Everything a god can do, as small messages. This list is the only door into the world.
//!
//! Positions are whole millimetres, so a message means the same on every device.
//! Add new deeds at the end: a save stores their place in this list.

use serde::{Deserialize, Serialize};

pub type Spot = [i32; 3];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Deed {
    /// Take hold of a thing.
    Lift { thing: u32 },
    /// Move the hand. What it holds is pulled along and can swing, drag and knock into things.
    Carry { to: Spot },
    /// Let go. The thing keeps the speed it had, so letting go while moving is throwing.
    Drop,
    /// Let a new stone fall from the sky.
    Stone { at: Spot },
    /// Praise somebody for what they did last, or scold them if it is below zero. In thousandths, from -1000 to 1000.
    Praise { who: u32, much: i32 },
    /// Carve a sound into the land, for whoever comes by. `x` and `z` in millimetres.
    Word { x: i32, z: i32, sound: u16 },
}

/// A deed and the step at which it happened.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Done {
    pub step: u64,
    pub deed: Deed,
}
