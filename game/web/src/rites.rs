//! Who makes which moves just now, and the customs of each people, for the page.

use crate::with;
use aimpire_core::{
    people::{
        creed::HOLDS as HOLDS_TO,
        guess::{only, KINDS},
        rites::HOLDS,
        Goal,
    },
    weather::DAY_STEPS,
};

/// Everybody in a rite, seven numbers each: who, what they lack, 1 if they began it, three moves, and the seconds left, or -1 if it is over and
/// they look out for an answer.
#[no_mangle]
pub extern "C" fn rites(which: u32) -> usize {
    with(|d| {
        let mut all = vec![];
        for w in d.world(which).iter() {
            for b in &w.people.bodies {
                let (moves, lack, led, left) = match (&b.goal, &b.devout.hope) {
                    (Goal::Rite { moves, lack, until, led, .. }, _) => (*moves, *lack, *led, until.saturating_sub(w.step) as f32 / 60.0),
                    (_, Some(h)) => (h.moves, h.lack, h.led(), -1.0),
                    _ => continue,
                };
                all.extend([b.id as f32, f32::from(lack), f32::from(u8::from(led))]);
                all.extend(moves.map(f32::from));
                all.push(left);
            }
        }
        d.fill(all)
    })
}

/// The rites of one people, twelve numbers each: the lack, three moves, who began it, the first and last day, how often it was done, how often
/// what they longed for came, how often because of the god, how often the god was kind to them instead, and how many of them hold to it now.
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
                    c.kind as f32,
                    holds(c.lack, c.moves),
                ]
            };
            t.customs.iter().flat_map(one).collect()
        });
        d.fill(all)
    })
}

/// What half of a people holds to, fifteen numbers for each people that has such a thing: the people, its word for it, the spot most mean along x and z, three
/// moves, who began it and the day, the day since which they all hold to it, how many of the grown ones do and how many grown ones there are, and
/// the day of the last harm the god did there, or -1, how deep it is for those who hold to it on average, 0 to 1, and how many hold to it at that very spot.
#[no_mangle]
pub extern "C" fn creeds(which: u32) -> usize {
    with(|d| {
        let day = |step: u64| step as f32 / DAY_STEPS as f32;
        let all: Vec<f32> = d.world(which).map_or(vec![], |w| {
            let row = |(t, tribe): (usize, &aimpire_core::people::Tribe)| {
                let c = tribe.creed.as_ref()?;
                let own = w.people.bodies.iter().filter(|b| b.tribe as usize == t).filter_map(|b| b.creed.as_ref()).filter(|o| o.root == c.root);
                let (sum, many) = own.clone().fold((0.0, 0.0f32), |s, o| (s.0 + o.deep, s.1 + 1.0));
                // Those who mean that spot know the moves that belong there.
                let near = |o: &aimpire_core::people::creed::Creed| (o.at[0] - c.at[0]).hypot(o.at[1] - c.at[1]) < 3.5;
                let held = own.max_by(|a, b| near(a).cmp(&near(b)).then(a.deep.total_cmp(&b.deep)))?;
                let (hold, of) = w.people.holders(t as u8, c.root, w.step);
                let [a, b, e] = held.moves.map(f32::from);
                let harmed = c.harmed.map_or(-1.0, day);
                let who = c.root.1 as f32;
                Some([
                    t as f32,
                    f32::from(c.name),
                    c.at[0],
                    c.at[1],
                    a,
                    b,
                    e,
                    who,
                    day(c.root.0),
                    day(c.since),
                    hold as f32,
                    of as f32,
                    harmed,
                    sum / many.max(1.0),
                    w.people.there(t as u8, c.root, c.at) as f32,
                ])
            };
            w.people.tribes.iter().enumerate().filter_map(row).flatten().collect()
        });
        d.fill(all)
    })
}

/// The heaps of stones, six numbers each: the spot along x and z, how many stones, the day of the last one, how many people
/// still hold to it, and the people of whoever laid the first.
#[no_mangle]
pub extern "C" fn cairns(which: u32) -> usize {
    with(|d| {
        let all: Vec<f32> = d.world(which).map_or(vec![], |w| {
            let row = |c: &aimpire_core::people::creed::Cairn| {
                let near = |at: [f32; 2]| (at[0] - c.at[0]).hypot(at[1] - c.at[1]) < 4.0;
                let held = w.people.bodies.iter().filter(|b| b.creed.as_ref().is_some_and(|o| o.deep > HOLDS_TO && near(o.at))).count();
                [c.at[0], c.at[1], c.stones as f32, c.last as f32 / DAY_STEPS as f32, held as f32, f32::from(c.tribe)]
            };
            w.people.cairns.iter().flat_map(row).collect()
        });
        d.fill(all)
    })
}

/// How one people reads you. First fourteen numbers: acts seen, how many of them it named beforehand, how many the commonest act so far would have
/// hit, how well it reads you lately, 0 to 1, how often its hope came to nothing, the chance of each of the five kinds of act within half a minute
/// from now on, and the last big surprise: its step or -1, what came and one more, or 0 if nothing did, what was expected, and how surely.
/// Then four for each thing it counts on: when, what, the day since, and how sure it is. Numbers as in `core/src/people/guess.rs`.
#[no_mangle]
pub extern "C" fn watched(which: u32, tribe: u32) -> usize {
    with(|d| {
        let all = d.world(which).and_then(|w| Some((w, w.people.tribes.get(tribe as usize)?))).map_or(vec![], |(w, t)| {
            let (watch, id) = (&t.watch, tribe as u8);
            let mut all = vec![watch.seen.iter().sum::<u32>() as f32, watch.right as f32, watch.common as f32, watch.reads, watch.let_down as f32];
            let now: [f32; KINDS] = w.people.expects(id, &watch.now);
            all.extend(now);
            all.extend(
                watch
                    .surprise
                    .as_ref()
                    .map_or([-1.0, 0.0, 0.0, 0.0], |s| [s.step as f32, s.came.map_or(0.0, |k| f32::from(k) + 1.0), f32::from(s.instead), s.sure]),
            );
            for r in &watch.reckons {
                let sure = w.people.expects(id, &only(r.cue as usize))[r.kind as usize];
                all.extend([f32::from(r.cue), f32::from(r.kind), r.since as f32 / DAY_STEPS as f32, sure]);
            }
            all
        });
        d.fill(all)
    })
}
