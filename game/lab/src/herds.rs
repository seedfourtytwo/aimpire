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

/// With people, every 40 days until `days`.
pub fn hunted(lands: u64, days: u64) {
    let live = |seed: u64| {
        let mut w = World::new(seed);
        let mut out = vec![];
        for d in 0..=days {
            if d % 40 == 20 {
                let many: Vec<usize> = (0..KINDS.len()).map(|k| w.land.beasts.count(k)).collect();
                let t = w.land.beasts.tally;
                let deer: Vec<_> = w.land.beasts.all.iter().filter(|b| b.kind == 1).collect();
                let n = deer.len().max(1) as f32;
                let fat = deer.iter().map(|b| b.fat / (0.2 * b.kg)).sum::<f32>() / n;
                let plant = &w.land.island.plant;
                let leaf = deer.iter().map(|b| plant[aimpire_core::beasts::cell(b.x, b.z)]).sum::<f32>() / n;
                let wary = deer.iter().map(|b| b.wary).sum::<f32>() / n;
                let rich = plant.iter().filter(|p| (0.4..1.0).contains(*p)).count();
                out.push(format!("   fat {fat:.2} leaf {leaf:.2} wary {wary:.2} rich {rich} fires {}", w.land.fires.all.len()));
                out.push(format!(
                    "{d}: {many:?} plants {:.0} people {} starved {} caught {} hunted {} born {}",
                    w.land.island.plant.iter().sum::<f32>(),
                    w.people.bodies.len(),
                    t.starved,
                    t.caught,
                    t.hunted,
                    t.born
                ));
            }
            (0..DAY_STEPS).for_each(|_| w.pass());
        }
        println!("{seed}\n  {}", out.join("\n  "));
    };
    let live = &live;
    std::thread::scope(|s| {
        (0..4).for_each(|c| drop(s.spawn(move || (c..lands).step_by(4).for_each(|k| live((k + 200) * 7919 + 1)))));
    });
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
