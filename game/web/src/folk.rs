//! The people, for the page: where they are, what they hold and why, what is worth telling, and what a tribe has.

use crate::with;
use aimpire_core::{
    craft::Thing,
    deed::Deed,
    land::SIDE,
    minds::person::Source,
    people::{ground::cell, Busy, Goal, How, People, What},
};

/// Sixteen numbers a person: number, tribe, x and z in metres, age in days, 0 thinking 1 walking 2 doing 3 running away 4 going to look at a gift, 5 making moves, 6 going to where others live, the doing (20 more if it is an
/// urge, -1 for none), strength, the lack of water, food and warmth, 1 if it is carried,
/// 1 if they are doing it where the land gives nothing for it, such as fishing on dry ground, their trust in the god from -1 to 1,
/// the fat they live on when there is nothing to eat, in days, and how tall and broad they are, 1 as usual.
#[no_mangle]
pub extern "C" fn folk(which: u32) -> usize {
    with(|d| {
        let all: Vec<f32> = d.world(which).map_or(vec![], |w| {
            let row = |b: &aimpire_core::people::Body| {
                let (state, then) = match &b.goal {
                    Goal::Think => (0.0, None),
                    Goal::Walk { then, .. } => (1.0, Some(then)),
                    Goal::Do { then, .. } => (2.0, Some(then)),
                    Goal::Flee { .. } => (3.0, None),
                    Goal::Look { .. } => (4.0, None),
                    Goal::Rite { .. } => (5.0, None),
                    Goal::Trip { .. } => (7.0, None),
                    Goal::Visit { .. } => (6.0, None),
                    Goal::Adrift { .. } => (8.0, None),
                };
                // Whoever is hungry goes to what was put by, if there is some. The page shows that as a doing of its own, 30.
                let eats = matches!(&b.goal, Goal::Walk { cell, then: Busy::Urge(1), .. } | Goal::Do { cell, then: Busy::Urge(1), .. } if w.people.stores.at(*cell).is_some());
                let doing = if eats {
                    30.0
                } else {
                    then.map_or(-1.0, |t| t.doing() as f32 + if matches!(t, Busy::Urge(_)) { 20.0 } else { 0.0 })
                };
                let lost = !eats && matches!(&b.goal, Goal::Do { cell, then, .. } if w.people.ground.gives(&w.land, *cell, then.doing()) <= 0.0);
                let carried = f32::from(u8::from(People::is_carried(b, w.step)));
                [
                    b.id as f32,
                    f32::from(b.tribe),
                    b.at[0],
                    b.at[1],
                    b.days(w.step) as f32,
                    state,
                    doing,
                    b.strength,
                    b.wants[0],
                    b.wants[1],
                    b.wants[2],
                    carried,
                    f32::from(u8::from(lost)),
                    b.trust,
                    b.fat,
                    b.build,
                ]
            };
            w.people.bodies.iter().flat_map(row).collect()
        });
        d.fill(all)
    })
}

/// How many stuffs; for each its twelve blocks, how cooked and how foul it is and which lying stuffs went into it; then 121 cells with the
/// number of their stuff, 0 for none. Row 0 is the ground.
pub(crate) fn picture(thing: &Thing) -> Vec<f32> {
    let kind = |k: &aimpire_core::craft::Kind| {
        let of = k.lump.of.iter().map(|v| *v as f32);
        of.chain([k.lump.cooked as f32, k.lump.foul as f32, k.from as f32]).collect::<Vec<_>>()
    };
    let kinds = thing.kinds.iter().flat_map(kind);
    std::iter::once(thing.kinds.len() as f32).chain(kinds).chain(thing.stuff.iter().map(|s| f32::from(*s))).collect()
}

/// What somebody holds: what they are busy with, or else what they used last.
#[no_mangle]
pub extern "C" fn holds(which: u32, who: u32) -> usize {
    with(|d| {
        let all = d.world(which).and_then(|w| w.people.body(who)).map_or(vec![], |b| match &b.goal {
            Goal::Walk { then: Busy::Try(plan), .. } | Goal::Do { then: Busy::Try(plan), .. } => picture(&plan.thing),
            Goal::Walk { .. } | Goal::Do { .. } => vec![],
            Goal::Rite { .. } | Goal::Trip { .. } => vec![],
            Goal::Adrift { thing, .. } => picture(thing),
            Goal::Think | Goal::Flee { .. } | Goal::Look { .. } | Goal::Visit { .. } => b.last.as_ref().map_or(vec![], |l| picture(&l.1)),
        });
        d.fill(all)
    })
}

