//! Does a god help them finish half-made ideas? An experiment, not a check, so it only runs when asked:
//! `cargo test -p aimpire-core --test god -- --ignored --nocapture`. What it showed is in `god.txt`.

use aimpire_core::{
    chance::Chance,
    craft::{
        thing::{spot, S},
        Bodies, Place, Thing,
    },
    matter::{nature::*, Ways},
    minds::{Habits, Minds},
};
use std::sync::atomic::{AtomicU64, Ordering};

const TRIBES: u64 = 96;
const TRIES: u64 = 9000;
/// The god never praises more often than this many tries.
const REST: u64 = 5;
const WATER: usize = 0;
const SHALLOWS: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq)]
enum God {
    Nobody,
    /// Praises whatever comes along.
    Anything,
    /// Praises what does more good than all it praised before.
    Useful,
    /// Praises what looks more like a finished bowl than all it praised before.
    Promising,
}

/// How much a thing looks like a bowl, half-made ones too: a floor with one wall counts for some.
/// This god sees only what a player can see: the shape, what falls off when it is lifted, and gaps between stalks.
fn like_a_bowl(thing: &Thing, doing: usize) -> f32 {
    let load = if doing == WATER { 0.4 + thing.weight() * 0.03 } else { 0.7 + thing.weight() * 0.06 };
    let left = thing.held(thing.handle(), load, true).set_down();
    // In the shallows gaps are fine.
    let wall = |i: usize| doing == SHALLOWS || !left.leaks(i);
    let first = |mut cells: Box<dyn Iterator<Item = usize>>| cells.find(|i| left.full(*i)).is_some_and(wall);
    let mut sum = 0.0;
    for (x, y) in (1..S).flat_map(|y| (0..S).map(move |x| (x, y))).filter(|(x, y)| !left.full(spot(*x, *y))) {
        let back = first(Box::new((0..x).rev().map(move |q| spot(q, y))));
        let front = first(Box::new((x + 1..S).map(move |q| spot(q, y))));
        let floor = first(Box::new((0..y).rev().map(move |q| spot(x, q))));
        sum += match (floor, back, front) {
            (true, true, true) => 1.0,
            (true, true, false) | (true, false, true) => 0.3,
            (false, true, true) => 0.2,
            _ => 0.0,
        };
    }
    sum / 8.0
}

/// The best the tribe has for each doing in the end.
fn tribe(seed: u64, god: God, taste: usize) -> Vec<f32> {
    let around = [wood(), reed(), granite(), flint(), clay(), bone(), resin(), berry(), chalk(), greenstone()];
    let mut bodies = Bodies::new(Place::new(Ways::earth(), &around));
    let mut minds = Minds::new(seed, Habits::default());
    let (mut luck, mut whim) = (Chance::new(seed, "tribe", 0), Chance::new(seed, "god", 0));
    (0..8).for_each(|_| {
        minds.birth(0, None, &bodies);
    });
    let (mut most, mut rest) = (0.0, 0);
    for step in 1..=TRIES {
        let mut any = || minds.people[luck.below(minds.people.len())].id;
        let (who, watchers, old, elder) = (any(), [any(), any()], any(), any());
        let tried = minds.act(step, who, &watchers, &mut bodies);
        if let Some(t) = tried.filter(|t| t.changed && t.doing == taste && step >= rest) {
            let good = match god {
                God::Nobody => 0.0,
                God::Anything => 1.0,
                God::Useful => t.gave.iter().sum(),
                God::Promising => like_a_bowl(&minds.last_had[&who].thing, taste),
            };
            let praise = if god == God::Anything { whim.unit() < 0.15 } else { good > most + 0.02 };
            if praise {
                most = good;
                rest = step + REST;
                minds.praise(step, who, 1.0);
            } else {
                // It slowly forgets how good the best was, so it never falls silent.
                most *= 0.995;
            }
        }
        if step % 500 == 0 {
            minds.birth(step, Some(elder), &bodies);
            minds.death(old);
        }
    }
    (0..aimpire_core::craft::doings::DOINGS).map(|d| minds.people.iter().map(|p| p.best(d)).fold(0.0, f32::max)).collect()
}

#[test]
#[ignore = "an experiment that takes minutes"]
fn praise_for_carrying_water() {
    compare(&[God::Nobody, God::Anything, God::Useful, God::Promising], WATER);
}

#[test]
#[ignore = "an experiment that takes minutes"]
fn praise_in_the_shallows() {
    compare(&[God::Anything, God::Useful, God::Promising], SHALLOWS);
}

fn compare(gods: &[God], taste: usize) {
    println!("praise for     which god    all doings       water  shallows  tribes above 1 in each");
    for &god in gods {
        let next = AtomicU64::new(0);
        let work = || {
            let mut rows = vec![];
            loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= TRIBES {
                    return rows;
                }
                rows.push(tribe(51001 + i, god, taste));
            }
        };
        let rows: Vec<Vec<f32>> = std::thread::scope(|s| {
            let hands: Vec<_> = (0..4).map(|_| s.spawn(work)).collect();
            hands.into_iter().flat_map(|h| h.join().unwrap()).collect()
        });
        let n = TRIBES as f32;
        let sums: Vec<f32> = rows.iter().map(|r| r.iter().sum()).collect();
        let mean = sums.iter().sum::<f32>() / n;
        let error = (sums.iter().map(|x| (x - mean).powi(2)).sum::<f32>() / (n - 1.0) / n).sqrt();
        let column = |d: usize| rows.iter().map(|r| r[d]).sum::<f32>() / n;
        let many = |d: usize| rows.iter().filter(|r| r[d] > 1.0).count() as f32 / n * 100.0;
        println!(
            "{:<14} {:<12} {mean:5.2} ± {error:.2}   {:5.2} {:5.2}      {:3.0}% {:3.0}%",
            if taste == WATER { "water" } else { "shallows" },
            format!("{god:?}"),
            column(WATER),
            column(SHALLOWS),
            many(WATER),
            many(SHALLOWS)
        );
    }
}
