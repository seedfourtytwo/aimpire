//! Who likes whom, and which people are growing apart, for the page.

use crate::with;
use aimpire_core::people::strangers::DEEDS;

/// A deed's number for the page: as in `people/strangers.rs`, 5 and 6 for trying in vain to take something or to drive somebody off, and 7 and 8
/// for a piece of a star given or taken.
pub fn told(deed: u8, won: bool, star: bool) -> u32 {
    u32::from(deed)
        + if star {
            DEEDS as u32
        } else if won {
            0
        } else {
            DEEDS as u32 - 3
        }
}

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

/// How people `a` stands to people `b`: -2 if nobody has met them, else from -1, they hate them, to 1; then how often lately they let them be, showed
/// them something, gave food, grabbed food and drove them off.
#[no_mangle]
pub extern "C" fn between(which: u32, a: u8, b: u8) -> usize {
    with(|d| {
        let all = d.world(which).map_or(vec![], |w| {
            let feels = w.people.stands(a, b).unwrap_or(-2.0);
            std::iter::once(feels).chain(w.people.between.of(a, b).0).collect()
        });
        d.fill(all)
    })
}

/// What somebody last did to a stranger, if praise or scolding now would be about that: the other people, the deed as in `told`, and how
/// many of their own would hear it. Nothing otherwise.
#[no_mangle]
pub extern "C" fn dealt(which: u32, who: u32) -> usize {
    with(|d| {
        let all = d.world(which).and_then(|w| w.people.dealt_just_now(w.step, who));
        d.fill(all.map_or(vec![], |o| {
            vec![f32::from(o.other), told(o.deed, o.won, o.star) as f32, d.world(which).map_or(0, |w| w.people.hearers(who)) as f32]
        }))
    })
}

/// What people just did to strangers, in the last two seconds, four numbers each: who, the other people, the deed as in `told`,
/// and the step.
#[no_mangle]
pub extern "C" fn deals(which: u32) -> usize {
    with(|d| {
        let all = d.world(which).map_or(vec![], |w| {
            let now = w.people.bodies.iter().filter_map(|b| b.dealt.map(|o| (b.id, o))).filter(|(_, o)| w.step < o.step + 120);
            now.flat_map(|(who, o)| [who as f32, f32::from(o.other), told(o.deed, o.won, o.star) as f32, o.step as f32]).collect()
        });
        d.fill(all)
    })
}

/// Whom the peoples go by, four numbers for each that has somebody: who, the people, how much the grown ones heed them on average, 0 to 1, and how
/// many of their people heed them at all.
#[no_mangle]
pub extern "C" fn voices(which: u32) -> usize {
    with(|d| {
        let all: Vec<f32> = d.world(which).map_or(vec![], |w| {
            let row = |(t, tribe): (usize, &aimpire_core::people::Tribe)| {
                let who = tribe.voice.filter(|v| w.people.body(*v).is_some())?;
                let much = w.people.voices(t as u8, w.step).iter().find(|v| v.0 == who).map_or(0.0, |v| v.1);
                let many = w.people.bodies.iter().filter(|b| b.tribe as usize == t && b.heeds(who) > 0.15).count();
                Some([who as f32, t as f32, much, many as f32])
            };
            w.people.tribes.iter().enumerate().filter_map(row).flatten().collect()
        });
        d.fill(all)
    })
}
