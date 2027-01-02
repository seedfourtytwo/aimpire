//! Do customs of a people take root in a spot, and how long do they last? Nobody touches the land, or a god answers, or a god breaks them.

use crate::taught::{lands, mean};
use aimpire_core::{
    people::{creed::HOLDS, Goal, How, What},
    weather::DAY_STEPS,
    Deed, World,
};
use std::collections::BTreeMap;

#[derive(Clone, Copy, PartialEq)]
enum God {
    Away,
    /// Rain once a day at most, on whoever makes moves for water.
    Answers,
    /// Lightning on the spot of every people that has one, once in five days.
    Breaks,
    /// Nothing takes root, in the same land and where the god rains as above.
    Off,
    RainsOff,
}

/// One creed in one people: the day it came, the day it went, and whether whoever began it was dead by then.
struct Held {
    from: u64,
    to: Option<u64>,
    outlived: bool,
    had_from: bool,
}

struct Life {
    all: Vec<Held>,
    /// For each look: peoples of four or more, those with a creed, people, and people who hold to any.
    looks: Vec<[f32; 4]>,
    peoples: usize,
    /// Peoples that were seen on two looks or more in a row, a month each at least, and those of them that never had one.
    stayed: [usize; 2],
    died: [usize; 4],
    roots: usize,
    stones: u32,
    lapsed: [u32; 2],
}

fn act(w: &mut World, god: God, last: &mut u64) {
    let mm = |at: [f32; 2]| [(at[0] * 1000.0) as i32, 0, (at[1] * 1000.0) as i32];
    if matches!(god, God::Answers | God::RainsOff) && w.step > *last + DAY_STEPS {
        let begs = w
            .people
            .bodies
            .iter()
            .find(|b| matches!(b.goal, Goal::Rite { led: true, lack: 0, until, .. } if until < w.step + 240))
            .map(|b| b.at);
        if let Some(at) = begs {
            *last = w.step;
            w.act(Deed::Rain { at: mm(at) });
        }
    }
    if god == God::Breaks && w.step.is_multiple_of(DAY_STEPS * 5) {
        for t in 0..w.people.tribes.len() {
            let Some(root) = w.people.tribes[t].creed.as_ref().map(|c| c.root) else { continue };
            let spot = w.people.bodies.iter().filter_map(|b| b.creed.as_ref()).find(|c| c.root == root).map(|c| c.at);
            if let Some(at) = spot {
                let at = mm(at);
                w.act(Deed::Bolt { at });
            }
        }
    }
}

fn live(seed: u64, days: u64, every: u64, god: God) -> Life {
    let mut w = World::new(seed);
    w.people.creeds = !matches!(god, God::Off | God::RainsOff);
    let (mut now, mut all, mut looks, mut last) = (BTreeMap::new(), vec![], vec![], 0);
    let mut stays = [0u32; aimpire_core::people::bonds::PEOPLES];
    for step in 1..=days * DAY_STEPS {
        act(&mut w, god, &mut last);
        w.pass();
        if step % DAY_STEPS != 1 {
            continue;
        }
        let day = step / DAY_STEPS;
        (0..w.people.tribes.len()).for_each(|t| stays[t] += u32::from(w.people.bodies.iter().filter(|b| b.tribe as usize == t).count() >= 4));
        for t in 0..w.people.tribes.len() {
            let has = w.people.tribes[t].creed.as_ref().map(|c| c.root);
            let had: Option<(u64, u32)> = now.get(&t).map(|n: &((u64, u32), usize)| n.0);
            if has == had {
                if let Some((root, n)) = now.get(&t) {
                    let held: &mut Held = &mut all[*n];
                    held.outlived |= w.people.body(root.1).is_none();
                }
                continue;
            }
            if let Some((_, n)) = now.remove(&t) {
                all[n].to = Some(day);
            }
            if let Some(root) = has {
                now.insert(t, (root, all.len()));
                let had_from = w
                    .people
                    .tales
                    .iter()
                    .rev()
                    .take(60)
                    .any(|x| x.tribe as usize == t && matches!(x.what, What::Creed { from: Some(_), .. }));
                all.push(Held {
                    from: day,
                    to: None,
                    outlived: false,
                    had_from,
                });
            }
        }
        if day > 0 && day.is_multiple_of(every) {
            let size = |t: usize| w.people.bodies.iter().filter(|b| b.tribe as usize == t).count();
            let big: Vec<usize> = (0..w.people.tribes.len()).filter(|t| size(*t) >= 4).collect();
            let with = big.iter().filter(|t| w.people.tribes[**t].creed.is_some()).count();
            let hold = w.people.bodies.iter().filter(|b| b.creed.as_ref().is_some_and(|c| c.deep > HOLDS)).count();
            looks.push([big.len() as f32, with as f32, w.people.bodies.len() as f32, hold as f32]);
        }
    }
    let ever = |t: usize, what: fn(&What) -> bool| w.people.tales.iter().any(|x| x.tribe as usize == t && what(&x.what));
    let stayed: Vec<usize> = (0..w.people.tribes.len()).filter(|t| stays[*t] >= 30).collect();
    let never = stayed.iter().filter(|t| !ever(**t, |w| matches!(w, What::Creed { .. }))).count();
    let by = |k: How| w.people.tales.iter().filter(|t| matches!(t.what, What::Died { how, .. } if how == k)).count();
    let lapsed = [false, true].map(|g| w.people.tales.iter().filter(|t| matches!(t.what, What::Lapsed { god, .. } if god == g)).count() as u32);
    Life {
        all,
        looks,
        peoples: w.people.tribes.len(),
        stayed: [stayed.len(), never],
        died: [How::Thirst, How::Hunger, How::Cold, How::Struck].map(by),
        roots: w.people.cairns.len(),
        stones: w.people.cairns.iter().map(|c| c.stones).max().unwrap_or(0),
        lapsed,
    }
}

