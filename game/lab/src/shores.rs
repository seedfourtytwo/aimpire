//! Who is carried out to sea, where they end up, and what becomes of those on the other shore.

use aimpire_core::{
    people::{ground::cell, What},
    weather::DAY_STEPS,
    World,
};
use std::fmt::Write;

pub fn run(lands: u64, days: u64) {
    println!(
        "land: day of each who was carried off (a), came ashore beyond the sea as the first (F) or after others (f), came back to the home side (h); died at sea; then people beyond every 60 days"
    );
    std::thread::scope(|s| {
        for c in 0..4 {
            s.spawn(move || {
                for k in (c..lands).step_by(4) {
                    let mut w = World::new((k + 600) * 7919 + 1);
                    let (mut line, mut beyond, mut lost) = (String::new(), vec![], 0);
                    for day in 1..=days {
                        let until = w.step + DAY_STEPS;
                        while w.step < until {
                            let sea: Vec<u32> = w
                                .people
                                .bodies
                                .iter()
                                .filter(|b| aimpire_core::people::adrift::at_sea(&b.goal, w.step).is_some())
                                .map(|b| b.id)
                                .collect();
                            let told = w.people.tales.len();
                            w.pass();
                            for t in &w.people.tales[told.min(w.people.tales.len())..] {
                                let far = || w.land.island.beyond(cell(w.people.tribes[t.tribe as usize].home));
                                match t.what {
                                    What::Adrift { .. } => {
                                        let _ = write!(line, " a{day}");
                                    }
                                    What::Ashore { first, .. } => {
                                        let _ = write!(
                                            line,
                                            " {}{day}",
                                            if !far() {
                                                "h"
                                            } else if first {
                                                "F"
                                            } else {
                                                "f"
                                            }
                                        );
                                    }
                                    What::Died { who, .. } if sea.contains(&who) => lost += 1,
                                    _ => {}
                                }
                            }
                        }
                        if day % 60 == 0 {
                            beyond.push(w.people.bodies.iter().filter(|b| w.land.island.beyond(cell(b.at))).count());
                        }
                    }
                    let p = &w.people;
                    let lives: Vec<usize> = (0..p.tribes.len()).filter(|t| p.bodies.iter().any(|b| b.tribe as usize == *t)).collect();
                    for (n, a) in lives.iter().enumerate() {
                        for b in &lives[..n] {
                            let over = [*a, *b].map(|t| w.land.island.beyond(cell(p.tribes[t].home)));
                            let sum = |t: usize| p.tribes[t].spent.iter().sum::<f32>().max(1e-6);
                            let ways = p.tribes[*a].spent.iter().zip(&p.tribes[*b].spent).map(|(x, y)| (x / sum(*a) - y / sum(*b)).abs()).sum::<f32>() / 2.0;
                            let (same, both) = p.alike(*a as u8, *b as u8);
                            let _ = write!(
                                line,
                                "\n    {a} and {b}{}{}: ways {ways:.2}, words {same} of {both}",
                                if over[0] != over[1] { ", the sea between" } else { "" },
                                if p.root(*a as u8) == p.root(*b as u8) { ", kin" } else { "" }
                            );
                        }
                    }
                    println!("{k}:{line}; lost {lost}; beyond {beyond:?} of {}", w.people.bodies.len());
                }
            });
        }
    });
}
