//! Do the herds and the plants keep a balance over the years? The same lands with and without people, twice a year: how much grows, and how
//! many animals there are of each kind. Left to the weather alone, plants stay as they are for years.

use aimpire_core::{beasts::kind::KINDS, weather::DAY_STEPS, World};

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
        }
    }
    out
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
