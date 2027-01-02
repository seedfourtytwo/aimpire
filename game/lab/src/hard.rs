//! What happens day by day in a hard winter: who dies of what, how fat they still are, what they eat and what still gives.
//! A land is lived up to day 80 once and kept in `target/hard/`, so that another rule for winter can be tried in a few minutes.

use aimpire_core::{
    people::{How, What},
    save,
    weather::DAY_STEPS,
    World,
};
use std::fmt::Write;

const FROM: u32 = 80;
const TO: u32 = 118;
/// Doings that give food.
const FOODS: std::ops::Range<usize> = 2..8;

fn day(w: &mut World) {
    (0..DAY_STEPS).for_each(|_| w.pass());
}

fn start(seed: u64) -> World {
    let name = format!("target/hard/{seed}-{}.aim", aimpire_core::RULES);
    if let Some(Ok(w)) = std::fs::read(&name).ok().map(|b| save::open(&b)) {
        return w;
    }
    let mut w = World::new(seed);
    (0..FROM).for_each(|_| day(&mut w));
    let _ = std::fs::create_dir_all("target/hard");
    let _ = std::fs::write(name, save::save(&w));
    w
}

/// The first `lands` lands from 900 on with hard winters. `each` tells of every third day.
pub fn run(lands: usize, each: bool) {
    let seeds: Vec<u64> = (0..).map(|k| (k + 900) * 7919 + 1).filter(|s| World::new(*s).land.island.nature.winters() < 6.6).take(lands).collect();
    let all: Vec<(String, [usize; 2], Vec<f32>)> = std::thread::scope(|s| {
        let lanes: Vec<_> = (0..4)
            .map(|c| {
                let seeds: Vec<u64> = seeds.iter().copied().skip(c).step_by(4).collect();
                s.spawn(move || seeds.into_iter().map(|seed| winter(seed, each)).collect::<Vec<_>>())
            })
            .collect();
        lanes.into_iter().flat_map(|l| l.join().unwrap()).collect()
    });
    all.iter().for_each(|a| print!("{}", a.0));
    let (before, died) = all.iter().fold((0, 0), |s, a| (s.0 + a.1[0], s.1 + a.1[1]));
    let mut shares: Vec<f32> = all.iter().flat_map(|a| a.2.clone()).collect();
    shares.sort_by(f32::total_cmp);
    let lands: Vec<String> = all.iter().map(|a| format!("{:.2}", a.1[1] as f32 / a.1[0] as f32)).collect();
    println!(
        "{died} of {before} died of want; share by land {}; share by people {}",
        lands.join(" "),
        shares.iter().map(|s| format!("{s:.2}")).collect::<Vec<_>>().join(" ")
    );
}

fn winter(seed: u64, each: bool) -> (String, [usize; 2], Vec<f32>) {
    let mut w = start(seed);
    let mut out = format!("land {seed}\n");
    let went_in = w.people.bodies.len();
    let of = |w: &World| -> Vec<usize> { (0..w.people.tribes.len()).map(|t| w.people.bodies.iter().filter(|b| b.tribe as usize == t).count()).collect() };
    let many = of(&w);
    let (mut lost, mut now, mut got) = (vec![0; 8], [0; 7], [0.0f32; 8]);
    let mut person_days = 0;
    for d in FROM..TO {
        let (told, before) = (w.people.tales.len(), w.people.tribes.iter().map(|t| t.fare.gave).collect::<Vec<_>>());
        person_days += w.people.bodies.len();
        day(&mut w);
        for (t, was) in w.people.tribes.iter().zip(&before) {
            FOODS.for_each(|f| got[f] += (t.fare.gave[f] - 0.8 * was[f]).max(0.0) / 0.8);
        }
        for t in w.people.tales.iter().skip(told) {
            if let What::Died { how, .. } = t.what {
                let k = match how {
                    How::Hunger => 0,
                    How::Cold => 1,
                    How::Thirst => 2,
                    How::Age => 3,
                    How::Struck | How::Fell => 4,
                    How::Mauled => 5,
                    How::Fought => 6,
                };
                now[k] += 1;
                if k < 3 {
                    lost[t.tribe as usize] += 1;
                }
            }
        }
        if (d + 1) % 3 != 0 || !each {
            continue;
        }
        let mut fat: Vec<f32> = w.people.bodies.iter().map(|b| b.fat).collect();
        fat.sort_by(f32::total_cmp);
        let at = |q: f32| fat.get((q * (fat.len() as f32 - 1.0).max(0.0)) as usize).copied().unwrap_or(0.0);
        let l = &w.land.island;
        let lived: Vec<_> = (0..w.people.tribes.len()).filter(|t| w.people.bodies.iter().any(|b| b.tribe as usize == *t)).collect();
        let gives: Vec<String> = [2, 3, 4, 5, 7]
            .map(|f| {
                format!(
                    "{:.2}",
                    lived.iter().map(|t| w.people.ground.around(&w.land, w.people.tribes[*t].home, f)).sum::<f32>() / lived.len().max(1) as f32
                )
            })
            .to_vec();
        let ate: Vec<String> = FOODS.map(|f| format!("{:.1}", got[f] / person_days as f32)).collect();
        let _ = writeln!(
            out,
            "  day {} {:5.1} degrees, {:2} people of build {:.3}, died {now:?}, fat {:.1} {:.1} {:.1}, ate a day {}, around home {}, ice {:.2}",
            d + 1,
            l.sky.heat,
            fat.len(),
            w.people.bodies.iter().map(|b| b.build).sum::<f32>() / fat.len().max(1) as f32,
            at(0.1),
            at(0.5),
            at(0.9),
            ate.join(" "),
            gives.join(" "),
            l.ice.iter().copied().fold(0.0, f32::max)
        );
        (now, got, person_days) = ([0; 7], [0.0; 8], 0);
    }
    let shares = many.iter().zip(&lost).filter(|m| *m.0 > 2).map(|(m, l)| (*l as f32 / *m as f32).min(1.0)).collect();
    (out, [went_in, lost.iter().sum()], shares)
}
