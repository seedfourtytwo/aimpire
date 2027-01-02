//! What someone finds lying about at a spot. It follows from the rock, the soil, the water and the plants there today,
//! so every place offers something else, and a burnt wood or a flood changes it.

use super::island::{around, Bed, Island};
use crate::matter::{nature, Lump};

impl Island {
    pub fn is_shore(&self, i: usize) -> bool {
        self.is_land(i) && around(i).any(|(j, ..)| !self.is_land(j))
    }

    /// The kinds of matter within reach at this cell, by their names in `matter/nature.rs`.
    pub fn lies(&self, i: usize) -> Vec<&'static str> {
        if !self.is_land(i) || self.snow[i] > 0.25 || self.lava[i] > 0.1 {
            return vec![];
        }
        let (plant, wet) = (self.plant[i], self.damp[i] / self.soil[i].max(0.05));
        let bare = self.rock[i] > 7.0 || self.soil[i] < 0.75 || self.down(i).is_some_and(|(_, drop)| drop > 1.6);
        let mut found = vec![];
        let mut add = |yes: bool, names: &[&'static str]| {
            if yes {
                found.extend_from_slice(names);
            }
        };
        add(plant > 0.55 && self.wood(i).is_some(), &["wood"]);
        // Needle trees bleed resin; bushes with berries want light and better soil.
        add(plant > 0.4 && self.wood(i) == Some(super::woods::NEEDLE), &["resin"]);
        add((0.3..0.85).contains(&plant) && self.sandy[i] < 0.6, &["berry"]);
        add(plant > 0.15 && (wet > 0.75 || self.pool[i] > 0.05), &["reed"]);
        add(self.sandy[i] < 0.35 && wet > 0.3, &["clay"]);
        add(self.sandy[i] > 0.7, &["sand"]);
        add(self.is_shore(i), &["shell"]);
        add(self.is_shore(i) && wet < 0.4, &["salt"]);
        match self.bed[i] {
            Bed::Granite => add(bare, &["granite"]),
            Bed::Chalk => add(bare, &["chalk", "flint"]),
            Bed::Green => add(bare, &["granite", "greenstone"]),
            Bed::Red => add(bare, &["redearth", "blacksand"]),
        }
        found
    }

    /// The same as matter. Every name is in the list, so nothing is left out.
    pub fn matter_at(&self, i: usize) -> Vec<Lump> {
        self.lies(i).iter().filter_map(|name| nature::ALL.iter().find(|n| n.0 == *name)).map(|n| n.1()).collect()
    }
}
