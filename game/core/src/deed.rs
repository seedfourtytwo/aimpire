//! Everything a god can do, as small messages. This list is the only door into the world.
//!
//! Positions are whole millimetres, so a message means the same on every device.
//! Add new deeds at the end: a save stores their place in this list.

use serde::{Deserialize, Serialize};

pub type Spot = [i32; 3];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Deed {
    /// Take hold of a thing.
    Lift {
        thing: u32,
    },
    /// Move the hand. What it holds is pulled along and can swing, drag and knock into things.
    Carry {
        to: Spot,
    },
    /// Let go. The thing keeps the speed it had, so letting go while moving is throwing.
    Drop,
    /// Let a new stone fall from the sky.
    Stone {
        at: Spot,
    },
    /// Praise somebody for what they did last, or scold them if it is below zero. In thousandths, from -1000 to 1000.
    Praise {
        who: u32,
        much: i32,
    },
    /// Take hold of a person or an animal, by its number. `Carry` and `Drop` work as they do for stones.
    HoldPerson {
        who: u32,
    },
    HoldBeast {
        id: u32,
    },
    /// Make somebody well again.
    Heal {
        who: u32,
    },
    /// Carve what somebody made last into a stone, for everyone who comes by.
    Carve {
        stone: u32,
        who: u32,
    },
    /// A shower around a spot, a stroke of lightning, or plants that spring up. All of them within the laws, in `weather/acts.rs`.
    Rain {
        at: Spot,
    },
    Bolt {
        at: Spot,
    },
    Grow {
        at: Spot,
    },
    /// Carve a sound into the land, for whoever comes by. `x` and `z` in millimetres.
    Word {
        x: i32,
        z: i32,
        sound: u16,
    },
    /// Set down a thing the god shaped: 121 cells row by row from the ground up, 0 for nothing or one more than a stuff's place in `nature::ALL`.
    Give {
        at: Spot,
        cells: Vec<u8>,
    },
    /// Let somebody dream of a shaped thing, for one doing. Their own brain weighs it among their own ideas.
    Dream {
        who: u32,
        doing: u8,
        cells: Vec<u8>,
    },
    /// Pull the ground up a little around a spot, or press it down. In `weather/mould.rs`.
    Mould {
        at: Spot,
        up: bool,
    },
    /// Lead a storm over the land: a little rain with each step of the hand, and lightning once the cloud has gathered enough.
    Lead {
        at: Spot,
    },
    /// Call a star down. Not again for a month after any has fallen.
    Star {
        at: Spot,
    },
    /// Let the sun go dark for a while, for the whole land to see. In `people/omens.rs`.
    Darken,
    /// Let a people forget what it thinks the god wants of a doing.
    Forget {
        tribe: u8,
        doing: u8,
    },
    /// On a land where nobody is left, new peoples wake up among what the old ones built. In `people/ages.rs`.
    Wake,
}

/// A deed and the step at which it happened.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Done {
    pub step: u64,
    pub deed: Deed,
}
