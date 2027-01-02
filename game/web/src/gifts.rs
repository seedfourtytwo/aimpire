//! What the god can shape and gave, for the page.

use crate::{folk::picture, with};
use aimpire_core::{
    craft::{thing::spot, Thing},
    minds::End,
    people::{gifts, ground::middle, stars::STAR},
    weather::DAY_STEPS,
};

/// One cell of every stuff a shaped thing can have, in the order of `nature::ALL`, as `picture` tells a thing.
#[no_mangle]
pub extern "C" fn stuffs() -> usize {
    with(|d| {
        let mut all = vec![];
        for kind in gifts::stuffs() {
            let mut t = Thing::default();
            let n = t.number(kind);
            t.set(spot(0, 0), n, 1);
            all.extend(picture(&t));
        }
        d.fill(all)
    })
}

/// For each people the stuffs its land ever had, and those it has from elsewhere, one bit each.
#[no_mangle]
pub extern "C" fn lands(which: u32) -> usize {
    with(|d| {
        let all = d.world(which).map_or(vec![], |w| w.people.tribes.iter().map(|t| t.own() as f32).collect());
        d.fill(all)
    })
}

/// Gifts, five numbers each: the work, x, z, the day, and how many uses were tried; then eight for each use: who, their people, the doing, water,
/// food and warmth it gave, how much more that was than they had, and the day.
#[no_mangle]
pub extern "C" fn gifts(which: u32) -> usize {
    with(|d| {
        let day = |step: u64| (step as f64 / DAY_STEPS as f64) as f32;
        let all = d.world(which).map_or(vec![], |w| {
            let one = |g: &gifts::Gift| {
                let head = [g.work as f32, g.at[0], g.at[1], day(g.step), g.of.map_or(-1.0, f32::from), g.uses.len() as f32];
                let uses = g
                    .uses
                    .iter()
                    .flat_map(|u| [u.who as f32, f32::from(u.tribe), f32::from(u.doing), u.gave[0], u.gave[1], u.gave[2], u.better, day(u.step)]);
                head.into_iter().chain(uses).collect::<Vec<_>>()
            };
            w.people.gifts.iter().flat_map(one).collect()
        });
        d.fill(all)
    })
}

/// Dreams that wait to come to mind: who has one, and for which doing.
#[no_mangle]
pub extern "C" fn dreams(which: u32) -> usize {
    with(|d| {
        let all = d
            .world(which)
            .map_or(vec![], |w| w.people.minds.dreams.iter().flat_map(|(who, o)| [*who as f32, o.doing as f32]).collect());
        d.fill(all)
    })
}

/// How the last dreams ended: a number that counts up, who, the doing, 0 let go, 1 tried or 2 tried and still to be judged, and how much more it
/// gave than the best they had.
#[no_mangle]
pub extern "C" fn dreamt(which: u32) -> usize {
    with(|d| {
        let end = |e: End| match e {
            End::Faded => [0.0, 0.0],
            End::Tried(better) => [1.0, better],
            End::Waits => [2.0, 0.0],
        };
        let all = d.world(which).map_or(vec![], |w| {
            w.people
                .minds
                .dreamt
                .iter()
                .flat_map(|o| [o.number as f32, o.who as f32, o.doing as f32, end(o.end)[0], end(o.end)[1]])
                .collect()
        });
        d.fill(all)
    })
}

/// What lies there of stars that fell, four numbers each: x, z, the day it fell or 0 if somebody dropped it there, and how many pieces are left.
#[no_mangle]
pub extern "C" fn stars(which: u32) -> usize {
    with(|d| {
        let all = d.world(which).map_or(vec![], |w| {
            let one = |s: &aimpire_core::weather::star::Star| {
                let [x, z] = middle(s.cell as usize);
                [x, z, s.day as f32, f32::from(s.left)]
            };
            w.land.island.stars.iter().flat_map(one).collect()
        });
        d.fill(all)
    })
}

/// How many days until you can call a star down.
#[no_mangle]
pub extern "C" fn star_waits(which: u32) -> u32 {
    with(|d| d.world(which).map_or(0, |w| aimpire_core::weather::star::waits(&w.land.island)))
}

/// 1 if the god can call a star down here now: dry land, and the last one long enough ago.
#[no_mangle]
pub extern "C" fn star_can(which: u32, x: f32, z: f32) -> u32 {
    with(|d| {
        d.world(which)
            .map_or(0, |w| u32::from(aimpire_core::weather::star::can(&w.land.island, aimpire_core::people::ground::cell([x, z]))))
    })
}

/// How many pieces of stars each people has, and then the numbers of those who carry one right now.
#[no_mangle]
pub extern "C" fn iron(which: u32) -> usize {
    with(|d| {
        let all = d.world(which).map_or(vec![], |w| {
            let has = w.people.tribes.iter().map(|t| f32::from(t.have[STAR]));
            has.chain(w.people.bodies.iter().filter(|b| b.carries).map(|b| b.id as f32)).collect()
        });
        d.fill(all)
    })
}

/// What a stuff is like to use, ten numbers: kilograms in a cell, how hard it can be pulled dry and wet, hardness, grip, 1 if water runs through,
/// how well it burns, food, harm and bend.
fn traits(k: &aimpire_core::craft::Kind) -> [f32; 10] {
    [k.weight, k.pull, k.pull_wet, k.hard, k.grip, f32::from(u8::from(k.leaks)), k.burns, k.food, k.harm, k.bend]
}

/// The same for everything that lies on the land, in the order of `nature::ALL`.
#[no_mangle]
pub extern "C" fn stuff_traits() -> usize {
    with(|d| d.fill(gifts::stuffs().iter().flat_map(traits)))
}

/// And for each stuff of a work, in the order `picture` tells them.
#[no_mangle]
pub extern "C" fn work_traits(which: u32, work: u32) -> usize {
    with(|d| {
        let all = d
            .world(which)
            .and_then(|w| w.people.minds.works.get(&work))
            .map_or(vec![], |w| w.thing.kinds.iter().flat_map(traits).collect());
        d.fill(all)
    })
}
