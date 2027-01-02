//! How a land dies out: for every ten days how many live, how many were born and died of what, and how much food there is near their homes.

use aimpire_core::{
    people::{How, What},
    weather::DAY_STEPS,
    World,
};

/// Fish, roots, fruit and what is eaten raw, by their place in `craft/doings.rs`.
const FOOD: [usize; 4] = [3, 4, 5, 6];

fn live(seed: u64, days: u64, apart: bool) -> String {
    let began = std::time::Instant::now();
    let mut w = World::new(seed);
    w.people.mingles = !apart;
    let (mut line, mut seen) = (
        format!(
            "land {seed}, day of the year {}\n  day heat food stores people  born died(thirst hunger cold age struck fell mauled fought)\n",
            w.land.island.day % 120
        ),
        0,
    );
    let (mut born, mut died, mut heat) = (0, [0; 8], 0.0);
    // Each people as winter comes near: its mean fat, how many, and how many of them want has killed by spring.
    let mut before: Vec<(u8, f32, usize, usize)> = vec![];
    for n in 1..=days * DAY_STEPS {
        if n % (120 * DAY_STEPS) == 80 * DAY_STEPS {
            let of = |t: u8| w.people.bodies.iter().filter(move |b| b.tribe == t);
            let fat = |t: u8| of(t).map(|b| b.fat).sum::<f32>() / of(t).count() as f32;
            before = (0..w.people.tribes.len() as u8).filter(|t| of(*t).count() > 2).map(|t| (t, fat(t), of(t).count(), 0)).collect();
        }
        if n % (120 * DAY_STEPS) == 115 * DAY_STEPS {
            before
                .drain(..)
                .for_each(|(t, fat, many, lost)| line += &format!("  winter: people {t} fat {fat:.2} many {many} lost {lost}\n"));
        }
        w.pass();
        // Tales are only kept for a while.
        let step = w.step;
        for t in w.people.tales.iter().rev().take_while(|t| t.step + 1 >= step && t.step >= seen) {
            match t.what {
                What::Born { .. } => born += 1,
                What::Died { how, .. } => {
                    died[how as usize] += 1;
                    if matches!(how, How::Thirst | How::Hunger | How::Cold) {
                        before.iter_mut().filter(|b| b.0 == t.tribe).for_each(|b| b.3 += 1);
                    }
                }
                _ => {}
            }
        }
        seen = step;
        if n % DAY_STEPS == DAY_STEPS / 2 {
            heat += w.land.heat() / 10.0;
        }
        if n % (10 * DAY_STEPS) == 0 {
            let alive: Vec<usize> = (0..w.people.tribes.len()).map(|t| w.people.bodies.iter().filter(|b| b.tribe as usize == t).count()).collect();
            let most = (0..alive.len()).max_by_key(|t| alive[*t]).unwrap_or(0);
            let near = FOOD.map(|d| (w.people.ground.around(&w.land, w.people.tribes[most].home, d) * 100.0) as u32);
            let stores: f32 = w.people.stores.all.iter().map(|s| s.food).sum();
            let fat: Vec<u32> = w.people.bodies.iter().map(|b| (b.fat * 10.0) as u32).collect();
            let fat = (fat.iter().min(), fat.iter().sum::<u32>() / fat.len().max(1) as u32, fat.iter().max());
            line += &format!("  {:3} {heat:4.0} {near:?} {stores:5.1} {alive:?} +{born} {died:?} fat {fat:?}\n", n / DAY_STEPS);
            (born, died, heat) = (0, [0; 8], 0.0);
            if w.people.bodies.is_empty() {
                break;
            }
        }
    }
    let mean = w.people.bodies.iter().map(|b| b.days(w.step)).sum::<i64>() as f32 / w.people.bodies.len().max(1) as f32;
    line += &format!("  mean age {mean:.0}, {:.3} s a day\n", began.elapsed().as_secs_f32() / days as f32);
    line
}

pub fn run(lands: u64, days: u64, from: u64, apart: bool) {
    std::thread::scope(|s| {
        for c in 0..4 {
            s.spawn(move || (c..lands).step_by(4).for_each(|k| print!("{}", live((k + from) * 7919 + 1, days, apart))));
        }
    });
}
