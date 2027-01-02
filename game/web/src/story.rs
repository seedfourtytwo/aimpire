//! What the page needs to tell the story: who is in the air, what the god's acts were taken for, carved stones, where a thing came from,
//! and how the peoples compare.

use crate::{folk::picture, with};
use aimpire_core::{
    meet::Being,
    people::{About, People},
    weather::DAY_STEPS,
};

/// Everybody off their feet, ten numbers each: 1 for a person or 2 for an animal, its number, place, turn, and 1 if the hand holds it.
#[no_mangle]
pub extern "C" fn flung(which: u32) -> usize {
    with(|d| {
        let mut all = vec![];
        for f in d.world(which).iter().flat_map(|w| &w.land.meet.flung) {
            let (kind, id) = match f.who {
                Being::Person(id) => (1.0, id),
                Being::Beast(id) => (2.0, id),
                Being::Stone(_) => continue,
            };
            all.extend([kind, id as f32]);
            all.extend(f.at.iter().chain(&f.turn));
            all.push(f32::from(u8::from(f.held)));
        }
        d.fill(all)
    })
}

/// What the god did lately, oldest first: the step, the act in the order of `Act`, its place along x and z, one more than the person it happened
/// to or 0, their tribe, one more than what that one was doing or 0, how many made something of it, and for each of them: who, 0 their own doing 1 the other's 2 the spot, the doing, how it felt.
#[no_mangle]
pub extern "C" fn signs(which: u32) -> usize {
    with(|d| {
        let mut all = vec![];
        for s in d.world(which).iter().flat_map(|w| &w.people.signs) {
            let (on, tribe) = s.on.map_or((0.0, 0.0), |(id, tribe)| (id as f32 + 1.0, f32::from(tribe)));
            all.extend([
                s.step as f32,
                s.act as u32 as f32,
                s.at[0],
                s.at[1],
                on,
                tribe,
                s.doing.map_or(0.0, |d| f32::from(d) + 1.0),
                s.read.len() as f32,
            ]);
            for r in &s.read {
                let (kind, doing) = match r.about {
                    About::Own(d) => (0.0, d),
                    About::Theirs(d) => (1.0, d),
                    About::Spot => (2.0, 0),
                };
                all.extend([r.who as f32, kind, f32::from(doing), r.feels]);
            }
        }
        d.fill(all)
    })
}

/// Carved stones, six numbers each: the stone, what the thing on it is for, its number, its maker, the day since the first, and how many read it.
#[no_mangle]
pub extern "C" fn carvings(which: u32) -> usize {
    with(|d| {
        let all: Vec<f32> = d.world(which).map_or(vec![], |w| {
            let one = |c: &aimpire_core::people::Carving| {
                let day = c.step / DAY_STEPS;
                [c.stone as f32, c.doing as f32, c.known.work as f32, c.maker as f32, day as f32, c.read_by.len() as f32 - 1.0]
            };
            w.people.carvings.iter().flat_map(one).collect()
        });
        d.fill(all)
    })
}

/// A piece of work and everything it grew from, newest first, nine numbers each: its number, its maker, the doing, the day since the first,
/// what it gave in water, food and warmth, and what the god did with it: 1 praised, 2 scolded, 4 carved, 8 shaped by the god, 16 dreamt, added up; and the
/// number of the thing it was shaped with, 0 for bare hands.
#[no_mangle]
pub extern "C" fn line(which: u32, work: u32) -> usize {
    with(|d| {
        let all: Vec<f32> = d.world(which).map_or(vec![], |w| {
            let one = |(n, w): (u32, &aimpire_core::minds::Work<_>)| {
                let day = (w.step / DAY_STEPS) as f32;
                [
                    n as f32,
                    w.maker as f32,
                    w.doing as f32,
                    day,
                    w.gave[0],
                    w.gave[1],
                    w.gave[2],
                    f32::from(w.touched),
                    w.with.unwrap_or(0) as f32,
                ]
            };
            w.people.minds.line(work).into_iter().flat_map(one).collect()
        });
        d.fill(all)
    })
}

/// What a piece of work looks like.
#[no_mangle]
pub extern "C" fn work(which: u32, work: u32) -> usize {
    with(|d| {
        let all = d.world(which).and_then(|w| w.people.minds.works.get(&work)).map_or(vec![], |w| picture(&w.thing));
        d.fill(all)
    })
}

/// How a tribe lives: how many doings there are, how many people, their trust in the god, how often each doing was done lately, how much they
/// like each on average, and how much of that liking goes back to the god, also through others. Then the days of
/// the first and the last praise for each that still counts, or -1.
#[no_mangle]
pub extern "C" fn tribe(which: u32, tribe: usize) -> usize {
    with(|d| {
        let all: Vec<f32> = d.world(which).and_then(|w| Some((w, w.people.tribes.get(tribe)?))).map_or(vec![], |(w, t)| {
            let own: Vec<_> = w.people.bodies.iter().filter(|b| b.tribe as usize == tribe && !People::is_carried(b, w.step)).collect();
            let many = own.len().max(1) as f32;
            let minds: Vec<_> = own.iter().filter_map(|b| w.people.minds.person(b.id)).collect();
            let likes: Vec<f32> = (0..t.spent.len()).map(|k| minds.iter().map(|p| p.likes[k].much).sum::<f32>() / many).collect();
            // Where some like it thanks to the god and others have come to hate it, the people as a whole owes no more than it likes.
            let yours: Vec<f32> = likes
                .iter()
                .enumerate()
                .map(|(k, l)| (minds.iter().map(|p| p.likes[k].due).sum::<f32>() / many).clamp(l.min(0.0), l.max(0.0)))
                .collect();
            let taught = (0..2).flat_map(|end| t.taught.iter().map(move |t| t.map_or(-1.0, |t| (t[end] as f64 / DAY_STEPS as f64) as f32)));
            let first = [t.spent.len() as f32, own.len() as f32, own.iter().map(|b| b.trust).sum::<f32>() / many];
            first.into_iter().chain(t.spent.iter().copied()).chain(likes).chain(yours).chain(taught).collect()
        });
        d.fill(all)
    })
}

/// How a people is fed: what share of what their bodies used up lately they also ate, or -1, for how many mild days a unit of food feeds one
/// person, and then the units each doing gave them lately, next to how often they did it in `tribe`.
#[no_mangle]
pub extern "C" fn fare(which: u32, tribe: usize) -> usize {
    with(|d| {
        let all = d.world(which).and_then(|w| w.people.tribes.get(tribe)).map_or(vec![], |t| {
            [t.fare.share().unwrap_or(-1.0), aimpire_core::people::fare::feeds()].into_iter().chain(t.fare.gave).collect()
        });
        d.fill(all)
    })
}

/// Places a tribe is drawn to or shuns, three numbers each: x, z and how it feels, from -1 to 1.
#[no_mangle]
pub extern "C" fn spots(which: u32, tribe: usize) -> usize {
    with(|d| {
        let all: Vec<f32> = d
            .world(which)
            .and_then(|w| w.people.tribes.get(tribe))
            .map_or(vec![], |t| t.spots.iter().flat_map(|s| [s.at[0], s.at[1], s.feels]).collect());
        d.fill(all)
    })
}
