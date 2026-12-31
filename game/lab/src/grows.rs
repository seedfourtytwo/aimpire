//! What builds up inside a people over many days, with a god who does nothing and with one who does a kind and a harsh thing every day.

use aimpire_core::{
    beasts::{Wild, MOMENT},
    chance::Chance,
    craft::doings::DOINGS,
    land::Land,
    part::{Part, Shared},
    people::People,
    weather::{Dials, DAY_STEPS},
    Deed,
};
use std::collections::BTreeMap;

const SPAN: u64 = 10;

/// One tribe at the end of ten days: people, share born here, how far trust spreads, pairs that agree and that believe opposite things about
/// nature and about the god, how much one person's days differ from the tribe's (0 to 1), and how alike the tribe's days are to the ten before.
fn look(people: &People, tribe: u8, did: &BTreeMap<u32, [f32; DOINGS]>, before: &mut [f32; DOINGS]) -> Option<[f32; 10]> {
    let own: Vec<_> = people.bodies.iter().filter(|b| b.tribe == tribe).collect();
    let n = own.len() as f32;
    if own.len() < 4 {
        return None;
    }
    let mean = own.iter().map(|b| b.trust).sum::<f32>() / n;
    let spread = (own.iter().map(|b| (b.trust - mean).powi(2)).sum::<f32>() / n).sqrt();
    let mut pairs = [[0.0f32; 2]; 2];
    let mut met = 0.0f32;
    for (i, a) in own.iter().enumerate() {
        for b in &own[i + 1..] {
            met += 1.0;
            for x in a.beliefs.iter().filter(|x| x.how.abs() > 0.15) {
                for y in b.beliefs.iter().filter(|y| y.how.abs() > 0.15 && (y.cue, y.doing, y.god) == (x.cue, x.doing, x.god)) {
                    pairs[usize::from(x.god)][usize::from(x.how * y.how < 0.0)] += 1.0;
                }
            }
        }
    }
    let share = |d: &[f32; DOINGS]| d.map(|v| v / d.iter().sum::<f32>().max(1.0));
    let apart = |a: &[f32; DOINGS], b: &[f32; DOINGS]| a.iter().zip(b).map(|(x, y)| (x - y).abs()).sum::<f32>() / 2.0;
    let mut all = [0.0; DOINGS];
    own.iter().filter_map(|b| did.get(&b.id)).for_each(|d| (0..DOINGS).for_each(|k| all[k] += d[k]));
    let all = share(&all);
    let differ: Vec<f32> = own
        .iter()
        .filter_map(|b| did.get(&b.id))
        .filter(|d| d.iter().sum::<f32>() > 60.0)
        .map(|d| apart(&share(d), &all))
        .collect();
    let same = 1.0 - apart(&all, before);
    *before = all;
    let born = own.iter().filter(|b| b.born >= 0).count() as f32 / n;
    let differ = differ.iter().sum::<f32>() / (differ.len() as f32).max(1.0);
    Some([n, born, mean, spread, pairs[0][0] / met, pairs[0][1] / met, pairs[1][0] / met, pairs[1][1] / met, differ, same])
}

/// The god makes things grow near somebody in the morning and lets lightning strike near somebody later, close enough to be seen and too far
/// to hurt.
pub fn sign(people: &mut People, land: &mut Land, luck: &mut Chance, step: u64) {
    if step % (DAY_STEPS / 2) != DAY_STEPS / 24 * 6 || people.bodies.is_empty() {
        return;
    }
    let b = &people.bodies[luck.below(people.bodies.len())];
    let at = [(b.at[0] * 1000.0) as i32 + 5000, 0, (b.at[1] * 1000.0) as i32];
    let deed = if step % DAY_STEPS < DAY_STEPS / 2 { Deed::Grow { at } } else { Deed::Bolt { at } };
    people.deed(&deed, &mut Shared { step, land });
}

fn live(seed: u64, days: u64, acts: bool) -> Vec<[Option<[f32; 10]>; 2]> {
    let mut land = Land::new(seed, Dials::default());
    let mut people = People::new(seed, &land);
    let mut luck = Chance::new(seed, "signs", 0);
    let (mut did, mut before, mut out) = (BTreeMap::<u32, [f32; DOINGS]>::new(), [[0.0; DOINGS]; 2], vec![]);
    for step in (0..days * DAY_STEPS).step_by(people.every() as usize) {
        if step % DAY_STEPS == 0 {
            land.pass_day();
        }
        if step.is_multiple_of(MOMENT) {
            Wild.turn(&mut Shared { step, land: &mut land });
        }
        people.turn(&mut Shared { step, land: &mut land });
        if acts {
            sign(&mut people, &mut land, &mut luck, step);
        }
        for l in people.bodies.iter().filter_map(|b| b.last.as_ref()).filter(|l| l.0.step == step) {
            did.entry(l.0.who).or_default()[l.0.doing] += 1.0;
        }
        if (step + people.every()) % (SPAN * DAY_STEPS) < people.every() {
            out.push([0u8, 1].map(|t| look(&people, t, &did, &mut before[t as usize])));
            did.clear();
        }
    }
    out
}

pub fn run(worlds: u64, days: u64) {
    for acts in [false, true] {
        println!("{}", if acts { "a kind and a harsh sign every day" } else { "no god" });
        println!("   day people  born trust spread | nature agree oppose | god agree oppose | person differs, tribe same as before");
        let next = std::sync::atomic::AtomicU64::new(1);
        let work = || {
            let seeds = std::iter::from_fn(|| Some(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)).filter(|s| *s <= worlds));
            seeds.map(|s| live(s, days, acts)).collect::<Vec<_>>()
        };
        let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
        let all: Vec<_> = std::thread::scope(|s| {
            let hands: Vec<_> = (0..cores).map(|_| s.spawn(work)).collect();
            hands.into_iter().flat_map(|h| h.join().expect("a land crashed")).collect()
        });
        for t in 0..(days / SPAN) as usize {
            let rows: Vec<[f32; 10]> = all.iter().filter_map(|w| w.get(t)).flatten().flatten().copied().collect();
            let m = |k: usize| rows.iter().map(|r| r[k]).sum::<f32>() / rows.len().max(1) as f32;
            println!(
                "  {:4} {:6.1} {:5.2} {:5.2} {:6.2} | {:12.2} {:6.2} | {:9.2} {:6.2} | {:14.2} {:10.2}   ({} tribes)",
                (t as u64 + 1) * SPAN,
                m(0),
                m(1),
                m(2),
                m(3),
                m(4),
                m(5),
                m(6),
                m(7),
                m(8),
                m(9),
                rows.len()
            );
        }
    }
}
