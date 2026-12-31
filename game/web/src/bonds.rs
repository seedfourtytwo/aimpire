//! Who likes whom, and which people are growing apart, for the page.

use crate::with;

/// The rift inside a people: how deep it is, from 0 to 1 when a group leaves, and then the smaller group, by number, eldest first. Everybody
/// else is the other group. Nothing if they have no two groups. Below 0.4 it often heals; above, it is worth showing.
#[no_mangle]
pub extern "C" fn rift(which: u32, tribe: usize) -> usize {
    with(|d| {
        let all = d
            .world(which)
            .and_then(|w| w.people.tribes.get(tribe))
            .filter(|t| !t.rift.group.is_empty())
            .map_or(vec![], |t| std::iter::once(t.rift.deep.clamp(0.0, 1.0)).chain(t.rift.group.iter().map(|w| *w as f32)).collect());
        d.fill(all)
    })
}

/// Whom somebody likes or can't stand, strongest first, two numbers each: who, and how much, from -1 to 1. Only their own people.
#[no_mangle]
pub extern "C" fn likings(which: u32, who: u32) -> usize {
    with(|d| {
        let all = d.world(which).and_then(|w| Some((w, w.people.body(who)?))).map_or(vec![], |(w, b)| {
            let own = |o: &&(u32, f32)| w.people.body(o.0).is_some_and(|x| x.tribe == b.tribe);
            let mut all: Vec<(u32, f32)> = b.bonds.iter().filter(own).copied().collect();
            all.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()).then(a.0.cmp(&b.0)));
            all.into_iter().flat_map(|o| [o.0 as f32, o.1]).collect()
        });
        d.fill(all)
    })
}
