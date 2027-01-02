//! Where does the land reward being clever? For each doing, how good a thing gets after so many changes tried by hand: without looking at what
//! came of it, and by always keeping the better one. A wide gap means that heeding what happens pays; a rung that only many tries reach is one that
//! foresight would reach sooner. With `strange`, matter in every land has other ways than ours.

use aimpire_core::{
    chance::Chance,
    craft::{change, outcome, Place, Thing},
    matter::{nature::ALL, Block, Lump, Ways},
};
use std::thread::scope;

const NAMES: [&str; 10] = ["carry", "under", "float", "swing", "push", "climb", "sweep", "eat", "burn", "wear"];
/// The need each doing is mostly for.
const NEED: [usize; 10] = [0, 2, 1, 1, 1, 1, 1, 1, 2, 2];
const RUNGS: [usize; 6] = [1, 10, 100, 1_000, 10_000, 30_000];
/// After so many changes that led nowhere, begin again from the best or from nothing.
const LOST: usize = 12;

fn climb(seed: u64, doing: usize, heeds: bool, strange: f64, with: &[&str]) -> ([f32; 6], Thing) {
    let ways = if strange > 0.0 { Ways::strange(seed, strange) } else { Ways::earth() };
    let around: Vec<_> = ALL.iter().filter(|a| with.contains(&a.0)).map(|a| (a.1)()).collect();
    search(seed, doing, heeds, &Place::new(ways, &around), RUNGS[5])
}

fn search(seed: u64, doing: usize, heeds: bool, place: &Place, tries: usize) -> ([f32; 6], Thing) {
    let mut luck = Chance::new(seed, "ladder", doing as u64);
    let worth = |t: &Thing| outcome(t, doing, 1.0)[NEED[doing]];
    let (mut best, mut now, mut since) = (Thing::default(), Thing::default(), 0);
    let (mut most, mut rungs) = (worth(&best), [0.0; 6]);
    for n in 1..=tries {
        change::change(&mut now, None, place, &mut luck);
        since += 1;
        let v = worth(&now);
        if v > most {
            (most, best, since) = (v, now.clone(), 0);
        } else if since >= LOST {
            (now, since) = (if heeds { best.clone() } else { Thing::default() }, 0);
        } else if heeds && luck.unit() < 0.5 {
            now = best.clone();
        }
        if let Some(r) = RUNGS.iter().position(|r| *r == n) {
            rungs[r] = most;
        }
    }
    (rungs, best)
}

/// A stuff nobody has thought of: a few blocks by chance, held together somehow.
fn unknown(luck: &mut Chance) -> Lump {
    use Block::*;
    let mut mix = vec![];
    for _ in 0..2 + luck.below(3) {
        let b = [Rock, Clay, Lime, Salt, Red, Pale, Grey, Ember, Slick, Life, Water, Breath][luck.below(12)];
        mix.push((b, f64::from(luck.unit()) + 0.05));
    }
    let all: f64 = mix.iter().map(|m| m.1).sum();
    mix.iter_mut().for_each(|m| m.1 /= all);
    let mut any = || f64::from(luck.unit());
    Lump {
        bond: any(),
        grain: any(),
        weave: if any() < 0.4 { any() } else { 0.0 },
        wet: 0.2 * any() * any(),
        ..Lump::new(&mix)
    }
}

/// How high the same climb leads in a land of other matter, mean and the lowest and highest land.
pub fn worlds(seeds: u64) {
    let woods = ["wood", "reed", "resin", "granite", "flint", "bone", "hide", "berry", "fat"];
    for (name, other, fire) in [("ours", false, true), ("no fire", false, false), ("unknown", true, true)] {
        for (doing, doing_name) in NAMES.iter().enumerate() {
            let mut all: Vec<f32> = scope(|s| {
                let each: Vec<_> = (0..4u64)
                    .map(|k| {
                        s.spawn(move || {
                            let land = |n| {
                                let mut luck = Chance::new(n, "stuffs", 0);
                                let around: Vec<_> = if other {
                                    (0..9).map(|_| unknown(&mut luck)).collect()
                                } else {
                                    ALL.iter().filter(|a| woods.contains(&a.0)).map(|a| (a.1)()).collect()
                                };
                                let place = Place {
                                    fire,
                                    ..Place::new(Ways::earth(), &around)
                                };
                                search(n, doing, true, &place, 1_000).0[3]
                            };
                            (0..seeds).filter(|n| n % 4 == k).map(land).collect::<Vec<_>>()
                        })
                    })
                    .collect();
                each.into_iter().flat_map(|h| h.join().expect("lives")).collect()
            });
            all.sort_by(f32::total_cmp);
            let mean = all.iter().sum::<f32>() / all.len() as f32;
            println!("{name:8} {:6} {mean:5.2}   {:5.2} to {:5.2}, middle {:5.2}", doing_name, all[0], all[all.len() - 1], all[all.len() / 2]);
        }
    }
}

pub fn run(seeds: u64, strange: f64) {
    let shore = ["sand", "clay", "shell", "salt", "reed", "chalk", "bone", "berry"];
    let woods = ["wood", "reed", "resin", "granite", "flint", "bone", "hide", "berry", "fat"];
    println!("best after {RUNGS:?} changes, mean of {seeds}");
    for (name, with) in [("shore", &shore[..]), ("woods", &woods[..])] {
        for (doing, doing_name) in NAMES.iter().enumerate() {
            for heeds in [false, true] {
                let all: Vec<_> = scope(|s| {
                    let each: Vec<_> = (0..4u64)
                        .map(|k| s.spawn(move || (0..seeds).filter(|n| n % 4 == k).map(|n| climb(n, doing, heeds, strange, with)).collect::<Vec<_>>()))
                        .collect();
                    each.into_iter().flat_map(|h| h.join().expect("lives")).collect()
                });
                let mean = |r: usize| all.iter().map(|a| a.0[r]).sum::<f32>() / all.len() as f32;
                print!("{name} {:6} {}", doing_name, if heeds { "heeds " } else { "chance" });
                (0..6).for_each(|r| print!(" {:5.2}", mean(r)));
                let cells = all.iter().map(|a| a.1.cells()).sum::<usize>() / all.len();
                println!("   {cells} cells, {:.1} stuffs", all.iter().map(|a| a.1.kinds.len()).sum::<usize>() as f32 / all.len() as f32);
            }
        }
    }
}
