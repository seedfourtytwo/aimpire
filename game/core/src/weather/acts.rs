//! What a god's hand can do to the sky and the land. Nothing here is outside the laws: rain is water out of the same clouds,
//! lightning needs something dry to catch, and what springs up lives on the soil and water that are there.

use super::{Island, Weather};
use crate::{
    beasts::cell,
    deed::{Deed, Spot},
    land::{Land, GAP, SIDE},
    matter::nature,
    meet::Blow,
    part::Shared,
};

/// Metres around the spot that a shower wets, and how much falls in the middle: as much as on a very wet day.
const SHOWER: f32 = 9.0;
const FALLS: f32 = 0.35;
/// Metres around the spot in which plants spring up.
const GROVE: f32 = 6.0;
/// Metres around a bolt in which it hurts.
const BOLT: f32 = 2.2;

fn metres(at: &Spot) -> [f32; 2] {
    let edge = Land::reach();
    [at[0], at[2]].map(|v| (v as f32 / 1000.0).clamp(-edge, edge))
}

/// The land cells within reach of a spot, and how near to the middle each is: 1 there, 0 at the rim.
fn round(l: &Island, [x, z]: [f32; 2], wide: f32) -> Vec<(usize, f32)> {
    let near = |i: usize| {
        let [a, b] = [i % SIDE, i / SIDE].map(|v| v as f32 * GAP - Land::reach());
        1.0 - ((a - x) * (a - x) + (b - z) * (b - z)).sqrt() / wide
    };
    (0..SIDE * SIDE).filter(|i| l.is_land(*i)).map(|i| (i, near(i))).filter(|c| c.1 > 0.0).collect()
}

/// The water comes out of the clouds that are there, so after a shower the next days are drier everywhere.
fn shower(land: &mut Land, at: [f32; 2]) {
    let l = &mut land.island;
    for (i, near) in round(l, at, SHOWER) {
        let falls = FALLS * (near * 2.0).min(1.0);
        if l.sky.heat - l.rock[i] * 0.6 < 0.0 {
            l.snow[i] += falls;
        } else {
            let room = (l.soil[i] - l.damp[i]).max(0.0);
            let drinks = falls.min(room) * 0.6;
            l.damp[i] += drinks;
            l.pool[i] += falls - drinks;
        }
        if l.fire[i] > 0.0 && near > 0.2 {
            l.fire[i] = 0.0;
        }
    }
    l.sky.cloud = (l.sky.cloud - 0.25).max(0.0);
    l.sky.mood -= 0.25;
    for f in &mut land.fires.all {
        let near = 1.0 - f.near(at[0], at[1]) / SHOWER;
        if near > 0.0 {
            // About as many kilograms of water as fall on a hearth.
            f.bed.wet += 6.0 * f64::from(near);
            f.fuel.wet += 4.0 * f64::from(near);
        }
    }
}

/// What a bolt does to those who stand there, whoever sent it.
fn strike(land: &mut Land, at: [f32; 2], god: bool) {
    land.meet.blows.push(Blow {
        at,
        wide: BOLT,
        force: 0.9,
        speed: [0.0, 3.0, 0.0],
        god,
    });
    land.beasts.strike(at[0], at[1], BOLT * 0.7);
}

/// Lightning. It runs through dry plants, splits a tree, and strikes whoever stands there.
fn bolt(land: &mut Land, at: [f32; 2]) {
    let i = cell(at[0], at[1]);
    strike(land, at, true);
    let l = &mut land.island;
    l.sky.bolt = Some(i as u32);
    if !l.is_land(i) || l.pool[i] > 0.12 {
        return;
    }
    if l.tinder(i) > 0.5 && l.plant[i] > 0.12 {
        l.fire[i] = 1.0;
    }
    if l.plant[i] > 0.2 {
        let wood = nature::wood();
        land.fires.feed(at[0], at[1], wood.scale(f64::from(8.0 + 12.0 * l.plant[i]) / wood.mass()));
    }
}

/// Plants spring up as far as soil and water carry them. Where there is neither, hardly anything comes, and it withers.
fn grove(land: &mut Land, at: [f32; 2]) {
    let l = &mut land.island;
    for (i, near) in round(l, at, GROVE) {
        let wet = (l.damp[i] / l.soil[i].max(0.05) * 2.0).clamp(0.15, 1.0);
        let holds = (l.soil[i] * 1.2).min(1.0) * (1.0 + l.ash[i]) * wet;
        if l.pool[i] < 0.5 && l.lava[i] < 0.1 {
            l.plant[i] = l.plant[i].max((holds * (0.3 + near)).min(1.0));
            l.damp[i] *= 1.0 - 0.25 * near;
        }
    }
}

impl Weather {
    /// The lightning of a storm hits as hard as any.
    pub(super) fn storm(land: &mut Land) {
        if let Some(i) = land.island.sky.bolt.map(|i| i as usize) {
            strike(land, [i % SIDE, i / SIDE].map(|v| v as f32 * GAP - Land::reach()), false);
        }
    }
    pub(super) fn act(deed: &Deed, shared: &mut Shared) {
        match deed {
            Deed::Rain { at } => shower(shared.land, metres(at)),
            Deed::Bolt { at } => bolt(shared.land, metres(at)),
            Deed::Grow { at } => grove(shared.land, metres(at)),
            Deed::Mould { at, up } => super::mould::mould(shared.land, metres(at), *up),
            _ => {}
        }
    }
}
