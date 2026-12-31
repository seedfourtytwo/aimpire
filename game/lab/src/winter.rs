//! What does winter cost, how much does a god save, and who is hit? Each land lives to day 60 once and then goes on three times: alone;
//! with Grow four metres beside every home once a week from day 74; and with praise, until winter starts, for whoever got food in a way
//! that lasts through winter.

use aimpire_core::{
    people::{Body, How, What},
    save,
    weather::DAY_STEPS,
    Deed, World,
};

/// Days of the first year: when the two lives part, when winter starts, and when everybody is counted for the last time.
const PART: u64 = 60;
const STARTS: u64 = 85;
const ENDS: u64 = 118;
/// Ways to get food that go on in the cold: fishing, small animals, roots. Fruit and strange food run out.
const LASTS: [usize; 4] = [2, 3, 4, 6];
/// From this part of their time spent on food that runs out, the page says that a people lives off it. The same in `page/winter.js`.
const LEAN: f32 = 0.4;

/// One people: how many on the first day of winter, dead of thirst, hunger and cold until the end, and how much they lived off what runs out.
type People = (usize, [usize; 3], f32);

fn day(w: &mut World) {
    (0..DAY_STEPS).for_each(|_| w.pass());
}

fn winter(mut w: World, god: usize) -> (Vec<People>, usize) {
    let mut before = vec![];
    for d in PART..ENDS {
        if god == 1 && d >= 74 && d % 7 == 4 {
            for home in w.people.tribes.iter().map(|t| t.home).collect::<Vec<_>>() {
                w.act(Deed::Grow {
                    at: [home[0] + 4.0, 0.0, home[1]].map(|v| (v * 1000.0) as i32),
                });
            }
        }
        if god == 2 && d < STARTS {
            for t in 0..w.people.tribes.len() {
                let good = |b: &&Body| b.tribe as usize == t && b.last.as_ref().is_some_and(|l| LASTS.contains(&l.0.doing) && l.0.gave[1] > 0.5);
                if let Some(who) = w.people.bodies.iter().find(good).map(|b| b.id) {
                    w.act(Deed::Praise { who, much: 800 });
                }
            }
        }
        day(&mut w);
        if d + 1 == STARTS {
            let count = |t| w.people.bodies.iter().filter(|b| b.tribe as usize == t).count();
            let lean = |s: &[f32]| (s[5] + s[7]) / s[2..8].iter().sum::<f32>().max(1.0);
            before = w.people.tribes.iter().enumerate().map(|(t, tribe)| (count(t), [0; 3], lean(&tribe.spent))).collect();
        }
    }
    for tale in w.people.tales.iter().filter(|t| t.step >= STARTS * DAY_STEPS) {
        let What::Died { how, god: false, .. } = tale.what else { continue };
        let (Some(people), Some(of)) = (before.get_mut(tale.tribe as usize), [How::Thirst, How::Hunger, How::Cold].iter().position(|h| *h == how)) else {
            continue;
        };
        people.1[of] += 1;
    }
    (before, w.people.bodies.len())
}

pub fn run(lands: u64) {
    let lands_from = std::env::args().nth(3).and_then(|a| a.parse().ok()).unwrap_or(0);
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get() as u64);
    let lived = |k: u64| {
        let mut w = World::new((k + lands_from) * 7919 + 1);
        (0..PART).for_each(|_| day(&mut w));
        let bytes = save::save(&w);
        [0, 1, 2].map(|god| winter(save::open(&bytes).unwrap_or_else(|_| panic!("a save just written")), god))
    };
    let mut all: Vec<_> = std::thread::scope(|s| {
        let work: Vec<_> = (0..cores)
            .map(|c| s.spawn(move || (c..lands).step_by(cores as usize).map(|k| (k, lived(k))).collect::<Vec<_>>()))
            .collect();
        work.into_iter().flat_map(|w| w.join().expect("a land")).collect()
    });
    all.sort_by_key(|a| a.0);
    for (arm, name) in ["no god", "Grow every week", "praise for food that lasts"].iter().enumerate() {
        let before: usize = all.iter().flat_map(|a| &a.1[arm].0).map(|p| p.0).sum();
        let after: usize = all.iter().map(|a| a.1[arm].1).sum();
        let dead = [0, 1, 2].map(|n| all.iter().flat_map(|a| &a.1[arm].0).map(|p| p.1[n]).sum::<usize>());
        println!("{name}: {before} people before, {after} after; died of thirst {}, hunger {}, cold {}", dead[0], dead[1], dead[2]);
        let each: Vec<String> = all.iter().map(|a| format!("{}>{}", a.1[arm].0.iter().map(|p| p.0).sum::<usize>(), a.1[arm].1)).collect();
        println!("  each land: {}", each.join(" "));
    }
    let peoples: Vec<&People> = all.iter().flat_map(|a| &a.1[0].0).filter(|p| p.0 >= 4).collect();
    for (says, danger) in [("lives off what runs out", true), ("lives off what lasts", false)] {
        let those: Vec<_> = peoples.iter().filter(|p| (p.2 >= LEAN) == danger).collect();
        let hit = those.iter().filter(|p| p.1.iter().sum::<usize>() * 4 >= p.0).count();
        println!("{says}: {} peoples of four or more, {hit} lost a quarter or more to want", those.len());
    }
}
