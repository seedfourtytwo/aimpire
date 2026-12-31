//! Do peoples split, when, and over what? Each land lives with likings as they are and with likings that fall on anybody (`shuffled`),
//! each with no god and with one who does a kind and a harsh thing near somebody every day.

use crate::grows::sign;
use aimpire_core::{
    beasts::{Wild, MOMENT},
    chance::Chance,
    craft::doings::DOINGS,
    land::Land,
    part::{Part, Shared},
    people::{Body, People, What},
    weather::{Dials, DAY_STEPS},
};

const HOWS: [&str; 6] = ["no kin", "no help", "no views", "no signs", "likings as they are", "likings fall on anybody"];

#[derive(Default)]
struct Life {
    /// For each split: the day, how many left, how deep the rift was three days before.
    splits: Vec<[f32; 3]>,
    /// Opposite and shared beliefs for each pair the evening before: inside the groups, and across.
    beliefs: Vec<[f32; 4]>,
    /// The deepest rift of each people each day, and the mean liking between two grown people.
    deep: Vec<f32>,
    likes: Vec<f32>,
    people: f32,
    left: usize,
    peoples: usize,
    gone: usize,
    /// For each people that left another and lives: days since, and of the doings both have a word for, how many share it.
    words: Vec<[f32; 2]>,
}

/// Beliefs two people share and hold the opposite way.
fn views(a: &Body, b: &Body) -> [f32; 2] {
    let mut is = [0.0; 2];
    for x in a.beliefs.iter().filter(|x| x.how.abs() > 0.15) {
        for y in b.beliefs.iter().filter(|y| y.how.abs() > 0.15 && (y.cue, y.doing, y.god) == (x.cue, x.doing, x.god)) {
            is[usize::from(x.how * y.how > 0.0)] += 1.0;
        }
    }
    is
}

fn live(seed: u64, days: u64, acts: bool, how: usize) -> Life {
    let mut land = Land::new(seed, Dials::default());
    let mut people = People::new(seed, &land);
    people.shuffled = how == 5;
    if how < 4 {
        people.ties[how] = false;
    }
    let mut luck = Chance::new(seed, "signs", 0);
    let mut life = Life::default();
    // What each people's rift looked like on the last evenings, and what the groups believed then.
    let mut past: Vec<Vec<(f32, [f32; 4])>> = vec![vec![]; 8];
    for step in (0..days * DAY_STEPS).step_by(people.every() as usize) {
        if step % DAY_STEPS == 0 {
            for (t, tribe) in people.tribes.iter().enumerate() {
                let own: Vec<&Body> = people.bodies.iter().filter(|b| b.tribe as usize == t && b.days(step) >= 10).collect();
                let (mut sum, mut pairs) = ([0.0f32; 4], [0.0f32; 2]);
                for (n, a) in own.iter().enumerate() {
                    for b in &own[n + 1..] {
                        life.likes.push(a.likes(b.id));
                        let across = usize::from(tribe.rift.group.contains(&a.id) != tribe.rift.group.contains(&b.id));
                        let v = views(a, b);
                        pairs[across] += 1.0;
                        sum[across * 2] += v[0];
                        sum[across * 2 + 1] += v[1];
                    }
                }
                let each = [0, 1, 2, 3].map(|k| sum[k] / pairs[k / 2].max(1.0));
                past[t].push((tribe.rift.deep, each));
                life.deep.push(tribe.rift.deep);
            }
            land.pass_day();
        }
        if step.is_multiple_of(MOMENT) {
            Wild.turn(&mut Shared { step, land: &mut land });
        }
        people.turn(&mut Shared { step, land: &mut land });
        if acts {
            sign(&mut people, &mut land, &mut luck, step);
        }
        for t in people.tales.iter().rev().take_while(|t| t.step == step) {
            match t.what {
                What::Left { from, many, .. } => {
                    let before = &past[from as usize];
                    life.splits.push([(step / DAY_STEPS) as f32, f32::from(many), before[before.len().saturating_sub(3)].0]);
                    life.beliefs.push(before[before.len() - 1].1);
                }
                What::Gone => life.gone += 1,
                _ => {}
            }
        }
        life.people += people.bodies.len() as f32 / (days * DAY_STEPS / people.every()) as f32;
    }
    for t in &people.tales {
        let What::Left { from, .. } = t.what else { continue };
        let word = |tribe: u8, d: usize| {
            let mut count = std::collections::BTreeMap::<u16, usize>::new();
            let own = people.bodies.iter().filter(|b| b.tribe == tribe).filter_map(|b| b.tongue.word_for(d));
            own.for_each(|w| *count.entry(w.0).or_default() += 1);
            count.into_iter().max_by_key(|c| c.1).map(|c| c.0)
        };
        let both: Vec<bool> = (0..DOINGS).filter_map(|d| Some(word(t.tribe, d)? == word(from, d)?)).collect();
        if !both.is_empty() {
            let same = both.iter().filter(|s| **s).count() as f32 / both.len() as f32;
            life.words.push([(days - t.step / DAY_STEPS) as f32, same]);
        }
    }
    life.left = people.bodies.len();
    life.peoples = people.tribes.len();
    life
}