/// Which work somebody uses right now or is changing, and 1 if they change it. Nothing if they begin from nothing.
#[no_mangle]
pub extern "C" fn uses(which: u32, who: u32) -> usize {
    with(|d| {
        let all = d.world(which).and_then(|w| w.people.body(who)).map_or(vec![], |b| match &b.goal {
            Goal::Walk { then: Busy::Try(plan), .. } | Goal::Do { then: Busy::Try(plan), .. } => plan.from.as_ref().map_or(vec![], |k| vec![k.work as f32, f32::from(u8::from(plan.changed()))]),
            _ => vec![],
        });
        d.fill(all)
    })
}

/// What somebody tried last, also when it failed. This is what praise and scolding land on.
#[no_mangle]
pub extern "C" fn made(which: u32, who: u32) -> usize {
    with(|d| {
        let all = d.world(which).and_then(|w| w.people.body(who)?.last.as_ref()).map_or(vec![], |l| picture(&l.1));
        d.fill(all)
    })
}

/// The best thing anyone alive in a tribe has for a doing, after its number.
#[no_mangle]
pub extern "C" fn best(which: u32, tribe: u32, doing: usize) -> usize {
    with(|d| {
        let all = d
            .world(which)
            .and_then(|w| w.people.best(tribe as u8, doing).map(|(n, work)| [vec![n as f32], picture(&work.thing)].concat()));
        d.fill(all.unwrap_or_default())
    })
}

/// The last thing somebody tried and why. Eighteen numbers, or nothing: the step, the doing, 1 if they changed something, the work it grew from,
/// who showed that (one more, 0 for nobody), whim, need, puzzled, liking, whose liking (0 nobody, 1 the god, else two more than the person),
/// what it gave in water, food and warmth, how much better it was than what they had, how much they like the doing now, how many watched,
/// 1 if it is, or grew from, something the god had praised before, and the number of the work.
#[no_mangle]
pub extern "C" fn why(which: u32, who: u32) -> usize {
    with(|d| {
        let all = d.world(which).and_then(|w| {
            let (t, _) = w.people.body(who)?.last.as_ref()?;
            let mind = w.people.minds.person(who)?;
            let whose = |s: Option<Source>| match s {
                None => 0.0,
                Some(Source::God) => 1.0,
                Some(Source::Person(p)) => p as f32 + 2.0,
            };
            Some([
                t.step as f32,
                t.doing as f32,
                f32::from(u8::from(t.changed)),
                t.from.unwrap_or(0) as f32,
                t.shown_by.map_or(0.0, |p| p as f32 + 1.0),
                f32::from(u8::from(t.why.whim)),
                t.why.need,
                t.why.puzzled,
                t.why.liking,
                whose(t.liking_from),
                t.gave[0],
                t.gave[1],
                t.gave[2],
                t.better,
                mind.likes[t.doing].much,
                mind.last.as_ref().map_or(0.0, |l| l.watched_by.len() as f32),
                f32::from(u8::from(t.treasured)),
                t.work as f32,
                t.why.belief,
            ])
        });
        d.fill(all.into_iter().flatten())
    })
}

