//! What whole peoples hold to be so, next to each other.

use aimpire_core::{craft::doings::DOINGS, weather::DAY_STEPS, World};

pub fn run(lands: u64, days: u64) {
    let (mut shared, mut apart, mut only) = (0, 0, 0);
    for seed in 1..=lands {
        let mut w = World::new(seed * 7919 + 1);
        (0..days * DAY_STEPS).for_each(|_| w.pass());
        let at = std::time::Instant::now();
        let mut asked = 0;
        for d in 0..DOINGS {
            // Plus or minus for what more than half of a people holds, per thing a rule can be about.
            let of: Vec<[i32; 12]> = (0..w.people.tribes.len())
                .map(|t| {
                    let (many, held) = w.people.science(t as u8, d);
                    asked += many;
                    let mut row = [0; 12];
                    for h in held.iter().filter(|_| many > 1) {
                        row[h.about] = i32::from(h.helps * 2 > many) - i32::from(h.spoils * 2 > many);
                    }
                    row
                })
                .collect();
            for (n, a) in of.iter().enumerate() {
                for b in &of[..n] {
                    for (x, y) in a.iter().zip(b) {
                        match x * y {
                            1 => shared += 1,
                            -1 => apart += 1,
                            _ => only += i32::from(x != y),
                        }
                    }
                }
            }
        }
        println!("land {seed}: asked {asked} times in {:?}", at.elapsed());
    }
    println!("rules two peoples share: {shared}, hold the other way round: {apart}, only one of them holds: {only}");
}
