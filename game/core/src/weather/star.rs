//! Stars that fall. Seldom, a lump of iron comes down out of the sky, leaves a pit with a rim, sets dry woods alight and lies there in a few
//! pieces. There is no more of it than that: whoever fetches a piece has it, and somebody else has not.

use super::{
    island::{Island, SIDE},
    mould, Weather,
};
use crate::{
    digest::Digest,
    land::{Land, GAP, TALL},
    meet::Blow,
};
use serde::{Deserialize, Serialize};

/// How likely one comes down on a day, land or sea. In the sea it is lost.
const FALLS: f32 = 1.0 / 45.0;
/// Pieces it breaks into, at least and at most.
const PIECES: [usize; 2] = [5, 9];
/// How deep the pit is and how high its rim, in metres, and how far from the middle the rim lies.
const PIT: f32 = 1.1;
const RIM: f32 = 0.45;
const WIDE: f32 = 4.5;
/// Metres around it in which it kills, and in which it hurts.
const CRUSHES: f32 = 2.2;
const HURTS: f32 = 5.0;
/// How many days after one fell the god can call another. Too many, and nobody would want a piece any more.
const RESTS: u32 = 30;
/// How likely the weather buries or rusts one more piece on a day.
const RUSTS: f32 = 1.0 / 50.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Star {
    pub cell: u32,
    /// The day it fell, and how many pieces still lie there.
    pub day: u32,
    pub left: u8,
}

impl Star {
    pub(super) fn digest(&self, d: &mut Digest) {
        [self.cell, self.day, u32::from(self.left)].iter().for_each(|n| d.number(u64::from(*n)));
    }
}

/// How many days until the god can call a star down.
pub fn waits(l: &Island) -> u32 {
    l.fell.map_or(0, |d| (d + RESTS).saturating_sub(l.day))
}

/// Whether the god can call one down on this cell now.
pub fn can(l: &Island, cell: usize) -> bool {
    waits(l) == 0 && l.is_land(cell)
}

/// The law of a day.
pub(super) fn falls(l: &mut Island) {
    let rusts = l.chance.unit() < RUSTS;
    for s in l.stars.iter_mut().filter(|_| rusts) {
        s.left = s.left.saturating_sub(1);
    }
    l.stars.retain(|s| s.left > 0);
    if l.chance.unit() < FALLS {
        let cell = l.chance.below(SIDE * SIDE);
        land_at(l, cell);
    }
}

fn land_at(l: &mut Island, cell: usize) {
    if !l.is_land(cell) {
        return;
    }
    let left = PIECES[0] + l.chance.below(PIECES[1] - PIECES[0] + 1);
    let (x, y) = ((cell % SIDE) as f32, (cell / SIDE) as f32);
    let (mut thrown, mut rim) = (0.0, vec![]);
    for i in 0..SIDE * SIDE {
        let (a, b) = ((i % SIDE) as f32 - x, (i / SIDE) as f32 - y);
        let out = crate::maths::sqrt(a * a + b * b) * GAP / WIDE;
        if out >= 1.6 || !l.is_land(i) {
            continue;
        }
        if out < 0.7 {
            // Not below the sea's edge, or the star would be lost after all.
            let deep = (PIT / TALL * (1.0 - out)).min(l.ground(i) - 0.2).max(0.0);
            thrown += l.soil[i];
            mould::dig(l, i, deep);
            thrown -= l.soil[i];
            l.ash[i] = l.ash[i].max(0.8 * (1.0 - out));
        } else {
            mould::raise(l, i, RIM / TALL * (1.0 - (out - 1.0).abs() / 0.6).max(0.0));
            rim.push(i);
        }
        if l.tinder(i) > 0.5 && l.plant[i] > 0.12 {
            l.fire[i] = 1.0;
        }
    }
    // The earth that was in the pit lies on its rim now.
    for i in &rim {
        l.soil[*i] += thrown / rim.len() as f32;
    }
    l.fell = Some(l.day);
    l.stars.push(Star {
        cell: cell as u32,
        day: l.day,
        left: left as u8,
    });
    l.sort();
}

/// Where the middle of a cell lies, in metres.
fn middle(i: usize) -> [f32; 2] {
    [i % SIDE, i / SIDE].map(|v| v as f32 * GAP - Land::reach())
}

/// What it does to those who stand there.
pub(super) fn hits(land: &mut Land, god: bool) {
    let today = land.island.day;
    let Some(at) = land.island.stars.iter().find(|s| s.day == today).map(|s| middle(s.cell as usize)) else {
        return;
    };
    // Whoever stands where it comes down is dead, and those around are thrown and hurt.
    for (wide, force) in [(CRUSHES, 2.0), (HURTS, 0.6)] {
        land.meet.blows.push(Blow {
            at,
            wide,
            force,
            speed: [0.0, 5.0, 0.0],
            god,
        });
    }
    land.beasts.strike(at[0], at[1], HURTS * 0.7);
}

impl Weather {
    /// The god calls one down.
    pub(super) fn call(land: &mut Land, cell: usize) {
        if !can(&land.island, cell) {
            return;
        }
        land_at(&mut land.island, cell);
        land.reshape();
        hits(land, true);
    }
}
