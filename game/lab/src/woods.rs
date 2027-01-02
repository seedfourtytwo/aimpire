//! What sorts of plants there are on a land over the years, near homes and elsewhere, with people and without.

use aimpire_core::{
    land::{Land, GAP, SIDE},
    weather::DAY_STEPS,
    World,
};

/// Share of each sort and how tall, over the cells chosen, and how many of them are mostly bushes or fruit.
fn tell(land: &Land, near: impl Fn(usize) -> bool) -> String {
    let l = &land.island;
    let (mut all, mut sum, mut tall, mut fruity) = (0.0f32, [0.0f32; 4], 0.0, 0);
    for i in (0..SIDE * SIDE).filter(|i| l.is_land(*i) && l.plant[*i] > 0.3 && near(*i)) {
        all += 1.0;
        (0..4).for_each(|s| sum[s] += l.sorts[i][s]);
        tall += l.tall[i];
        fruity += u32::from(l.sorts[i][3] > 0.3);
    }
    let all = all.max(1.0);
    format!(
        "{all:4.0} cells, bush {:.2} needle {:.2} leaf {:.2} fruit {:.2}, tall {:.2}, groves {fruity}",
        sum[0] / all,
        sum[1] / all,
        sum[2] / all,
        sum[3] / all,
        tall / all
    )
}

pub fn run(lands: u64, days: u64) {
    std::thread::scope(|s| {
        for k in 0..lands.min(4) {
            s.spawn(move || {
                let mut w = World::new((k + 900) * 7919 + 1);
                let mut out = String::new();
                let mut homes: Vec<[f32; 2]> = vec![];
                for day in 0..=days {
                    if day.is_multiple_of(60) || day == 1 {
                        let close = |i: usize| {
                            let at = [i % SIDE, i / SIDE].map(|v| v as f32 * GAP - Land::reach());
                            homes.iter().any(|h| (h[0] - at[0]).powi(2) + (h[1] - at[1]).powi(2) < 64.0)
                        };
                        let packed = w.land.marks.packed.iter().filter(|p| **p > 0.3).count();
                        out += &format!(
                            "land {k} day {day:3} people {:2} packed {packed:4}\n   near homes {}\n   elsewhere  {}\n",
                            w.people.bodies.len(),
                            tell(&w.land, close),
                            tell(&w.land, |i| !close(i))
                        );
                    }
                    for t in &w.people.tribes {
                        if !homes.iter().any(|h| (h[0] - t.home[0]).powi(2) + (h[1] - t.home[1]).powi(2) < 9.0) {
                            homes.push(t.home);
                        }
                    }
                    (0..DAY_STEPS).for_each(|_| w.pass());
                }
                print!("{out}");
            });
        }
    });
}
