//! What do people come to believe, is it so, do two peoples believe the same, and what does believing cost them?

use aimpire_core::{
    beasts::{Wild, MOMENT},
    craft::doings::DOINGS,
    land::Land,
    part::{Part, Shared},
    people::{
        beliefs::{Belief, Cue},
        How, People, What,
    },
    weather::{Dials, DAY_STEPS},
};
use std::collections::BTreeMap;

/// In words, for whoever runs the lab. The order of `craft/doings.rs`.
const NAMES: [&str; DOINGS] = [
    "drinking",
    "lying under",
    "floating",
    "swinging",
    "pushing",
    "climbing",
    "the shallows",
    "eating",
    "burning",
    "wearing",
    "putting by",
];

/// A real difference in what the land gives smaller than this is none.
const REAL: f32 = 0.05;

#[derive(Default)]
struct Sum {
    lives: f32,
    good: f32,
    lack: [f32; 3],
    died: f32,
    did: [f32; DOINGS],
    /// Beliefs held at the end, how many came from somebody else, and how many are right, wrong about the sign, or about nothing real.
    held: f32,
    told: f32,
    right: f32,
    wrong: f32,
    nothing: f32,
    /// Beliefs shared by at least half of one tribe, how many of those the other tribe shares, and how many it believes the opposite of.
    common: f32,
    both: f32,
    opposite: f32,
    lines: Vec<String>,
}

type Creed = BTreeMap<(usize, u8), (f32, usize)>;

/// What most of a tribe believes: the mean of how sure they are and how many hold it.
fn creed(people: &People, tribe: u8) -> (Creed, usize) {
    let own: Vec<_> = people.bodies.iter().filter(|b| b.tribe == tribe).collect();
    let mut all = Creed::new();
    for b in own.iter().flat_map(|b| &b.beliefs).filter(|b| !b.god) {
        let e = all.entry((b.cue as usize, b.doing)).or_default();
        *e = (e.0 + b.how, e.1 + 1);
    }
    all.retain(|_, e| e.1 * 2 >= own.len());
    all.values_mut().for_each(|e| e.0 /= e.1 as f32);
    (all, own.len())
}

fn one(seed: u64, days: u64, superstitious: bool, show: bool) -> Sum {
    let mut land = Land::new(seed, Dials::default());
    let mut people = People::new(seed, &land);
    people.superstitious = superstitious;
    let mut sum = Sum::default();
    for step in (0..days * DAY_STEPS).step_by(people.every() as usize) {
        if step % DAY_STEPS == 0 {
            land.pass_day();
            sum.lives += people.bodies.len() as f32;
            (0..3).for_each(|n| sum.lack[n] += people.bodies.iter().map(|b| b.wants[n]).sum::<f32>());
        }
        if step.is_multiple_of(MOMENT) {
            Wild.turn(&mut Shared { step, land: &mut land });
        }
        people.turn(&mut Shared { step, land: &mut land });
        people
            .bodies
            .iter()
            .filter_map(|b| b.last.as_ref())
            .filter(|l| l.0.step == step)
            .for_each(|l| sum.did[l.0.doing] += 1.0);
        sum.died += people.tales.iter().filter(|t| t.step == step && matches!(t.what, What::Died { how, .. } if how != How::Age)).count() as f32;
        sum.good += people
            .bodies
            .iter()
            .filter_map(|b| b.last.as_ref())
            .filter(|l| l.0.step == step)
            .map(|l| l.0.gave.iter().map(|g| g.max(0.0)).sum::<f32>())
            .sum::<f32>();
    }
    sum.good += people.speech.extra;
    let truth = |tribe: u8, cue: Cue, doing: u8| people.tribes[tribe as usize].record.truth(cue, doing as usize);
    for (tribe, b) in people.bodies.iter().flat_map(|p| p.beliefs.iter().map(|b: &Belief| (p.tribe, b))).filter(|b| !b.1.god) {
        sum.held += 1.0;
        sum.told += f32::from(u8::from(b.from.is_some()));
        match truth(tribe, b.cue, b.doing) {
            Some(t) if t.abs() < REAL => sum.nothing += 1.0,
            Some(t) if t * b.how > 0.0 => sum.right += 1.0,
            Some(_) => sum.wrong += 1.0,
            None => {}
        }
    }
    let creeds = [creed(&people, 0), creed(&people, 1)];
    for t in 0..2 {
        for (key, (how, many)) in &creeds[t].0 {
            sum.common += 1.0;
            if let Some(other) = creeds[1 - t].0.get(key) {
                sum.both += f32::from(u8::from(other.0 * how > 0.0));
                sum.opposite += f32::from(u8::from(other.0 * how < 0.0));
            }
            if show {
                let real = people.tribes[t].record.truth(aimpire_core::people::beliefs::CUES[key.0], key.1 as usize);
                let cue = aimpire_core::people::beliefs::CUES[key.0];
                sum.lines.push(format!(
                    "  land {seed} tribe {t}: {many} of {} believe {} goes {} when {cue:?} ({:.2}); really {}",
                    creeds[t].1,
                    NAMES[key.1 as usize],
                    if *how > 0.0 { "well" } else { "badly" },
                    how,
                    real.map_or("unknown".into(), |r| format!("{r:+.2}"))
                ));
            }
        }
    }
    sum
}

