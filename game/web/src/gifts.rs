//! What the god can shape and gave, for the page.

use crate::{folk::picture, with};
use aimpire_core::{
    craft::{thing::spot, Thing},
    minds::End,
    people::gifts,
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

/// For each people the stuffs its land ever had, one bit each.
#[no_mangle]
pub extern "C" fn lands(which: u32) -> usize {
    with(|d| {
        let all = d.world(which).map_or(vec![], |w| w.people.tribes.iter().map(|t| t.seen as f32).collect());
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
                let head = [g.work as f32, g.at[0], g.at[1], day(g.step), g.uses.len() as f32];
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
