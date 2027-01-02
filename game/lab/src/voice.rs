//! Do peoples come to listen to one of them, and for how long?

use aimpire_core::{people::What, weather::DAY_STEPS, World};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

const DAYS: [u64; 5] = [10, 20, 40, 80, 120];

struct End {
    /// For each day above: for each people of five or more the heed of the first and the second, and whether they all listen to the first.
    at: Vec<Vec<(f32, f32, bool)>>,
    alive: f32,
    /// How many were ever listened to in each people, and for how many days somebody was.
    ever: Vec<(usize, u64)>,
    lived: Vec<u64>,
}

fn live(seed: u64, days: u64, off: bool) -> End {
    let mut w = World::new(seed);
    w.people.listens = !off;
    let (mut at, mut heard, mut lived) = (vec![], [0u64; 8], [0u64; 8]);
    for day in 1..=days {
        (0..DAY_STEPS).for_each(|_| w.pass());
        for (t, tribe) in w.people.tribes.iter().enumerate() {
            heard[t] += u64::from(tribe.voice.is_some());
            lived[t] += u64::from(w.people.bodies.iter().any(|b| b.tribe as usize == t));
        }
        if DAYS.contains(&day) {
            let of = |t: usize| {
                let v = w.people.voices(t as u8, w.step);
                (v.len() >= 5).then(|| (v[0].1, v[1].1, w.people.tribes[t].voice.is_some()))
            };
            at.push((0..w.people.tribes.len()).filter_map(of).collect());
        }
    }
    let many = w.people.tribes.len();
    let ever = |t: usize| w.people.tales.iter().filter(|x| x.tribe as usize == t && matches!(x.what, What::Voice { .. })).count();
    End {
        at,
        alive: w.people.bodies.len() as f32,
        ever: (0..many).map(|t| (ever(t), heard[t])).collect(),
        lived: lived[..many].to_vec(),
    }
}

pub fn run(lands: u64, days: u64, off: bool) {
    let next = &AtomicU64::new(0);
    let all: Vec<End> = std::thread::scope(|s| {
        let work = || {
            std::iter::from_fn(|| Some(next.fetch_add(1, Relaxed)).filter(|k| *k < lands))
                .map(|k| live((k + 700) * 7919 + 1, days, off))
                .collect::<Vec<_>>()
        };
        let hands: Vec<_> = (0..4).map(|_| s.spawn(work)).collect();
        hands.into_iter().flat_map(|h| h.join().expect("a land")).collect()
    });
    for (n, day) in DAYS.iter().enumerate().filter(|d| *d.1 <= days) {
        let of: Vec<_> = all.iter().flat_map(|e| &e.at[n]).collect();
        let many = of.len().max(1) as f32;
        let mean = |f: fn(&(f32, f32, bool)) -> f32| of.iter().map(|x| f(x)).sum::<f32>() / many;
        println!(
            "day {day:3}: {} peoples of five or more; the most heeded {:.2}, the next {:.2}; {:.0}% listen to one",
            of.len(),
            mean(|x| x.0),
            mean(|x| x.1),
            100.0 * mean(|x| f32::from(u8::from(x.2)))
        );
    }
    let ever: Vec<_> = all.iter().flat_map(|e| e.ever.iter().zip(&e.lived)).filter(|(_, l)| **l > 30).collect();
    let count = |f: &dyn Fn(usize) -> bool| ever.iter().filter(|(e, _)| f(e.0)).count();
    println!(
        "of {} peoples that lasted a month: {} never listened to one, {} to one, {} to several in turn",
        ever.len(),
        count(&|n| n == 0),
        count(&|n| n == 1),
        count(&|n| n > 1)
    );
    let shares: Vec<String> = ever.iter().map(|(e, l)| format!("{:.0}", 100.0 * e.1 as f32 / **l as f32)).collect();
    println!("share of its days each had somebody: {}", shares.join(" "));
    let n = all.len() as f32;
    let m = all.iter().map(|e| e.alive).sum::<f32>() / n;
    let v = all.iter().map(|e| (e.alive - m) * (e.alive - m)).sum::<f32>() / (n - 1.0).max(1.0);
    println!("alive {m:.1} +- {:.1}", (v / n).sqrt());
}