pub fn run(many: u64, days: u64, from: u64, god: Option<&str>) {
    let god = match god {
        Some("rain") => God::Answers,
        Some("strike") => God::Breaks,
        Some("off") => God::Off,
        Some("rainoff") => God::RainsOff,
        _ => God::Away,
    };
    let every = (days / 4).max(1);
    let lives = lands(many, from, |seed| live(seed, days, every, god));
    for l in &lives {
        let one = |h: &Held| {
            format!(
                "{}-{}{}{}",
                h.from,
                h.to.map_or("now".into(), |t| t.to_string()),
                if h.outlived { " outlived" } else { "" },
                if h.had_from { " from others" } else { "" }
            )
        };
        println!(
            "  {} peoples, had {}: {}; {} heaps, highest {}",
            l.peoples,
            l.all.len(),
            l.all.iter().map(one).collect::<Vec<_>>().join(", "),
            l.roots,
            l.stones
        );
    }
    for n in 0..lives[0].looks.len() {
        let of = |k: usize| mean(&lives.iter().map(|l| l.looks[n][k]).collect::<Vec<_>>());
        let sum = |k: usize| lives.iter().map(|l| l.looks[n][k]).sum::<f32>();
        println!(
            "day {:3}: {:.0} of {:.0} peoples of four or more have one, {:.0}% of people hold to one, alive {:.1} +- {:.1}",
            (n as u64 + 1) * every,
            sum(1),
            sum(0),
            100.0 * sum(3) / sum(2).max(1.0),
            of(2).0,
            of(2).1
        );
    }
    let add = |of: fn(&Life) -> usize| lives.iter().map(of).sum::<usize>();
    println!("{} peoples of four or more stayed a month, {} of them never had one", add(|l| l.stayed[0]), add(|l| l.stayed[1]));
    println!(
        "died of thirst {}, hunger {}, cold {}, blows {}",
        add(|l| l.died[0]),
        add(|l| l.died[1]),
        add(|l| l.died[2]),
        add(|l| l.died[3])
    );
    let all: Vec<&Held> = lives.iter().flat_map(|l| &l.all).collect();
    let mut spans: Vec<u64> = all.iter().map(|h| h.to.unwrap_or(days) - h.from).collect();
    spans.sort_unstable();
    println!(
        "{} in all, {} ended ({} after the god did harm), half lasted over {} days, the longest {}; {} outlived who began them, {} came from others; {} of {} lands without any",
        all.len(),
        lives.iter().map(|l| l.lapsed[0] + l.lapsed[1]).sum::<u32>(),
        lives.iter().map(|l| l.lapsed[1]).sum::<u32>(),
        spans.get(spans.len() / 2).unwrap_or(&0),
        spans.last().unwrap_or(&0),
        all.iter().filter(|h| h.outlived).count(),
        all.iter().filter(|h| h.had_from).count(),
        lives.iter().filter(|l| l.all.is_empty()).count(),
        lives.len()
    );
}
