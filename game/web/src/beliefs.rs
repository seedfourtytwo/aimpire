//! Beliefs, for the page: what one person or a whole people thinks makes things go well or badly, what they think the god likes,
//! and whether it is so.

use crate::with;
use aimpire_core::people::{beliefs::Belief, People};
use std::collections::BTreeMap;

/// 1 if it is so, -1 if it is the other way round, 0 if it makes no difference, 2 if it is about the god or nobody can tell yet.
fn so(people: &People, tribe: usize, b: &Belief) -> f32 {
    let real = people.tribes.get(tribe).filter(|_| !b.god).and_then(|t| t.record.truth(b.cue, b.doing as usize));
    real.map_or(2.0, |r| if r.abs() < 0.05 { 0.0 } else { (r * b.how).signum() })
}

/// What somebody believes, surest first, six numbers each: when, in the order of `Cue` in `core/src/people/beliefs.rs`; the doing; 1 if it is
/// about the god; from -1, surely bad, to 1, surely good; who told them (one more, 0 if they worked it out); and whether it is so, as in `so`.
#[no_mangle]
pub extern "C" fn believes(which: u32, who: u32) -> usize {
    with(|d| {
        let all = d.world(which).and_then(|w| Some((w, w.people.body(who)?))).map_or(vec![], |(w, body)| {
            let mut own: Vec<&Belief> = body.beliefs.iter().collect();
            own.sort_by(|a, b| b.how.abs().total_cmp(&a.how.abs()));
            let row = |b: &&Belief| {
                let told = b.from.map_or(0.0, |p| p as f32 + 1.0);
                [b.cue as u32 as f32, f32::from(b.doing), f32::from(u8::from(b.god)), b.how, told, so(&w.people, body.tribe as usize, b)]
            };
            own.iter().flat_map(row).collect::<Vec<f32>>()
        });
        d.fill(all)
    })
}

/// What at least a third of a tribe believes, most shared first, six numbers each: when, the doing, 1 if it is about the god, how sure and which
/// way on average, how many believe it, and whether it is so, as in `so`.
#[no_mangle]
pub extern "C" fn creed(which: u32, tribe: usize) -> usize {
    with(|d| {
        let all = d.world(which).map_or(vec![], |w| {
            let own: Vec<_> = w.people.bodies.iter().filter(|b| b.tribe as usize == tribe).collect();
            let mut sums: BTreeMap<(u32, u8, bool), (f32, usize, &Belief)> = BTreeMap::new();
            for b in own.iter().flat_map(|b| &b.beliefs) {
                let e = sums.entry((b.cue as u32, b.doing, b.god)).or_insert((0.0, 0, b));
                (e.0, e.1) = (e.0 + b.how, e.1 + 1);
            }
            let mut rows: Vec<_> = sums.into_iter().filter(|(_, e)| e.1 * 3 >= own.len()).collect();
            rows.sort_by_key(|(_, e)| std::cmp::Reverse(e.1));
            let row = |((cue, doing, god), (sum, many, b)): ((u32, u8, bool), (f32, usize, &Belief))| {
                let how = sum / many as f32;
                let mean = Belief { how, ..b.clone() };
                [cue as f32, f32::from(doing), f32::from(u8::from(god)), how, many as f32, so(&w.people, tribe, &mean)]
            };
            rows.into_iter().flat_map(row).collect::<Vec<f32>>()
        });
        d.fill(all)
    })
}

/// How clear praise for what somebody did last would be to them, 0 to 1. Near 0 if the god praises everything alike, or if they do this all
/// day anyway. Nothing if they haven't done anything yet.
#[no_mangle]
pub extern "C" fn clear(which: u32, who: u32) -> usize {
    with(|d| {
        let all = d.world(which).and_then(|w| {
            let mind = w.people.minds.person(who)?;
            Some(mind.clear(mind.last.as_ref()?.doing))
        });
        d.fill(all)
    })
}
