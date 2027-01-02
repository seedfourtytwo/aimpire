//! What stands around each home: how many things to lie under, how long they are in all, and how many people live there, every thirty days.

use aimpire_core::{
    people::{body::far, How, What},
    weather::DAY_STEPS,
    World,
};
use std::fmt::Write;

/// Metres from a home within which a thing belongs to the place.
const PLACE: f32 = 12.0;

pub fn run(lands: u64, days: u64) {
    println!("for each living people: how many, roofs near home, their lengths in all, other things near home; then homes moved, and peoples gone with what still stands at their homes");
    std::thread::scope(|s| {
        for c in 0..4 {
            s.spawn(move || {
                for k in (c..lands).step_by(4) {
                    let mut w = World::new((k + 600) * 7919 + 1);
                    let mut line = format!("land {k}\n");
                    let (mut homes, mut moved, mut lee, mut looks, mut want) = (vec![], 0, 0.0, 0.0f32, 0);
                    for day in 1..=days {
                        let until = w.step + DAY_STEPS;
                        while w.step < until {
                            w.pass();
                            if w.step.is_multiple_of(600) {
                                looks += w.people.bodies.len() as f32;
                                lee += w.people.bodies.iter().map(|b| w.land.marks.lee(b.at)).sum::<f32>();
                            }
                        }
                        let today = w.people.tales.iter().rev().take_while(|t| t.step + DAY_STEPS >= until);
                        want += today
                            .filter(|t| {
                                matches!(
                                    t.what,
                                    What::Died {
                                        how: How::Hunger | How::Cold | How::Thirst,
                                        ..
                                    }
                                )
                            })
                            .count();
                        let now: Vec<[f32; 2]> = w.people.tribes.iter().map(|t| t.home).collect();
                        moved += homes.iter().zip(&now).filter(|(a, b)| a != b).count();
                        homes = now;
                        if day % 30 > 0 {
                            continue;
                        }
                        let _ = write!(line, "  {day:4}");
                        for (t, home) in homes.iter().enumerate() {
                            let many = w.people.bodies.iter().filter(|b| b.tribe as usize == t).count();
                            let near: Vec<_> = w.land.marks.standing.iter().filter(|s| far(s.at, *home) < PLACE).collect();
                            let roofs: Vec<f32> = near.iter().filter(|s| s.doing == 1).map(|s| s.long).collect();
                            let _ = write!(
                                line,
                                "  {}{many}: {} {:.1} {} {:.2} {:+.2}m",
                                if many == 0 { "gone " } else { "" },
                                roofs.len(),
                                roofs.iter().sum::<f32>(),
                                near.len() - roofs.len(),
                                w.land.marks.lee(*home),
                                rises(&w, *home)
                            );
                        }
                        let _ = writeln!(
                            line,
                            "  moved {moved}, lee {:.3}, want {want}, used {}, built {}",
                            lee / looks.max(1.0),
                            w.land.marks.tally.used,
                            w.land.marks.tally.built
                        );
                    }
                    print!("{line}");
                }
            });
        }
    });
}

/// How many metres the middle of a home lies above the ground ten metres around it.
fn rises(w: &World, home: [f32; 2]) -> f32 {
    let high = |x: f32, z: f32| w.land.height(home[0] + x, home[1] + z);
    let ring = [(10.0, 0.0), (7.0, 7.0), (0.0, 10.0), (-7.0, 7.0), (-10.0, 0.0), (-7.0, -7.0), (0.0, -10.0), (7.0, -7.0)];
    high(0.0, 0.0) - ring.iter().map(|(x, z)| high(*x, *z)).sum::<f32>() / 8.0
}