/// What was worth telling, oldest first, seven numbers each: the day since the first, the tribe, what (0 born, 1 died, 2 did better, 3 met,
/// 4 moved, 5 gone, 6 lit a fire, 7 the last fire went out, 8 brought down an animal, 9 left another people, 10 ate what was put by for the first time, 11 did something to a stranger, 12 stands otherwise to another people than before, 13 took on a custom, 14 made something of the dark sun, 15 took on a word of others, 16 fetched a piece of a star, 23 was carried out to sea, 24 washed ashore where no way leads home), who, with what (the parent, the cause of death, the doing, 1 for rubbed, the people they left, or who had put it there), the work or how many left, and 1 if the god's hand was behind it.
#[no_mangle]
pub extern "C" fn tales(which: u32) -> usize {
    with(|d| {
        let row = |t: &aimpire_core::people::Tale| {
            let (what, who, with) = match t.what {
                What::Born { who, parent } => (0, who, parent),
                What::Died { who, how, .. } => (
                    1,
                    who,
                    match how {
                        How::Thirst => 0,
                        How::Hunger => 1,
                        How::Cold => 2,
                        How::Age => 3,
                        How::Struck => 4,
                        How::Fell => 5,
                        How::Mauled => 6,
                        How::Fought => 7,
                    },
                ),
                What::Better { who, doing, .. } => (2, who, u32::from(doing)),
                What::Met { other } => (3, 0, u32::from(other)),
                What::Moved { lack } => (4, 0, u32::from(lack)),
                What::Gone => (5, 0, 0),
                What::Lit { who, rubbed } => (6, who, u32::from(rubbed)),
                What::Dark => (7, 0, 0),
                What::Caught { who, kind } => (8, who, u32::from(kind)),
                What::Left { from, who, .. } => (9, who, u32::from(from)),
                What::Kept { who, maker } => (10, who, maker),
                What::Voice { who } => (17, who, 0),
                What::Loan { other, doing, .. } => (15, 0, u32::from(other) * 32 + u32::from(doing)),
                // Friends who cool off are another story than enemies who do.
                What::Mood { other, was, now } => (12, 0, u32::from(other) * 8 + if now == 0 && was > 0 { 3 } else { (now + 1) as u32 }),
                What::Dealt { who, other, deed, won, star } => (11, who, u32::from(other) * 16 + crate::bonds::told(deed, won, star)),
                // A doing, or 16 and up for another people; 32 more if it was a blessing.
                What::Omen { who, cause, good, .. } => (14, who, crate::omens::cause(cause) + if good { 32 } else { 0 }),
                What::Woke => (18, 0, 0),
                // One more than the people they have it from, or 0.
                What::Creed { who, from, .. } => (19, who, from.map_or(0, |f| u32::from(f) + 1)),
                What::Lapsed { .. } => (20, 0, 0),
                // What goes on, and sixteen for each kind of act, as in `core/src/people/guess.rs`.
                What::Reckons { who, cue, kind } => (21, who, u32::from(kind) * 16 + u32::from(cue)),
                What::Doubts { cue, kind } => (22, 0, u32::from(kind) * 16 + u32::from(cue)),
                // One more than whom it befell, or 0, and the act by its place in `signs.rs`.
                What::Legend { on, act, .. } => (25, on.map_or(0, |o| o + 1), act as u32),
                // What it is a name for, as `names` counts it, and the two sounds.
                What::Named { topic, .. } => (26, 0, crate::names::number(topic)),
                What::Custom { who, lack, .. } => (13, who, u32::from(lack)),
                What::Adrift { who } => (23, who, 0),
                // The people they come from, and in the work five yes or no: see `SHORE` in `page/world.js`.
                What::Ashore { who, from, .. } => (24, who, u32::from(from)),
                What::Fetched { who, left } => (16, who, u32::from(left)),
            };
            let work = match t.what {
                What::Better { work, .. } => work,
                What::Creed { name, .. } | What::Lapsed { name, .. } => u32::from(name),
                What::Loan { sound, .. } => u32::from(sound),
                What::Named { name, .. } => u32::from(name[0]) * 3600 + u32::from(name[1]),
                What::Left { many, .. } => u32::from(many),
                What::Legend { day, .. } => day,
                What::Ashore {
                    first, beyond, others, before, back, ..
                } => [first, beyond, others, before, back].iter().rev().fold(0, |all, yes| all * 2 + u32::from(*yes)),
                What::Custom { moves, .. } => moves.iter().fold(0, |all, m| all * 7 + u32::from(*m)),
                What::Omen { many, of, .. } => u32::from(many) * 256 + u32::from(of),
                _ => 0,
            };
            let god = matches!(t.what, What::Died { god: true, .. } | What::Lapsed { god: true, .. });
            let day = (t.step / aimpire_core::weather::DAY_STEPS) as f32;
            [day, f32::from(t.tribe), what as f32, who as f32, with as f32, work as f32, f32::from(u8::from(god))]
        };
        let all: Vec<f32> = d.world(which).map_or(vec![], |w| w.people.tales.iter().flat_map(row).collect());
        d.fill(all)
    })
}