pub fn run(worlds: u64, days: u64) {
    for superstitious in [true, false] {
        let cores = std::thread::available_parallelism().map_or(1, |n| n.get() as u64);
        let all: Vec<Sum> = std::thread::scope(|s| {
            let work = |c: u64| move || (c..worlds).step_by(cores as usize).map(|w| one(w + 1, days, superstitious, superstitious && w < 1)).collect::<Vec<_>>();
            let hands: Vec<_> = (0..cores).map(|c| s.spawn(work(c))).collect();
            hands.into_iter().flat_map(|h| h.join().expect("a land crashed")).collect()
        });
        all.iter().flat_map(|s| &s.lines).for_each(|l| println!("{l}"));
        let add = |f: fn(&Sum) -> f32| all.iter().map(f).sum::<f32>();
        let each: Vec<f32> = all.iter().map(|s| s.good / s.lives).collect();
        let mean = each.iter().sum::<f32>() / each.len() as f32;
        let error = (each.iter().map(|g| (g - mean).powi(2)).sum::<f32>() / (each.len().max(2) - 1) as f32 / each.len() as f32).sqrt();
        println!("beliefs {}: good a day {mean:.2} give or take {error:.2}", if superstitious { "steer them" } else { "change nothing" });
        let did: f32 = all.iter().flat_map(|s| s.did).sum();
        println!(
            "    lack of water, food, warmth {:?}, deaths of want per 100 days lived {:.2}, share of each doing {:?}",
            [0, 1, 2].map(|n| (all.iter().map(|s| s.lack[n]).sum::<f32>() / add(|s| s.lives) * 100.0).round()),
            add(|s| s.died) / add(|s| s.lives) * 100.0,
            std::array::from_fn::<f32, DOINGS, _>(|n| (all.iter().map(|s| s.did[n]).sum::<f32>() / did * 100.0).round())
        );
        let (held, known) = (add(|s| s.held), add(|s| s.right + s.wrong + s.nothing).max(1.0));
        println!(
            "    {:.1} beliefs each, {:.0}% heard from others; right {:.0}%, wrong way round {:.0}%, about nothing real {:.0}%, can't be told {:.0}%",
            held / (add(|s| s.lives) / days as f32),
            add(|s| s.told) / held * 100.0,
            add(|s| s.right) / known * 100.0,
            add(|s| s.wrong) / known * 100.0,
            add(|s| s.nothing) / known * 100.0,
            (1.0 - known / held) * 100.0
        );
        println!(
            "    held by half a tribe: {:.1} for each tribe, the other tribe agrees on {:.0}% and believes the opposite of {:.0}%",
            add(|s| s.common) / worlds as f32 / 2.0,
            add(|s| s.both) / add(|s| s.common).max(1.0) * 100.0,
            add(|s| s.opposite) / add(|s| s.common).max(1.0) * 100.0
        );
    }
}
