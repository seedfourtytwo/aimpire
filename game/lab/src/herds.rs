//! Do the herds and the plants keep a balance over the years? The same lands with and without people, twice a year: how much grows, and how
//! many animals there are of each kind. Left to the weather alone, plants stay as they are for years.

use aimpire_core::{
    beasts::{kind::KINDS, Tally, Wild, MOMENT},
    land::Land,
    part::{Part, Shared},
    weather::{Dials, DAY_STEPS, YEAR},
    World,
};

const YEARS: u64 = 3;

fn land(seed: u64, people: bool) -> String {
    let mut w = World::new(seed);
    if !people {
        w.people.bodies.clear();
    }
    let mut out = format!("{seed} {}:", if people { "with people" } else { "animals only" });
    for d in 0..(YEARS * 120 - 39) {
        (0..DAY_STEPS).for_each(|_| w.pass());
        if d % 120 == 20 || d % 120 == 80 {
            let many = |k: usize| w.land.beasts.all.iter().filter(|b| b.kind as usize == k).count();
            let herds: Vec<String> = (0..KINDS.len()).map(|k| format!("{} {}", many(k), KINDS[k].name)).collect();
            out += &format!("\n  day {d}: plants {:.0}, {}", w.land.island.plant.iter().sum::<f32>(), herds.join(", "));
            let t = w.land.beasts.tally;
            out += &format!("; so far starved {}, caught {}, hunted {}, of age {}, born {}", t.starved, t.caught, t.hunted, t.aged, t.born);
        }
    }
    out
}

/// With people, which is what a player sees: every 40 days how many there are of each kind and on how many lands, then the deer land by land.
pub fn hunted(lands: u64, days: u64) {
    // From seed 1 on with FROM below 100, to compare with what somebody saw in the page.
    let from: u64 = std::env::args().nth(4).and_then(|a| a.parse().ok()).unwrap_or(200);
    // For every land, for every look: how many of each kind, plants, people, and how animals died and were born so far.
    let live = |k: u64| {
        let seed = if from < 100 { k + from } else { (k + from) * 7919 + 1 };
        let mut w = World::new(seed);
        let mut out = vec![];
        for d in 0..=days {
            if d % 40 == 0 {
                let mut row: Vec<f32> = (0..KINDS.len()).map(|k| w.land.beasts.count(k) as f32).collect();
                row.extend([w.land.island.plant.iter().sum::<f32>(), w.people.bodies.len() as f32]);
                let t = w.land.beasts.tally;
                row.extend([t.starved, t.caught, t.hunted, t.born].map(|v| v as f32));
                out.push(row);
            }
            (0..DAY_STEPS).for_each(|_| w.pass());
        }
        (seed, out)
    };
    let live = &live;
    let next = &std::sync::atomic::AtomicU64::new(0);
    let mut all: Vec<(u64, Vec<Vec<f32>>)> = std::thread::scope(|s| {
        let work: Vec<_> = (0..4)
            .map(|_| {
                s.spawn(move || {
                    let mut mine = vec![];
                    loop {
                        let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        if k >= lands {
                            return mine;
                        }
                        mine.push(live(k));
                    }
                })
            })
            .collect();
        work.into_iter().flat_map(|w| w.join().expect("a land")).collect()
    });
    all.sort_by_key(|a| a.0);
    for y in 0..all[0].1.len() {
        let mean = |c: usize| all.iter().map(|a| a.1[y][c]).sum::<f32>() / lands as f32;
        let on = |c: usize| all.iter().filter(|a| a.1[y][c] > 0.0).count();
        let kinds: Vec<String> = (0..KINDS.len()).map(|k| format!("{} {:.1} ({})", KINDS[k].name, mean(k), on(k))).collect();
        let bare = all.iter().filter(|a| a.1[y][..KINDS.len()].iter().all(|n| *n == 0.0)).count();
        println!("day {}: {}; no animals on {bare}; plants {:.0}, people {:.0}", y * 40, kinds.join(", "), mean(4), mean(5));
        println!("     so far starved {:.1}, caught {:.1}, hunted {:.1}, born {:.1}", mean(6), mean(7), mean(8), mean(9));
    }
    println!("deer, land by land");
    for (seed, rows) in &all {
        println!("  {seed}: {}", rows.iter().map(|r| format!("{:.0}", r[1])).collect::<Vec<_>>().join(" "));
    }
}

pub fn run(lands: u64) {
    let from = std::env::args().nth(3).and_then(|a| a.parse().ok()).unwrap_or(200);
    std::thread::scope(|s| {
        for c in 0..4 {
            s.spawn(move || {
                for k in (c..lands).step_by(4) {
                    let seed = (k + from) * 7919 + 1;
                    println!("{}\n{}", land(seed, false), land(seed, true));
                }
            });
        }
    });
}

/// A spring day of one land: how much grows, how many of each kind, and how animals died so far.
type Spring = (f32, Vec<f32>, Tally);

/// Animals only, and without stones, which is much faster: the same day of spring, year after year, against the same lands without animals.
pub fn alone(lands: u64, years: u32) {
    let live = |seed: u64, wild: bool| -> Vec<Spring> {
        let mut land = Land::new(seed, Dials::default());
        let mut out = vec![];
        for d in 0..=years * YEAR + 20 {
            if d % YEAR == 20 {
                let many = (0..KINDS.len()).map(|k| land.beasts.count(k) as f32).collect();
                out.push((land.island.plant.iter().sum::<f32>(), many, land.beasts.tally));
            }
            land.pass_day();
            for m in (0..DAY_STEPS / MOMENT).filter(|_| wild) {
                Wild.turn(&mut Shared { step: m * MOMENT, land: &mut land });
            }
        }
        out
    };
    let all: Vec<[Vec<Spring>; 2]> = std::thread::scope(|s| {
        let live = &live;
        let work: Vec<_> = (0..4u64)
            .map(|c| s.spawn(move || (c..lands).step_by(4).map(|k| [true, false].map(|wild| live((k + 200) * 7919 + 1, wild))).collect::<Vec<_>>()))
            .collect();
        work.into_iter().flat_map(|w| w.join().expect("a land")).collect()
    });
    for y in 0..=years as usize {
        let mean = |wild: usize, f: &dyn Fn(&Spring) -> f32| all.iter().map(|a| f(&a[wild][y])).sum::<f32>() / lands as f32;
        let on = |k: usize| all.iter().filter(|a| a[0][y].1[k] > 0.0).count();
        let kinds: Vec<String> = (0..KINDS.len()).map(|k| format!("{} {:.0} ({})", KINDS[k].name, mean(0, &|s| s.1[k]), on(k))).collect();
        println!(
            "year {y}: plants {:.0}, without animals {:.0}; {}; so far starved {:.0}, caught {:.0}, of age {:.0}",
            mean(0, &|s| s.0),
            mean(1, &|s| s.0),
            kinds.join(", "),
            mean(0, &|s| s.2.starved as f32),
            mean(0, &|s| s.2.caught as f32),
            mean(0, &|s| s.2.aged as f32)
        );
    }
}
