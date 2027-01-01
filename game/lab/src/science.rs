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

/// How much a people understands as its land grows older: rules that most of those asked hold and that are so, that are wrong, and that make no
/// difference; and how many kinds of things to do they know anything about.
pub fn grows(lands: u64) {
    let at = [10u64, 30, 60, 120, 240];
    let all: Vec<Vec<[f32; 5]>> = std::thread::scope(|s| {
        let hands: Vec<_> = (0..4)
            .map(|h| {
                s.spawn(move || {
                    let mut rows = vec![[0.0f32; 5]; at.len()];
                    for seed in (1..=lands).filter(|s| s % 4 == h) {
                        let mut w = World::new(seed * 7919 + 1);
                        let mut day = 0;
                        for (n, until) in at.iter().enumerate() {
                            (0..(until - day) * DAY_STEPS).for_each(|_| w.pass());
                            day = *until;
                            for t in 0..w.people.tribes.len() {
                                if w.people.bodies.iter().filter(|b| b.tribe as usize == t).count() < 3 {
                                    continue;
                                }
                                rows[n][0] += 1.0;
                                for d in 0..DOINGS {
                                    let (many, held) = w.people.science(t as u8, d);
                                    rows[n][4] += f32::from(u8::from(many > 1));
                                    for h in held.iter().filter(|h| many > 1 && h.helps.max(h.spoils) * 2 > many) {
                                        let way = h.helps > h.spoils;
                                        let is = h.is_helps as i32 - h.is_spoils as i32;
                                        rows[n][if is == 0 { 3 } else { 1 + usize::from((is > 0) != way) }] += 1.0;
                                    }
                                }
                            }
                        }
                    }
                    rows
                })
            })
            .collect();
        hands.into_iter().map(|h| h.join().expect("a hand")).collect()
    });
    for (n, day) in at.iter().enumerate() {
        let sum = |k: usize| all.iter().map(|r| r[n][k]).sum::<f32>();
        let per = |k: usize| sum(k) / sum(0).max(1.0);
        println!(
            "day {day}: {} peoples; true {:.1}, wrong {:.1}, no difference {:.1}, doings {:.1}",
            sum(0),
            per(1),
            per(2),
            per(3),
            per(4)
        );
    }
}