/// What stands on the land, ten numbers each: its number, its place along x and z, the doing it was left from, how long it has become,
/// the days since
/// somebody first built there, the metres along x and z from one length to the next, the people that did most of it, and how often
/// somebody put something on.
#[no_mangle]
pub extern "C" fn standing(which: u32) -> usize {
    with(|d| {
        let all: Vec<f32> = d.world(which).map_or(vec![], |w| {
            let one = |s: &aimpire_core::marks::Standing| {
                let most = (0..s.by.len()).rev().max_by_key(|t| s.by[*t]).unwrap_or(0);
                let all = s.by.iter().sum::<u32>();
                [s.id as f32, s.at[0], s.at[1], f32::from(s.doing), s.long, s.since as f32, s.step[0], s.step[1], most as f32, all as f32]
            };
            w.land.marks.standing.iter().flat_map(one).collect()
        });
        d.fill(all)
    })
}

/// What one of them looks like today.
#[no_mangle]
pub extern "C" fn stands(which: u32, id: u32) -> usize {
    with(|d| {
        let all = d.world(which).and_then(|w| w.land.marks.standing.iter().find(|s| s.id == id)).map_or(vec![], |s| picture(&s.thing));
        d.fill(all)
    })
}

/// Who wears something, three numbers each: the person, a number that changes with what it looks like, and how warm it keeps.
#[no_mangle]
pub extern "C" fn dressed(which: u32) -> usize {
    with(|d| {
        let all: Vec<f32> = d.world(which).map_or(vec![], |w| {
            let worn = |b: &aimpire_core::people::Body| {
                let worn = b.worn.as_ref()?;
                Some([b.id as f32, (aimpire_core::craft::looks(&worn.thing) & 0xff_ffff) as f32, worn.warm])
            };
            w.people.bodies.iter().filter_map(worn).flatten().collect()
        });
        d.fill(all)
    })
}

/// What somebody has around the shoulders.
#[no_mangle]
pub extern "C" fn wears(which: u32, who: u32) -> usize {
    with(|d| {
        let all = d.world(which).and_then(|w| w.people.body(who)?.worn.as_ref()).map_or(vec![], |worn| picture(&worn.thing));
        d.fill(all)
    })
}

/// Where each tribe lives: x and z in metres.
#[no_mangle]
pub extern "C" fn homes(which: u32) -> usize {
    with(|d| {
        let all: Vec<f32> = d.world(which).map_or(vec![], |w| w.people.tribes.iter().flat_map(|t| t.home).collect());
        d.fill(all)
    })
}

/// For each tribe 1 if its home is on the shore across the sea, and after those 1 for every cell of the land that is.
#[no_mangle]
pub extern "C" fn across(which: u32) -> usize {
    with(|d| {
        let all: Vec<f32> = d.world(which).map_or(vec![], |w| {
            let l = &w.land.island;
            let homes = w.people.tribes.iter().map(|t| cell(t.home));
            homes.chain(0..SIDE * SIDE).map(|i| f32::from(u8::from(l.beyond(i)))).collect()
        });
        d.fill(all)
    })
}

/// Praise somebody for what they did last, or scold them: from 1000 to -1000.
#[no_mangle]
pub extern "C" fn praise(who: u32, much: i32) {
    with(|d| {
        if let Some(w) = &mut d.played {
            w.act(Deed::Praise { who, much });
        }
    });
}

/// 1 if new peoples can wake up here, because nobody is left and there is room for more in its history.
#[no_mangle]
pub extern "C" fn wakes(which: u32) -> u32 {
    with(|d| d.world(which).is_some_and(|w| w.people.can_wake()).into())
}

/// What outlasted each people that is gone, three numbers each: the people, the work and the doing. The best first.
#[no_mangle]
pub extern "C" fn legacy(which: u32) -> usize {
    with(|d| {
        let all = d.world(which).map_or(vec![], |w| {
            let of = |(t, people): (usize, &aimpire_core::people::Tribe)| people.legacy.iter().flat_map(|l| [t as f32, l.0 as f32, f32::from(l.1)]).collect::<Vec<_>>();
            w.people.tribes.iter().enumerate().flat_map(of).collect()
        });
        d.fill(all)
    })
}
