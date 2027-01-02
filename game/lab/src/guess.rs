//! Do people learn to read their god? One that answers, one that does as many of the same things at any time and to anybody, and one that scolds
//! whoever asks.

use crate::taught::{lands, mean};
use aimpire_core::{
    chance::Chance,
    people::{
        guess::{only, ASKS, FOOD, HARM, KINDS, WATER},
        Body, Goal, What,
    },
    weather::DAY_STEPS,
    Deed, World,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum God {
    Away,
    /// Always the same answer to the same thing: what a ring asks for, praise for a new best thing, healing for whoever is dying, a scolding for
    /// robbing or driving off strangers. Each at most once in half a day.
    Steady,
    /// The very same acts, each at a time drawn by lot and to anybody.
    Fickle,
    /// Scolds whoever begins a ring, as often.
    Stern,
}

/// Steps between two acts of a kind.
const REST: u64 = DAY_STEPS / 2;
/// Every so many steps the guesses are weighed, five seconds.
const LOOK: u64 = 300;

struct Life {
    /// For each look: people, trust, rings begun a day and person since the last look.
    looks: Vec<[f32; 3]>,
    /// Acts seen, guessed right, and how many the commonest kind would have hit, in the first half and in the second.
    told: [[u32; 3]; 2],
    /// Nats a guess: theirs and that of somebody who knows how often each kind of act comes, over each five seconds.
    lost: [f64; 2],
    starved: usize,
    /// What they count on, as cue and kind.
    reckons: Vec<(u8, u8)>,
    /// The step of each act, and which.
    acts: Vec<(u64, u8)>,
    /// The chance of water, food and harm after asking, by the mean of the largest people.
    after: [f32; 3],
    let_down: u32,
    /// How well they read the god by the end, on average.
    reads: f32,
}

fn mm(at: [f32; 2]) -> [i32; 3] {
    [(at[0] * 1000.0) as i32, 0, (at[1] * 1000.0) as i32]
}

/// What the god does: water, food, praise, healing, scolding, for somebody and at a spot.
type Done = (u8, u32, [f32; 2]);

fn does(w: &mut World, (what, who, at): Done) {
    w.act(match what {
        0 => Deed::Rain { at: mm(at) },
        1 => Deed::Grow { at: mm(at) },
        2 => Deed::Praise { who, much: 400 },
        3 => Deed::Heal { who },
        _ => Deed::Praise { who, much: -400 },
    });
}

/// What a god with habits finds to do now.
fn habit(w: &World, god: God, last: &mut [u64; 5]) -> Option<Done> {
    let free = |what: usize| w.step >= last[what] + REST;
    let asks = |b: &&Body| matches!(b.goal, Goal::Rite { led: true, lack: 0 | 1, until, .. } if until < w.step + 240);
    let of = |what: u8, who: u32| w.people.body(who).filter(|_| free(what as usize)).map(|b| (what, who, b.at));
    let ring = w.people.bodies.iter().filter(asks).find_map(|b| {
        let Goal::Rite { lack, .. } = b.goal else { return None };
        of(if god == God::Stern { 4 } else { lack }, b.id)
    });
    if god == God::Stern || ring.is_some() {
        return ring;
    }
    let just = w.people.tales.iter().rev().take_while(|t| t.step + 120 > w.step);
    let found = just.filter_map(|t| match t.what {
        What::Better { who, .. } => of(2, who),
        What::Dealt { who, deed: 3 | 4, .. } => of(4, who),
        _ => None,
    });
    found.last().or_else(|| w.people.bodies.iter().filter(|b| b.strength < 0.3).find_map(|b| of(3, b.id)))
}

/// `does` are the steps of a god without habits, and what it does then, to anybody.
fn live(seed: u64, days: u64, god: God, off: bool, fickle: &[(u64, u8)]) -> Life {
    let mut w = World::new(seed);
    w.people.reads = !off;
    let mut luck = Chance::new(seed, "fickle god", 0);
    let mut life = Life {
        looks: vec![],
        told: [[0; 3]; 2],
        lost: [0.0; 2],
        starved: 0,
        reckons: vec![],
        acts: vec![],
        after: [0.0; 3],
        let_down: 0,
        reads: 0.0,
    };
    let (mut last, mut next) = ([0; 5], 0);
    let (mut asked, mut lived) = (0u32, 0.0f32);
    let sums = |w: &World| {
        let all = |of: fn(&aimpire_core::people::guess::Watch) -> u32| w.people.tribes.iter().map(|t| of(&t.watch)).sum::<u32>();
        [all(|t| t.seen.iter().sum()), all(|t| t.right), all(|t| t.common)]
    };
    // For the rate of each kind, seen so far in each people: how many stretches and in how many of them it came.
    let mut rates = vec![[[0.5f64; 2]; KINDS]; 16];
    let mut guesses: Vec<(usize, [f32; KINDS])> = vec![];
    let mut before: Vec<[u32; KINDS]> = vec![];
    let mut half = [0; 3];
    for step in 1..=days * DAY_STEPS {
        let now = match god {
            God::Away => None,
            God::Fickle => fickle.get(next).filter(|f| f.0 <= step && !w.people.bodies.is_empty()).map(|f| {
                next += 1;
                let b = &w.people.bodies[luck.below(w.people.bodies.len())];
                (f.1, b.id, b.at)
            }),
            _ if step % 60 == 0 => habit(&w, god, &mut last),
            _ => None,
        };
        if let Some(done) = now {
            last[done.0 as usize] = w.step;
            life.acts.push((step, done.0));
            does(&mut w, done);
        }
        w.pass();
        asked += w.people.bodies.iter().filter(|b| matches!(b.goal, Goal::Rite { led: true, began, .. } if began + 1 == w.step)).count() as u32;
        if step % LOOK == 2 {
            let came = |t: usize| {
                let (now, then) = (w.people.tribes[t].watch.seen, before.get(t).copied().unwrap_or_default());
                [0, 1, 2, 3, 4].map(|k| now[k] > then[k])
            };
            for (t, chances) in guesses.drain(..) {
                let came = came(t);
                for k in 0..KINDS {
                    let r = &mut rates[t][k];
                    let base = r[1] / (r[0] + 0.5);
                    let nats = |p: f64| -if came[k] { p.max(1e-4).ln() } else { (1.0 - p).max(1e-4).ln() };
                    if step > days * DAY_STEPS / 4 {
                        life.lost[0] += nats(f64::from(chances[k]));
                        life.lost[1] += nats(base.min(0.95));
                    }
                    r[0] += 1.0;
                    r[1] += f64::from(u8::from(came[k]));
                }
            }
            for t in 0..w.people.tribes.len().min(16) {
                if w.people.bodies.iter().any(|b| b.tribe as usize == t) {
                    // Their chances are for an eighth of a day.
                    let part = LOOK as f32 / (DAY_STEPS / 8) as f32;
                    guesses.push((t, w.people.expects(t as u8, &w.people.tribes[t].watch.now).map(|p| 1.0 - (1.0 - p).powf(part))));
                }
            }
            before = w.people.tribes.iter().map(|t| t.watch.seen).collect();
        }
        lived += w.people.bodies.len() as f32 / DAY_STEPS as f32;
        if step == days * DAY_STEPS / 2 {
            half = sums(&w);
            life.told[0] = half;
        }
        if step % (days * DAY_STEPS / 4) == 0 {
            let many = w.people.bodies.len() as f32;
            life.looks
                .push([many, w.people.bodies.iter().map(|b| b.trust).sum::<f32>() / many.max(1.0), asked as f32 / lived.max(1.0)]);
            (asked, lived) = (0, 0.0);
        }
    }
    let all = sums(&w);
    life.told[1] = [0, 1, 2].map(|n| all[n] - half[n]);
    life.starved = w.people.tales.iter().filter(|t| matches!(t.what, What::Died { how, .. } if (how as usize) < 3)).count();
    life.let_down = w.people.tribes.iter().map(|t| t.watch.let_down).sum();
    life.reads = w.people.bodies.iter().map(|b| w.people.tribes[b.tribe as usize].watch.reads).sum::<f32>() / w.people.bodies.len().max(1) as f32;
    life.reckons = w.people.tribes.iter().flat_map(|t| t.watch.reckons.iter().map(|r| (r.cue, r.kind))).collect();
    let most = (0..w.people.tribes.len())
        .max_by_key(|t| w.people.bodies.iter().filter(|b| b.tribe as usize == *t).count())
        .unwrap_or(0);
    let after = w.people.expects(most as u8, &only(ASKS));
    let food = w.people.expects(most as u8, &only(ASKS + 1));
    life.after = [after[WATER], food[FOOD], after[HARM]];
    life
}

/// With `cost` only what it costs: a land with a steady god, with and without guessing. One nobody touches is the same.
pub fn run(many: u64, days: u64, from: u64, cost: bool) {
    for (god, off) in [(God::Away, false), (God::Steady, false), (God::Steady, true), (God::Fickle, false), (God::Stern, false)] {
        if cost && god != God::Steady {
            continue;
        }
        let all = lands(many, from, |seed| {
            let mut plan = vec![];
            if god == God::Fickle {
                // The same acts as the steady god of this land, each at some other time.
                let mut luck = Chance::new(seed, "fickle times", 0);
                plan = live(seed, days, God::Steady, false, &[])
                    .acts
                    .iter()
                    .map(|a| ((luck.unit() * (days * DAY_STEPS) as f32) as u64, a.1))
                    .collect();
                plan.sort_unstable();
            }
            live(seed, days, god, off, &plan)
        });
        let of = |n: usize, k: usize| mean(&all.iter().map(|l| l.looks[n][k]).collect::<Vec<_>>());
        println!("{god:?}{}", if off { ", nobody guesses" } else { "" });
        for n in 0..4 {
            let (a, b, c) = (of(n, 0), of(n, 1), of(n, 2));
            println!(
                "  day {:3}: alive {:.1} +- {:.1}, trust {:+.2} +- {:.2}, rings a person and day {:.3}",
                (n as u64 + 1) * days / 4,
                a.0,
                a.1,
                b.0,
                b.1,
                c.0
            );
        }
        let acts = all.iter().map(|l| l.acts.len()).sum::<usize>();
        println!("  died of want in each land {:?}", all.iter().map(|l| l.starved).collect::<Vec<_>>());
        println!("  died of want {}, acts {}", all.iter().map(|l| l.starved).sum::<usize>(), acts);
        if off {
            continue;
        }
        for (h, name) in ["first", "second"].iter().enumerate() {
            let t = [0, 1, 2].map(|n| all.iter().map(|l| l.told[h][n]).sum::<u32>());
            println!("  {name} half: {} acts seen, they named {}, the commonest would have named {}", t[0], t[1], t[2]);
        }
        let lost = [0, 1].map(|n| all.iter().map(|l| l.lost[n]).sum::<f64>());
        println!("  missed by {:.0} nats, somebody who knows only the rates by {:.0}", lost[0], lost[1]);
        let after = [0, 1, 2].map(|n| mean(&all.iter().map(|l| l.after[n]).collect::<Vec<_>>()).0);
        println!(
            "  asked for, they expect water {:.2}, food {:.2}, harm {:.2}; let down {}",
            after[0],
            after[1],
            after[2],
            all.iter().map(|l| l.let_down).sum::<u32>()
        );
        let mut count = std::collections::BTreeMap::new();
        all.iter().flat_map(|l| &l.reckons).for_each(|r| *count.entry(*r).or_insert(0) += 1);
        println!("  read the god {:.2} by the end", mean(&all.iter().map(|l| l.reads).collect::<Vec<_>>()).0);
        println!("  count on (cue, kind): {count:?}");
    }
}
