//! Why people beyond the sea die: a handful is put there, and every death is told with what water and food there was.

use aimpire_core::{
    people::{
        body::far,
        ground::{cell, middle},
        Goal, What,
    },
    weather::DAY_STEPS,
    World,
};

pub fn run(lands: u64, days: u64, from: u64) {
    std::thread::scope(|s| {
        for c in 0..3 {
            s.spawn(move || {
                for k in (c..lands).step_by(3) {
                    let mut w = World::new(600 + k * 7919);
                    (0..from * DAY_STEPS).for_each(|_| w.pass());
                    let over = |w: &World, at: [f32; 2]| w.land.island.beyond(cell(at));
                    let there: Vec<usize> = (0..w.land.island.plant.len()).filter(|i| w.land.island.beyond(*i) && w.land.island.is_land(*i)).collect();
                    let spot = there[there.len() / 2];
                    for b in w.people.bodies.iter_mut().filter(|b| b.days(w.step) > 15).take(5) {
                        (b.at, b.goal) = (middle(spot), Goal::Think);
                    }
                    let mut out = String::new();
                    let (mut dead, mut count) = ([0; 6], vec![]);
                    for day in from + 1..=from + days {
                        for _ in 0..DAY_STEPS {
                            let was: Vec<_> = w.people.bodies.iter().filter(|b| over(&w, b.at)).map(|b| (b.id, b.at, b.wants, b.tribe)).collect();
                            let told = w.step;
                            w.pass();
                            for t in w.people.tales.iter().rev().take_while(|t| t.step >= told) {
                                let What::Died { who, how, .. } = &t.what else { continue };
                                let Some((_, at, wants, tribe)) = was.iter().find(|b| b.0 == *who) else { continue };
                                dead[(*how as usize).min(5)] += 1;
                                let home = w.people.tribes[*tribe as usize].home;
                                let near = |r: f32| {
                                    there
                                        .iter()
                                        .filter(|i| far(middle(**i), home) < r)
                                        .map(|i| w.people.ground.gives(&w.land, *i, 0))
                                        .fold((0, 0.0f32), |a, g| (a.0 + u32::from(g > 0.3), a.1.max(g)))
                                };
                                let l = &w.land.island;
                                let damp: f32 = there.iter().map(|i| l.damp[*i] / l.soil[*i].max(0.05)).sum::<f32>() / there.len() as f32;
                                out += &format!(
                                    "\n   day {day} {how:?} people {tribe} wants {:.1?} home {:.0} m off, heat {:.0}; water in 10 m {:?}, in 26 m {:?}, damp {damp:.2}, pools {}",
                                    wants,
                                    far(*at, home),
                                    l.sky.heat,
                                    near(10.0),
                                    near(26.0),
                                    there.iter().filter(|i| l.pool[**i] > 0.03).count()
                                );
                            }
                        }
                        if day % 20 == 0 {
                            count.push(w.people.bodies.iter().filter(|b| over(&w, b.at)).count());
                        }
                    }
                    println!("land {k}: {} cells, alive there every 20 days {count:?}, dead by cause {dead:?}{out}", there.len());
                }
            });
        }
    });
}
