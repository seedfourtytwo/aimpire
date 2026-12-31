//! What does a god's praise do to a people on the island? Nobody, one who praises whatever they see, one who praises what does good,
//! one who praises good climbing only, and one who scolds a lot.

use aimpire_core::{
    beasts::{Wild, MOMENT},
    chance::Chance,
    craft::doings::DOINGS,
    deed::Deed,
    land::Land,
    part::{Part, Shared},
    people::{How, People, What},
    weather::{Dials, DAY_STEPS},
};

#[derive(Clone, Copy, Debug, PartialEq)]
enum God {
    Nobody,
    Everything,
    Useful,
    Climbing,
    Scolds,
}

/// Seconds between two praises: a busy player.
const EVERY: u64 = 8 * 60;

#[derive(Default)]
struct Sum {
    lives: f32,
    lack: f32,
    died: f32,
    good: f32,
    best: f32,
    last: f32,
    did: [f32; DOINGS],
}

fn one(seed: u64, days: u64, god: God) -> Sum {
    let mut land = Land::new(seed, Dials::default());
    let mut people = People::new(seed, &land);
    let (mut luck, mut sum) = (Chance::new(seed, "god", 0), Sum::default());
    for step in (0..days * DAY_STEPS).step_by(people.every() as usize) {
        if step % DAY_STEPS == 0 {
            land.pass_day();
            sum.lives += people.bodies.len() as f32;
            sum.lack += people.bodies.iter().map(|b| b.wants.iter().sum::<f32>() / 3.0).sum::<f32>();
        }
        if step.is_multiple_of(MOMENT) {
            Wild.turn(&mut Shared { step, land: &mut land });
        }
        people.turn(&mut Shared { step, land: &mut land });
        for (t, _) in people.bodies.iter().filter_map(|b| b.last.as_ref()).filter(|l| l.0.step == step) {
            sum.did[t.doing] += 1.0;
            sum.good += t.gave.iter().map(|g| g.max(0.0)).sum::<f32>();
        }
        sum.died += people.tales.iter().filter(|t| t.step == step && matches!(t.what, What::Died { how, .. } if how != How::Age)).count() as f32;
        // The god only plays with the first tribe, as somebody at a screen does with those in front of them.
        if god != God::Nobody && step % EVERY == 0 {
            let fresh = people.bodies.iter().filter(|b| b.tribe == 0).filter_map(|b| b.last.as_ref()).filter(|l| step < l.0.step + EVERY);
            let fits: Vec<u32> = fresh
                .filter(|l| match god {
                    God::Useful => l.0.gave.iter().sum::<f32>() > 0.5,
                    God::Climbing => l.0.doing == 5 && l.0.gave[1] > 0.3,
                    _ => true,
                })
                .map(|l| l.0.who)
                .collect();
            if !fits.is_empty() {
                let (who, much) = (fits[luck.below(fits.len())], if god == God::Scolds { -900 } else { 900 });
                people.deed(&Deed::Praise { who, much }, &mut Shared { step, land: &mut land });
            }
        }
    }
    sum.good += people.speech.extra;
    let best = |t: usize| (0..DOINGS).filter_map(|d| people.best(t as u8, d)).map(|(_, w)| w.gave.iter().sum::<f32>()).sum::<f32>();
    (sum.best, sum.last) = (best(0), best(1));
    sum
}

pub fn run(worlds: u64, days: u64, only: Option<&str>) {
    for god in [God::Nobody, God::Everything, God::Useful, God::Climbing, God::Scolds]
        .into_iter()
        .filter(|g| only.is_none_or(|o| format!("{g:?}").starts_with(o)))
    {
        let cores = std::thread::available_parallelism().map_or(1, |n| n.get() as u64);
        let all: Vec<Sum> = std::thread::scope(|s| {
            let work = |c: u64| move || (c..worlds).step_by(cores as usize).map(|w| one(w + 1, days, god)).collect::<Vec<_>>();
            let hands: Vec<_> = (0..cores).map(|c| s.spawn(work(c))).collect();
            hands.into_iter().flat_map(|h| h.join().expect("a land crashed")).collect()
        });
        let spread = |f: fn(&Sum) -> f32| {
            let each: Vec<f32> = all.iter().map(f).collect();
            let mean = each.iter().sum::<f32>() / each.len() as f32;
            let error = (each.iter().map(|g| (g - mean).powi(2)).sum::<f32>() / (each.len().max(2) - 1) as f32 / each.len() as f32).sqrt();
            format!("{mean:.2} ± {error:.2}")
        };
        let did: f32 = all.iter().flat_map(|s| s.did).sum();
        println!(
            "{god:?}: what they can make {} (the other tribe {}), good a day {}, lack {}, deaths of want per 100 days {}, people {}, doings {:?}",
            spread(|s| s.best),
            spread(|s| s.last),
            spread(|s| s.good / s.lives),
            spread(|s| s.lack / s.lives),
            spread(|s| s.died / s.lives * 100.0),
            spread(|s| s.lives),
            std::array::from_fn::<f32, DOINGS, _>(|n| (all.iter().map(|s| s.did[n]).sum::<f32>() / did * 100.0).round())
        );
    }
}
