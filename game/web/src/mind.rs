//! What goes on in a head, for the page: what somebody imagines and expects, what came of it, what they have understood and what they are like.

use crate::{folk::picture, with};
use aimpire_core::minds::thought::UNIT;

/// The last change somebody thought of. Nothing, or: a number that goes up with every new thought, the doing, how many changes they imagined, 1 if
/// they just did something without weighing it, 1 if they started from a thing, 1 if they know by now what came of it (2 if they could not tell, as there was nothing to get), how much better than their
/// best that was; then for each change that is kept, the tried one first, how much better than their best they expected it to be, and how much
/// better than that same best they would expect now, and 1 if the god sent it in a dream.
#[no_mangle]
pub extern "C" fn head(which: u32, who: u32) -> usize {
    with(|d| {
        let yes = |v: bool| f32::from(u8::from(v));
        let all = d.world(which).and_then(|w| {
            let (mind, head) = (w.people.minds.person(who)?, w.people.minds.heads.get(&who)?);
            let t = head.thought.as_ref()?;
            let first = [
                head.count as f32,
                t.doing as f32,
                t.many as f32,
                yes(t.blind),
                yes(t.from.is_some()),
                if t.lost { 2.0 } else { yes(t.came.is_some()) },
                t.came.unwrap_or(0.0),
            ];
            let now = |g: &aimpire_core::minds::thought::Glimpse<_>| g.had + mind.brain.guess(t.doing, &g.senses) / UNIT - t.had;
            Some(first.into_iter().chain(t.ideas.iter().flat_map(|g| [g.hope, now(g), yes(g.dreamt)])).collect::<Vec<f32>>())
        });
        d.fill(all.unwrap_or_default())
    })
}

/// What one of those changes would have looked like, in the same order. 99 is the thing they wanted to change.
#[no_mangle]
pub extern "C" fn imagined(which: u32, who: u32, n: usize) -> usize {
    with(|d| {
        let all = d.world(which).and_then(|w| {
            let t = w.people.minds.heads.get(&who)?.thought.as_ref()?;
            Some(picture(if n == 99 { t.from.as_ref()? } else { &t.ideas.get(n)?.thing }))
        });
        d.fill(all.unwrap_or_default())
    })
}

/// What they have understood about a doing. Nothing, or: how often they expect more of the better of two changes (-1 if nothing tells), then three
/// numbers a rule, the surest first: what it is about, how much more they expect of such a change, and how much more it really gives, as
/// `Rule` in `core/src/people/insight.rs` says.
#[no_mangle]
pub extern "C" fn insight(which: u32, who: u32, doing: usize) -> usize {
    with(|d| {
        let all = d.world(which).and_then(|w| w.people.insight(who, doing)).map_or(vec![], |i| {
            let rules = i.rules.iter().flat_map(|r| [r.about as f32, r.thinks, r.is]);
            std::iter::once(i.judges.unwrap_or(-1.0)).chain(rules).collect()
        });
        d.fill(all)
    })
}

/// What a people holds to be so about a doing: how many were asked, then five numbers a rule as `Held` in `core/src/people/insight.rs` says: what it
/// is about, how many think it helps, how many that it spoils things, and for how many of them it really helps or spoils.
#[no_mangle]
pub extern "C" fn science(which: u32, tribe: u8, doing: usize) -> usize {
    with(|d| {
        let all = d.world(which).map_or(vec![], |w| {
            let (asked, held) = w.people.science(tribe, doing);
            let held = held.iter().flat_map(|h| [h.about as u32, h.helps, h.spoils, h.is_helps, h.is_spoils]);
            std::iter::once(asked).chain(held).map(|v| v as f32).collect()
        });
        d.fill(all)
    })
}

/// What somebody is like: curious, playful, stubborn, daring and a follower, each from -1 to 1, then how practised they are at each doing, 0 to 1.
#[no_mangle]
pub extern "C" fn nature(which: u32, who: u32) -> usize {
    with(|d| {
        let all = d.world(which).and_then(|w| w.people.minds.person(who)).map_or(vec![], |p| {
            let n = p.nature;
            [n.curious, n.playful, n.stubborn, n.daring, n.follows].into_iter().chain(p.skill.iter().copied()).collect::<Vec<f32>>()
        });
        d.fill(all)
    })
}