/// `only` picks one of `HOWS`, and leaves the god out.
pub fn run(worlds: u64, days: u64, only: Option<usize>) {
    for (acts, how) in [false, true].into_iter().flat_map(|a| [4, 5, 0, 1, 2, 3].map(|h| (a, h))) {
        if how == 3 && !acts || only.is_some_and(|o| o != how || acts) {
            continue;
        }
        let next = std::sync::atomic::AtomicU64::new(1);
        let work = || {
            let seeds = std::iter::from_fn(|| Some(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)).filter(|s| *s <= worlds));
            seeds.map(|s| live(s, days, acts, how)).collect::<Vec<_>>()
        };
        let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
        let all: Vec<Life> = std::thread::scope(|s| {
            let hands: Vec<_> = (0..cores).map(|_| s.spawn(work)).collect();
            hands.into_iter().flat_map(|h| h.join().expect("a land crashed")).collect()
        });
        println!("{}, {}", if acts { "a kind and a harsh sign every day" } else { "no god" }, HOWS[how]);
        let splits: Vec<[f32; 3]> = all.iter().flat_map(|l| l.splits.clone()).collect();
        let split = all.iter().filter(|l| !l.splits.is_empty()).count();
        println!(
            "    {} splits, on {split} of {worlds} lands; {} peoples died out; people on a land {:.1}, at the end {:.1}",
            splits.len(),
            all.iter().map(|l| l.gone).sum::<usize>(),
            all.iter().map(|l| l.people).sum::<f32>() / worlds as f32,
            all.iter().map(|l| l.left).sum::<usize>() as f32 / worlds as f32
        );
        println!(
            "    days since a split, and how many words both still share: {:.1?}",
            all.iter().flat_map(|l| l.words.clone()).collect::<Vec<_>>()
        );
        println!("    day, how many left, how deep the rift was three days before: {:.1?}", splits);
        let beliefs: Vec<[f32; 4]> = all.iter().flat_map(|l| l.beliefs.clone()).collect();
        let b = |k: usize| beliefs.iter().map(|b| b[k]).sum::<f32>() / beliefs.len().max(1) as f32;
        println!(
            "    the evening before, each pair: opposite beliefs {:.2} inside a group and {:.2} across, shared {:.2} and {:.2}",
            b(0),
            b(2),
            b(1),
            b(3)
        );
        let part = |mut v: Vec<f32>| {
            v.sort_by(f32::total_cmp);
            [0.05, 0.25, 0.5, 0.75, 0.95].map(|p| v.get((v.len() as f32 * p) as usize).copied().unwrap_or(0.0))
        };
        println!(
            "    likings, from the lowest twentieth to the highest: {:.2?}",
            part(all.iter().flat_map(|l| l.likes.clone()).collect())
        );
        println!("    how deep the rifts are: {:.2?}", part(all.iter().flat_map(|l| l.deep.clone()).collect()));
    }
}
