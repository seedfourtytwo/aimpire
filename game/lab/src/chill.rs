//! How hard winters are, and how early one could tell: for each winter its degrees, its frost, who died of want, and what the sea and the
//! air were like on the days before.

use aimpire_core::{
    people::{How, What},
    weather::{DAY_STEPS, YEAR},
    World,
};

/// Days of the year winter starts and ends, as the page shows it.
const WINTER: [u32; 2] = [85, 115];
/// Days of the year on which somebody might want to know.
const ASKED: [u32; 3] = [63, 73, 83];

pub fn run(lands: u64, years: u32) {
    println!("land winter people died_of_want mean_heat coldest frost_days nature_warmth seasons then for days {ASKED:?}: drift, mood, mean heat of 10 days; build: how tall and broad they are in the end, 1 as usual");
    std::thread::scope(|s| {
        for c in 0..4 {
            s.spawn(move || {
                for k in (c..lands).step_by(4) {
                    let mut w = World::new((k + 900) * 7919 + 1);
                    let (mut heats, mut before, mut died, mut from, mut n) = (vec![], vec![], 0, 0, 0);
                    while n < years && !w.people.bodies.is_empty() {
                        let until = w.step + DAY_STEPS;
                        let told = w.people.tales.len();
                        while w.step < until {
                            w.pass();
                        }
                        let (day, sky) = (w.land.island.day % YEAR, &w.land.island.sky);
                        heats.push(sky.heat);
                        if day == WINTER[0] {
                            (from, died) = (w.people.bodies.len(), 0);
                        }
                        let want = |t: &&aimpire_core::people::Tale| {
                            matches!(
                                t.what,
                                What::Died {
                                    how: How::Thirst | How::Hunger | How::Cold,
                                    ..
                                }
                            )
                        };
                        died += w.people.tales.iter().skip(told.min(w.people.tales.len())).filter(want).count();
                        let last = |n: usize| &heats[heats.len().saturating_sub(n)..];
                        let mean = |v: &[f32]| v.iter().sum::<f32>() / v.len() as f32;
                        if ASKED.contains(&day) {
                            before.extend([sky.drift, sky.mood, mean(last(10))]);
                        }
                        if day == WINTER[1] && from > 0 {
                            n += 1;
                            let cold = last((WINTER[1] - WINTER[0]) as usize);
                            let (low, frost) = (cold.iter().copied().fold(f32::MAX, f32::min), cold.iter().filter(|h| **h < 0.0).count());
                            let rest: Vec<String> = before.iter().map(|b| format!("{b:.2}")).collect();
                            println!(
                                "{k} {n} {from} {died} {:.1} {low:.1} {frost} {:.1} {:.2} {} build {:.3}",
                                mean(cold),
                                w.land.island.nature.dials.warmth,
                                w.land.island.nature.dials.seasons,
                                rest.join(" "),
                                w.people.bodies.iter().map(|b| b.build).sum::<f32>() / w.people.bodies.len().max(1) as f32
                            );
                            before.clear();
                        }
                    }
                }
            });
        }
    });
}
