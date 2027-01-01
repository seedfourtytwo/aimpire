//! What moves do people make against a lack, which of them last, and what do they cost? Each land lives with rites and without.
//! With `god`, rain is sent after every second rite for water, to see whether an answer makes a rite last.

use aimpire_core::{people::rites::HOLDS, weather::DAY_STEPS, Deed, World};

const MOVES: [&str; 7] = ["arms", "bow", "stamp", "turn", "sway", "crouch", "beat"];
const LACKS: [&str; 4] = ["water", "food", "warmth", "mercy"];

fn live(seed: u64, days: u64, rites: bool, god: bool) -> (World, Vec<usize>, [f32; 2]) {
    let mut w = World::new(seed);
    w.people.rites = rites;
    let (mut people, mut asked, mut dances) = (vec![], 0, [0.0; 2]);
    let mut last = 0;
    for step in 0..days * DAY_STEPS {
        w.pass();
        if step % 60 == 0 {
            let on: Vec<_> = w
                .people
                .bodies
                .iter()
                .filter_map(|b| {
                    if let aimpire_core::people::Goal::Rite { led, lack, .. } = b.goal {
                        Some((led, lack, b.at))
                    } else {
                        None
                    }
                })
                .collect();
            dances[0] += on.len() as f32;
            dances[1] += on.iter().filter(|o| o.0).count() as f32;
            if let Some(o) = on.iter().find(|o| god && o.0 && o.1 == 0 && step > last + 1500) {
                last = step;
                asked += 1;
                if asked % 2 == 0 {
                    w.act(Deed::Rain {
                        at: [(o.2[0] * 1000.0) as i32, 0, (o.2[1] * 1000.0) as i32],
                    });
                }
            }
        }
        if step % (DAY_STEPS * 20) == DAY_STEPS * 20 - 1 {
            people.push(w.people.bodies.len());
        }
    }
    (w, people, dances)
}

pub fn run(lands: u64, days: u64, from: u64, god: bool) {
    let mut sums = [0.0f32; 4];
    for first in (from..from + lands).step_by(4) {
        let worlds = std::thread::scope(|s| {
            let all: Vec<_> = (first..(first + 4).min(from + lands))
                .map(|seed| s.spawn(move || (seed, live(seed, days, true, god), live(seed, days, false, false).1)))
                .collect();
            all.into_iter().map(|h| h.join().expect("a land")).collect::<Vec<_>>()
        });
        for (seed, (w, people, dances), without) in worlds {
            let mean = |v: &[usize]| v.iter().sum::<usize>() as f32 / v.len().max(1) as f32;
            sums[0] += mean(&people);
            sums[1] += mean(&without);
            println!(
                "land {seed}: people {people:?}, without rites {without:?}; {:.0} rites a day, {:.1} in each",
                dances[1] / 12.0 / days as f32,
                dances[0] / dances[1].max(1.0)
            );
            for (t, tribe) in w.people.tribes.iter().enumerate() {
                let own: Vec<_> = w.people.bodies.iter().filter(|b| b.tribe as usize == t).collect();
                for (l, lack) in LACKS.iter().enumerate() {
                    let held = |c: &&aimpire_core::people::rites::Custom| own.iter().filter(|b| b.devout.best(l as u8).is_some_and(|r| r.moves == c.moves && r.faith > HOLDS)).count();
                    if let Some(c) = tribe.customs.iter().filter(|c| c.lack as usize == l).max_by_key(held).filter(|c| held(c) > 0) {
                        println!(
                            "   people {t} for {lack}: {} by {} of {}, done {}, came {}, god {}, first day {}",
                            c.moves.map(|m| MOVES[m as usize]).join(" "),
                            held(&c),
                            own.len(),
                            c.times,
                            c.came,
                            c.god,
                            c.first / DAY_STEPS
                        );
                        sums[2] += 1.0;
                        sums[3] += held(&c) as f32 / own.len() as f32;
                    }
                }
            }
        }
    }
    let n = lands as f32;
    println!(
        "people alive on average: {:.1} with rites, {:.1} without; {:.1} customs a land, held by {:.0}% of a people",
        sums[0] / n,
        sums[1] / n,
        sums[2] / n,
        100.0 * sums[3] / sums[2].max(1.0)
    );
}
