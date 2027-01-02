//! Does what a god did in the first year still matter after three, when nobody is left who saw it? Two gods each do the same number of things in
//! the first year, one kind and one harsh, and then never come back.

use crate::taught::{lands, mean};
use aimpire_core::{
    chance::Chance,
    people::{
        ground,
        legends::{Doer, Hero},
        What,
    },
    weather::DAY_STEPS,
    Deed, World,
};

const YEAR: u64 = 120;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum God {
    Away,
    Kind,
    Harsh,
    /// Harsh in the first year, and back in the third, kind.
    Sorry,
}

#[derive(Default)]
struct Life {
    /// For each look: trust, people, deeds still told, and the share of people who tell any.
    looks: Vec<[f32; 4]>,
    starved: usize,
    killed: usize,
    legends: usize,
    /// Versions told at the end by most of a people: how many, and how many of them have the doer, the hero, the meaning wrong.
    wrong: [usize; 4],
    oldest: f32,
    /// Deeds told by two peoples each, and how many of those alike: with the sea between the two, and on one land.
    pairs: [[usize; 2]; 2],
}

fn live(seed: u64, years: u64, god: God, tells: bool) -> Life {
    let mut w = World::new(seed);
    w.people.tells = tells;
    let mut luck = Chance::new(seed, "first year", 0);
    let mut life = Life::default();
    for step in 1..=years * YEAR * DAY_STEPS {
        // One thing in two days: healing or plants, hard words or lightning a few steps away.
        let now = match god {
            God::Sorry if step > 2 * YEAR * DAY_STEPS => God::Kind,
            God::Sorry if step <= YEAR * DAY_STEPS => God::Harsh,
            _ if step <= YEAR * DAY_STEPS => god,
            _ => God::Away,
        };
        if now != God::Away && step % (DAY_STEPS * 2) == 4000 && !w.people.bodies.is_empty() {
            let b = &w.people.bodies[luck.below(w.people.bodies.len())];
            let (who, at) = (b.id, b.at);
            let near = [((at[0] + 7.0) * 1000.0) as i32, 0, (at[1] * 1000.0) as i32];
            w.act(match (now, luck.unit() < 0.5) {
                (God::Kind, true) => Deed::Heal { who },
                (God::Kind, _) => Deed::Grow { at: near },
                (_, true) => Deed::Praise { who, much: -800 },
                _ => Deed::Bolt { at: near },
            });
        }
        w.pass();
        if step % (YEAR / 2 * DAY_STEPS) == 0 {
            let many = w.people.bodies.len().max(1) as f32;
            let tell = w.people.bodies.iter().filter(|b| !b.stories.is_empty()).count() as f32;
            life.looks.push([
                w.people.bodies.iter().map(|b| b.trust).sum::<f32>() / many,
                w.people.bodies.len() as f32,
                w.people.truths.len() as f32,
                tell / many,
            ]);
        }
    }
    let died = |ok: fn(usize) -> bool| w.people.tales.iter().filter(|t| matches!(t.what, What::Died { how, .. } if ok(how as usize))).count();
    (life.starved, life.killed) = (died(|h| h < 3), died(|h| h == 4));
    life.legends = w.people.tales.iter().filter(|t| matches!(t.what, What::Legend { .. })).count();
    for t in &w.people.truths {
        life.oldest = life.oldest.max((w.step - t.step) as f32 / DAY_STEPS as f32);
        let side = |t: u8| w.land.island.beyond(ground::cell(w.people.tribes[t as usize].home));
        let tell: Vec<_> = (0..w.people.tribes.len() as u8).filter_map(|p| Some((p, w.people.version(p, t.id).filter(|v| v.2 > 2)?.0))).collect();
        for (n, a) in tell.iter().enumerate() {
            for b in &tell[..n] {
                let of = &mut life.pairs[usize::from(side(a.0) == side(b.0))];
                *of = [of[0] + 1, of[1] + usize::from(a.1.same(b.1))];
            }
        }
        for tribe in 0..w.people.tribes.len() as u8 {
            let Some((s, ..)) = w.people.version(tribe, t.id).filter(|v| v.2 > 2) else { continue };
            let hero = t.on.map_or(Hero::Land, Hero::Somebody);
            for (n, bad) in [true, s.doer != Doer::God, s.hero != hero, t.doing.is_some() && s.about != t.doing].into_iter().enumerate() {
                life.wrong[n] += usize::from(bad);
            }
        }
    }
    life
}

/// With `on` or `off` only the harsh god, in lands where they tell stories or don't: for what it costs. With `kind` only the kind one.
pub fn run(many: u64, years: u64, from: u64, cost: Option<&str>) {
    let off = cost == Some("off");
    for (god, tells) in [(God::Kind, !off), (God::Harsh, !off), (God::Sorry, !off)] {
        let only = if cost == Some("kind") { God::Kind } else { God::Harsh };
        if cost.is_some() && god != only {
            continue;
        }
        let all = lands(many, from, |seed| live(seed, years, god, tells));
        println!("{god:?}{}", if tells { "" } else { ", nobody tells" });
        for n in 0..all[0].looks.len() {
            let of = |k: usize| mean(&all.iter().map(|l| l.looks[n][k]).collect::<Vec<_>>());
            let (t, a, s, h) = (of(0), of(1), of(2), of(3));
            println!(
                "  day {:3}: trust {:+.2} +- {:.2}, alive {:.1} +- {:.1}, deeds told {:.1}, {:.0}% tell one",
                (n as u64 + 1) * YEAR / 2,
                t.0,
                t.1,
                a.0,
                a.1,
                s.0,
                100.0 * h.0
            );
        }
        let sum = |of: fn(&Life) -> usize| all.iter().map(of).sum::<usize>();
        println!(
            "  died of want {}, of blows {}; legends {}; oldest {:?}",
            sum(|l| l.starved),
            sum(|l| l.killed),
            sum(|l| l.legends),
            all.iter().map(|l| l.oldest as u32).collect::<Vec<_>>()
        );
        println!("  died of want in each land {:?}", all.iter().map(|l| l.starved).collect::<Vec<_>>());
        let w = [0, 1, 2, 3].map(|n| all.iter().map(|l| l.wrong[n]).sum::<usize>());
        let p = |far: usize, n: usize| all.iter().map(|l| l.pairs[far][n]).sum::<usize>();
        println!("  told by two peoples alike: {} of {} with the sea between, {} of {} on one land", p(0, 1), p(0, 0), p(1, 1), p(1, 0));
        println!("  versions at the end {}, wrong about who did it {}, to whom {}, over what {}", w[0], w[1], w[2], w[3]);
    }
}
