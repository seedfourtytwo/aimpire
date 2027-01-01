//! What becomes of two peoples who meet: how they treat each other at the end, land by land.

use aimpire_core::{
    people::{strangers::DEEDS, How, What},
    weather::DAY_STEPS,
    World,
};
use std::sync::atomic::{AtomicU64, Ordering};

const NAMES: [&str; DEEDS] = ["let be", "showed", "gave", "grabbed", "drove off"];

struct End {
    text: String,
    alive: usize,
    peoples: usize,
    fought: usize,
    /// Per pair that both still live: how they feel, both ways, and the share of each deed lately.
    pairs: Vec<(f32, f32, [f32; DEEDS])>,
    /// For each of them: for how many doings they say the same, and for how many both have a word.
    alike: Vec<(usize, usize)>,
    beside: u32,
    ever: [u32; DEEDS],
}

fn live(seed: u64, days: u64, apart: bool) -> End {
    let mut w = World::new(seed);
    w.people.mingles = !apart;
    let mut moods: std::collections::BTreeMap<(u8, u8), String> = Default::default();
    let mut counts = vec![];
    let mut fought = 0;
    for n in 1..=days * DAY_STEPS {
        w.pass();
        // Once a month: + fond, - hostile, o neither, . one of them gone.
        if n % (30 * DAY_STEPS) == 0 {
            counts.push(w.people.bodies.len());
            let alive = |t: u8| w.people.bodies.iter().any(|b| b.tribe == t);
            for (a, b) in (0..w.people.tribes.len() as u8).flat_map(|a| (0..a).map(move |b| (b, a))) {
                let m = (w.people.stands(a, b).unwrap_or(0.0) + w.people.stands(b, a).unwrap_or(0.0)) / 2.0;
                let c = if !alive(a) || !alive(b) {
                    '.'
                } else if m > 0.25 {
                    '+'
                } else if m < -0.25 {
                    '-'
                } else {
                    'o'
                };
                moods.entry((b, a)).or_default().push(c);
            }
        }
        let now = w.step;
        fought += w
            .people
            .tales
            .iter()
            .rev()
            .take(6)
            .filter(|t| t.step + 1 == now && matches!(t.what, What::Died { how: How::Fought, .. }))
            .count();
    }
    let p = &w.people;
    let many = |t: u8| p.bodies.iter().filter(|b| b.tribe == t).count();
    let (mut pairs, mut alike, mut text, mut ever) = (vec![], vec![], format!("land {seed}:"), [0; DEEDS]);
    for a in 0..p.tribes.len() as u8 {
        for b in 0..p.tribes.len() as u8 {
            p.between.of(a, b).1.iter().zip(&mut ever).for_each(|(n, e)| *e += n);
            if a < b && many(a) > 0 && many(b) > 0 {
                let (x, y) = (p.stands(a, b).unwrap_or(0.0), p.stands(b, a).unwrap_or(0.0));
                let (one, two) = (p.between.of(a, b).0, p.between.of(b, a).0);
                let did: [f32; DEEDS] = std::array::from_fn(|d| one[d] + two[d]);
                let all: Vec<String> = did.iter().zip(NAMES).filter(|d| *d.0 > 0.5).map(|(n, name)| format!("{name} {n:.0}")).collect();
                text += &format!(" {a}({})-{b}({}) feel {x:+.2} {y:+.2}, lately {};", many(a), many(b), all.join(" "));
                // Peoples that parted share their words from before, so they say nothing about this.
                let same = if p.root(a) == p.root(b) { (0, 0) } else { p.alike(a, b) };
                text += &format!(" same words {} of {};", same.0, same.1);
                alike.push(same);
                pairs.push((x, y, did));
            }
        }
    }
    text += &format!(" moods {moods:?}, people {counts:?}");
    End {
        text,
        alive: p.bodies.len(),
        peoples: (0..p.tribes.len()).filter(|t| many(*t as u8) > 0).count(),
        fought,
        pairs,
        alike,
        beside: p.between.beside,
        ever,
    }
}

pub fn run(lands: u64, days: u64, from: u64, apart: bool) {
    let next = &AtomicU64::new(0);
    let all: Vec<End> = std::thread::scope(|s| {
        let work: Vec<_> = (0..4)
            .map(|_| {
                s.spawn(move || {
                    let mut mine = vec![];
                    loop {
                        let k = next.fetch_add(1, Ordering::Relaxed);
                        if k >= lands {
                            return mine;
                        }
                        let end = live((k + from) * 7919 + 1, days, apart);
                        println!("{}", end.text);
                        mine.push(end);
                    }
                })
            })
            .collect();
        work.into_iter().flat_map(|w| w.join().expect("a land")).collect()
    });
    let n = all.len() as f32;
    let mean = |f: &dyn Fn(&End) -> f32| {
        let m = all.iter().map(f).sum::<f32>() / n;
        let v = all.iter().map(|e| (f(e) - m) * (f(e) - m)).sum::<f32>() / (n - 1.0).max(1.0);
        format!("{m:.1} +- {:.1}", (v / n).sqrt())
    };
    println!(
        "alive {}, peoples {}, killed by strangers {}",
        mean(&|e| e.alive as f32),
        mean(&|e| e.peoples as f32),
        mean(&|e| e.fought as f32)
    );
    let ever: Vec<String> = (0..DEEDS).map(|d| format!("{} {}", NAMES[d], mean(&|e| e.ever[d] as f32))).collect();
    println!("a land, in all: {}", ever.join(", "));
    let pairs: Vec<_> = all.iter().flat_map(|e| &e.pairs).collect();
    let count = |f: &dyn Fn(f32) -> bool| pairs.iter().filter(|p| f((p.0 + p.1) / 2.0)).count();
    println!(
        "pairs {}: fond (over 0.25) {}, hostile (under -0.25) {}, between {}; one fond and one hostile {}",
        pairs.len(),
        count(&|m| m > 0.25),
        count(&|m| m < -0.25),
        count(&|m| m.abs() <= 0.25),
        pairs.iter().filter(|p| p.0.max(p.1) > 0.25 && p.0.min(p.1) < -0.25).count()
    );
    for (name, fits) in [("fond", (|m| m > 0.25) as fn(f32) -> bool), ("neither", |m| m.abs() <= 0.25), ("hostile", |m| m < -0.25)] {
        let of = all.iter().flat_map(|e| e.pairs.iter().zip(&e.alike)).filter(|(p, a)| a.1 > 0 && fits((p.0 + p.1) / 2.0));
        let (same, both) = of.fold((0, 0), |sum, (_, a)| (sum.0 + a.0, sum.1 + a.1));
        println!("{name}: say the same for {same} of {both} doings");
    }
    println!("worked side by side {}", mean(&|e| e.beside as f32));
}
