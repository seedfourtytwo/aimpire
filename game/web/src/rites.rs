//! Who makes which moves just now, and the customs of each people, for the page.

use crate::with;
use aimpire_core::{
    people::{rites::HOLDS, Goal},
    weather::DAY_STEPS,
};

/// Everybody in a rite, seven numbers each: who, what they lack, 1 if they began it, three moves, and the seconds left.
#[no_mangle]
pub extern "C" fn rites(which: u32) -> usize {
    with(|d| {
        let mut all = vec![];
        for w in d.world(which).iter() {
            for b in &w.people.bodies {
                let Goal::Rite { moves, lack, until, led, .. } = b.goal else { continue };
                let left = until.saturating_sub(w.step) as f32 / 60.0;
                all.extend([b.id as f32, f32::from(lack), f32::from(u8::from(led))]);
                all.extend(moves.map(f32::from));
                all.push(left);
            }
        }
        d.fill(all)
    })
}

/// The rites of one people, eleven numbers each: the lack, three moves, who began it, the first and last day, how often it was done, how often
/// what they longed for came, how often because of the god, and how many of them hold to it now.
#[no_mangle]
pub extern "C" fn customs(which: u32, tribe: u32) -> usize {
    with(|d| {
        let day = |step: u64| (step / DAY_STEPS) as f32;
        let all = d.world(which).map_or(vec![], |w| {
            let Some(t) = w.people.tribes.get(tribe as usize) else { return vec![] };
            let holds = |lack: u8, moves| {
                let own = w.people.bodies.iter().filter(|b| u32::from(b.tribe) == tribe);
                own.filter(|b| b.devout.best(lack).is_some_and(|r| r.moves == moves && r.faith > HOLDS)).count() as f32
            };
            let one = |c: &aimpire_core::people::rites::Custom| {
                let [a, b, e] = c.moves.map(f32::from);
                [
                    f32::from(c.lack),
                    a,
                    b,
                    e,
                    c.by as f32,
                    day(c.first),
                    day(c.last),
                    c.times as f32,
                    c.came as f32,
                    c.god as f32,
                    holds(c.lack, c.moves),
                ]
            };
            t.customs.iter().flat_map(one).collect()
        });
        d.fill(all)
    })
}
