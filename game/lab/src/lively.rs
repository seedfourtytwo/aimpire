//! How lively is a land without a god? What people invent, how deep the lines behind it go, how far two peoples differ, whether skills last
//! longer than a life, and how many are alive.

use aimpire_core::{craft::doings::DOINGS, weather::DAY_STEPS, World};
use std::collections::BTreeSet;

/// The days on which everything is counted.
const DAYS: [u64; 4] = [30, 60, 118, 240];
const NAMES: [&str; 17] = [
    "people alive",
    "peoples alive",
    "different things ever tried",
    "inventions: better than all they had",
    "steps behind the best things, mean",
    "steps behind the best thing, most",
    "best of each people, over all doings",
    "best of each person, over all doings",
    "% who can fish",
    "% who burn",
    "% who wear",
    "% who keep food",
    "% of days spent differently",
    "% dressed now",
    "stores with food",
    "% of best things shaped with another",
    "different works used as tools",
];

fn land(seed: u64) -> Vec<[f32; 17]> {
    let mut w = World::new(seed * 7919 + 1);
    let (mut out, mut things, mut better) = (vec![], BTreeSet::new(), 0.0);
    let mut did = vec![[0.0f32; DOINGS]; 8];
    for day in 0..DAYS[3] {
        for _ in 0..DAY_STEPS {
            let now = w.step;
            w.pass();
            for (tried, thing) in w.people.bodies.iter().filter_map(|b| b.last.as_ref()).filter(|l| l.0.step == now) {
                if tried.changed {
                    things.insert((tried.doing, aimpire_core::craft::looks(thing)));
                    better += f32::from(u8::from(tried.better > 0.1));
                }
                if let Some(b) = w.people.body(tried.who) {
                    did[b.tribe as usize][tried.doing] += 1.0;
                }
            }
        }
        if DAYS.contains(&(day + 1)) {
            out.push(count(&w, things.len() as f32, better, &did));
        }
        // Days spent differently are judged by the last twenty or so.
        did.iter_mut().flatten().for_each(|d| *d *= 0.95);
    }
    out
}

fn count(w: &World, things: f32, better: f32, did: &[[f32; DOINGS]]) -> [f32; 17] {
    let minds = &w.people.minds;
    let many = minds.people.len().max(1) as f32;
    let of: Vec<usize> = (0..w.people.tribes.len()).filter(|t| w.people.bodies.iter().any(|b| b.tribe as usize == *t)).collect();
    let share = |ds: &[usize]| {
        let can = |p: &&aimpire_core::minds::person::Person| ds.iter().any(|d| p.best(*d) >= 0.8);
        100.0 * minds.people.iter().filter(can).count() as f32 / many
    };
    let (mut lines, mut best, mut shaped, mut tools) = (vec![], 0.0, 0.0, BTreeSet::new());
    for t in &of {
        let own: Vec<_> = w.people.bodies.iter().filter(|b| b.tribe as usize == *t).filter_map(|b| minds.person(b.id)).collect();
        for d in 0..DOINGS {
            let most = own.iter().filter_map(|p| p.known[d].first()).max_by(|a, b| a.worth().total_cmp(&b.worth()));
            if let Some(k) = most {
                best += k.worth() / of.len() as f32;
                let line = minds.line(k.work);
                shaped += f32::from(u8::from(line.iter().any(|w| w.1.with.is_some())));
                tools.extend(line.iter().filter_map(|w| w.1.with));
                lines.push(line.len() as f32);
            }
        }
    }
    let unlike = |a: &[f32; DOINGS], b: &[f32; DOINGS]| {
        let (x, y) = (a.iter().sum::<f32>().max(1.0), b.iter().sum::<f32>().max(1.0));
        a.iter().zip(b).map(|(p, q)| (p / x - q / y).abs()).sum::<f32>() * 50.0
    };
    let pairs: Vec<f32> = of
        .iter()
        .flat_map(|a| of.iter().filter(move |b| *b > a).map(move |b| (*a, *b)))
        .map(|(a, b)| unlike(&did[a], &did[b]))
        .collect();
    let mean = |v: &[f32]| v.iter().sum::<f32>() / v.len().max(1) as f32;
    [
        w.people.bodies.len() as f32,
        of.len() as f32,
        things,
        better,
        mean(&lines),
        lines.iter().copied().fold(0.0, f32::max),
        best,
        minds.people.iter().map(|p| (0..DOINGS).map(|d| p.best(d)).sum::<f32>()).sum::<f32>() / many,
        share(&[2, 6]),
        share(&[8]),
        share(&[9]),
        share(&[10]),
        mean(&pairs),
        100.0 * w.people.bodies.iter().filter(|b| b.worn.is_some()).count() as f32 / many,
        w.people.stores.all.iter().filter(|s| s.food > 0.3).count() as f32,
        100.0 * shaped / lines.len().max(1) as f32,
        tools.len() as f32,
    ]
}

pub fn run(lands: u64, from: u64) {
    let next = std::sync::atomic::AtomicU64::new(0);
    let work = || {
        let seeds = std::iter::from_fn(|| Some(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)).filter(|s| *s < lands));
        seeds.map(|k| land(k + from)).collect::<Vec<_>>()
    };
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    let all: Vec<Vec<[f32; 17]>> = std::thread::scope(|s| {
        let hands: Vec<_> = (0..cores).map(|_| s.spawn(work)).collect();
        hands.into_iter().flat_map(|h| h.join().expect("a land crashed")).collect()
    });
    println!("{:38}{}", "mean of a land +- how sure", DAYS.map(|d| format!("      day {d:3}")).join("  "));
    for (n, name) in NAMES.iter().enumerate() {
        let row = [0, 1, 2, 3].map(|d| {
            let v: Vec<f32> = all.iter().map(|a| a[d][n]).collect();
            let mean = v.iter().sum::<f32>() / v.len() as f32;
            let off = (v.iter().map(|x| (x - mean) * (x - mean)).sum::<f32>() / (v.len() as f32 - 1.0).max(1.0) / v.len() as f32).sqrt();
            format!("{mean:6.1} +-{off:4.1}")
        });
        println!("{name:38}{}", row.join("  "));
    }
}
