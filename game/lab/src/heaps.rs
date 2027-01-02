//! Who starves beside food: for everybody who dies of hunger, what is put by near their home, and further off where they no longer look.

use aimpire_core::{
    people::{body::far, How, What},
    weather::DAY_STEPS,
    World,
};

pub fn run(lands: u64, days: u64) {
    println!("land: hungry deaths; at how many of them a meal or more was put by within 8 m of their home, by others within 8 m of theirs, left behind by nobody's home; and that food on average");
    std::thread::scope(|s| {
        for c in 0..4 {
            s.spawn(move || {
                for k in (c..lands).step_by(4) {
                    let mut w = World::new((k + 300) * 7919 + 1);
                    let (mut died, mut times, mut food, mut big) = (0, [0; 3], [0.0; 3], 0);
                    for _ in 0..days * DAY_STEPS {
                        w.pass();
                        let now = w.step;
                        let lives = |t: usize| w.people.bodies.iter().any(|b| b.tribe as usize == t);
                        for t in w.people.tales.iter().rev().take_while(|t| t.step + 1 >= now) {
                            if !matches!(t.what, What::Died { how: How::Hunger, .. }) {
                                continue;
                            }
                            died += 1;
                            let near = |t: usize, at: [f32; 2]| far(w.people.tribes[t].home, at) < 8.0;
                            let mut lies = [0.0; 3];
                            for s in &w.people.stores.all {
                                let whose = if near(t.tribe as usize, s.at) {
                                    0
                                } else if (0..w.people.tribes.len()).any(|o| lives(o) && near(o, s.at)) {
                                    1
                                } else {
                                    2
                                };
                                lies[whose] += s.food;
                            }
                            for n in 0..3 {
                                times[n] += u32::from(lies[n] > 1.5);
                                food[n] += lies[n];
                            }
                            big += u32::from(lies[1] + lies[2] > 16.0);
                        }
                    }
                    println!("{k}: {died}; {times:?}; {:.1?}; more than 16 out of reach {big}", food.map(|f: f32| f / died.max(1) as f32));
                }
            });
        }
    });
}
