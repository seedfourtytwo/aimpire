//! What lies on the land before anyone touches it: mixes of blocks and how they are held together. Shares are by weight.
//! The names are for us and for tests. People in the world never see them.

use super::blocks::Block::{self, *};
use super::lump::Lump;

/// Bond, grain, fibre, free water, gas in lime.
fn made(mix: &[(Block, f64)], [bond, grain, weave, wet, fizz]: [f64; 5]) -> Lump {
    Lump {
        bond,
        grain,
        weave,
        wet,
        fizz,
        ..Lump::new(mix)
    }
}

pub fn granite() -> Lump {
    made(&[(Rock, 0.7), (Clay, 0.17), (Salt, 0.07), (Grey, 0.02), (Breath, 0.01), (Lime, 0.02)], [1.0, 0.7, 0.0, 0.0, 0.0])
}
pub fn flint() -> Lump {
    made(&[(Rock, 0.98), (Lime, 0.01), (Water, 0.01)], [1.0, 0.02, 0.0, 0.0, 0.0])
}
pub fn sand() -> Lump {
    made(&[(Rock, 0.95), (Clay, 0.02), (Lime, 0.02), (Grey, 0.007), (Breath, 0.003)], [0.0, 0.5, 0.0, 0.0, 0.0])
}
pub fn clay() -> Lump {
    made(&[(Clay, 0.62), (Rock, 0.22), (Water, 0.07), (Salt, 0.03), (Grey, 0.042), (Breath, 0.018)], [0.05, 0.04, 0.0, 0.26, 0.0])
}
pub fn chalk() -> Lump {
    made(&[(Lime, 0.55), (Clay, 0.02)], [0.55, 0.15, 0.0, 0.0, 0.43])
}
pub fn shell() -> Lump {
    made(&[(Lime, 0.54), (Life, 0.03)], [0.9, 0.1, 0.0, 0.0, 0.42])
}
pub fn salt() -> Lump {
    made(&[(Salt, 0.98), (Lime, 0.02)], [0.2, 0.4, 0.0, 0.0, 0.0])
}
pub fn greenstone() -> Lump {
    made(&[(Red, 0.42), (Breath, 0.106), (Rock, 0.4), (Clay, 0.05), (Grey, 0.01), (Water, 0.02)], [1.0, 0.7, 0.0, 0.0, 0.0])
}
pub fn blacksand() -> Lump {
    made(&[(Pale, 0.66), (Breath, 0.19), (Rock, 0.13), (Grey, 0.02)], [1.0, 0.4, 0.0, 0.0, 0.0])
}
pub fn redearth() -> Lump {
    made(&[(Grey, 0.52), (Breath, 0.224), (Rock, 0.13), (Clay, 0.08), (Water, 0.04)], [0.4, 0.2, 0.0, 0.0, 0.0])
}
pub fn wood() -> Lump {
    made(&[(Ember, 0.43), (Water, 0.46), (Slick, 0.06), (Life, 0.01), (Salt, 0.006), (Lime, 0.012)], [0.6, 0.3, 0.8, 0.08, 0.0])
}
pub fn reed() -> Lump {
    made(&[(Ember, 0.4), (Water, 0.44), (Slick, 0.02), (Life, 0.02), (Salt, 0.03), (Rock, 0.05)], [0.3, 0.3, 0.9, 0.1, 0.0])
}
pub fn resin() -> Lump {
    made(&[(Slick, 0.72), (Ember, 0.26), (Water, 0.02)], [0.5, 0.0, 0.0, 0.0, 0.0])
}
pub fn fat() -> Lump {
    made(&[(Slick, 0.93), (Life, 0.03), (Ember, 0.04)], [0.2, 0.0, 0.0, 0.04, 0.0])
}
pub fn meat() -> Lump {
    made(&[(Life, 0.75), (Slick, 0.17), (Salt, 0.02), (Ember, 0.05)], [0.3, 0.1, 0.35, 2.0, 0.0])
}
pub fn bone() -> Lump {
    made(&[(Lime, 0.55), (Life, 0.32), (Slick, 0.05), (Water, 0.06), (Salt, 0.02)], [0.85, 0.1, 0.5, 0.0, 0.02])
}
pub fn hide() -> Lump {
    made(&[(Life, 0.8), (Slick, 0.1), (Salt, 0.01), (Ember, 0.05)], [0.4, 0.05, 0.75, 0.9, 0.0])
}
pub fn berry() -> Lump {
    made(&[(Ember, 0.4), (Water, 0.44), (Life, 0.1), (Slick, 0.02), (Salt, 0.01)], [0.1, 0.1, 0.05, 3.0, 0.0])
}
pub fn water() -> Lump {
    made(&[], [0.0, 0.0, 0.0, 1.0, 0.0])
}
/// Iron that fell from the sky, with a little coal in it, cooled so fast that it is hard. Nothing on the land is as hard, as tough and as heavy.
pub fn star() -> Lump {
    Lump {
        chill: 0.5,
        carb: 0.009,
        ..made(&[(Grey, 0.96), (Rock, 0.03), (Ember, 0.009)], [1.0, 0.05, 0.0, 0.0, 0.0])
    }
}

type Make = fn() -> Lump;
/// Everything above, by name. Add new ones at the end: saves and the page count on the order.
pub const ALL: [(&str, Make); 20] = [
    ("granite", granite),
    ("flint", flint),
    ("sand", sand),
    ("clay", clay),
    ("chalk", chalk),
    ("shell", shell),
    ("salt", salt),
    ("greenstone", greenstone),
    ("blacksand", blacksand),
    ("redearth", redearth),
    ("wood", wood),
    ("reed", reed),
    ("resin", resin),
    ("fat", fat),
    ("meat", meat),
    ("bone", bone),
    ("berry", berry),
    ("water", water),
    ("hide", hide),
    ("star", star),
];
