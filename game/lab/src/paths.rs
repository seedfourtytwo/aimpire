//! Does every land go its own way? For many lands, and for the same land with other luck: how each people spends its days, what each doing is
//! done with, and in which order people become good at things. One line a people and day, as it happens; the sums come at the end.

use aimpire_core::{
    craft::{doings::DOINGS, Thing},
    save,
    weather::DAY_STEPS,
    World,
};
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

pub const DAYS: [u64; 4] = [30, 60, 120, 240];
/// Someone is good at a doing from this worth on, and a people once a third of them are.
const GOOD: f32 = 0.8;

/// One people on one day.
#[derive(Clone)]
struct Seen {
    alive: f32,
    /// Shares of their last twenty days or so.
    did: [f32; DOINGS],
    /// What the best thing for each doing is mostly made of, as the bits of `Kind::from`, and its width and height. None if they have none.
    with: [Option<(u32, usize, usize)>; DOINGS],
    /// The doings in the order in which a third of them became good at it.
    order: Vec<usize>,
}

fn seen_as(o: &Thing) -> Option<(u32, usize, usize)> {
    let side = aimpire_core::craft::thing::S;
    let full: Vec<usize> = (0..aimpire_core::craft::thing::N).filter(|i| o.full(*i)).collect();
    let many = |f: u32| full.iter().filter(|i| o.at(**i).is_some_and(|k| k.from == f)).count();
    let most = o.kinds.iter().map(|k| k.from).max_by_key(|f| (many(*f), *f))?;
    let span = |f: fn(usize, usize) -> usize| {
        let v = full.iter().map(|i| f(*i, side));
        v.clone().max().unwrap_or(0) - v.min().unwrap_or(0) + 1
    };
    Some((most, span(|i, s| i % s), span(|i, s| i / s)))
}

fn live(mut w: World, until: u64) -> Vec<Vec<Seen>> {
    let (mut out, mut did, mut order) = (vec![], vec![[0.0f32; DOINGS]; 8], vec![vec![]; 8]);
    while w.step < until * DAY_STEPS {
        let now = w.step;
        w.pass();
        for (tried, _) in w.people.bodies.iter().filter_map(|b| b.last.as_ref()).filter(|l| l.0.step == now) {
            if let Some(b) = w.people.body(tried.who) {
                did[b.tribe as usize][tried.doing] += 1.0;
            }
        }
        if !w.step.is_multiple_of(DAY_STEPS) {
            continue;
        }
        let own = |t: usize| w.people.bodies.iter().filter(move |b| b.tribe as usize == t);
        for (t, order) in order.iter_mut().enumerate().take(w.people.tribes.len()) {
            let all = own(t).count();
            for d in 0..DOINGS {
                let good = own(t).filter_map(|b| w.people.minds.person(b.id)).filter(|p| p.best(d) >= GOOD).count();
                if !order.contains(&d) && good * 3 >= all.max(1) && good > 0 {
                    order.push(d);
                }
            }
        }
        if DAYS.contains(&(w.step / DAY_STEPS)) {
            let peoples = (0..w.people.tribes.len()).filter(|t| own(*t).count() > 0);
            let seen = |t: usize| {
                let sum = did[t].iter().sum::<f32>().max(1.0);
                Seen {
                    alive: own(t).count() as f32,
                    did: did[t].map(|v| v / sum),
                    with: std::array::from_fn(|d| w.people.best(t as u8, d).and_then(|(_, b)| seen_as(&b.thing))),
                    order: order[t].clone(),
                }
            };
            out.push(peoples.map(seen).collect());
        }
        did.iter_mut().flatten().for_each(|d| *d *= 0.95);
    }
    out
}

/// Half the sum of the differences: 0 if they live the same way, 1 if they have nothing in common.
fn days_apart(a: &Seen, b: &Seen) -> f32 {
    a.did.iter().zip(&b.did).map(|(x, y)| (x - y).abs()).sum::<f32>() / 2.0
}
/// The share of doings both have a thing for that they do with another stuff, or with a thing of quite another size.
fn things_apart(a: &Seen, b: &Seen) -> f32 {
    let both: Vec<_> = a.with.iter().zip(&b.with).filter_map(|(x, y)| x.zip(*y)).collect();
    both.iter().filter(|(x, y)| x.0 != y.0 || x.1.abs_diff(y.1) > 3 || x.2.abs_diff(y.2) > 3).count() as f32 / both.len().max(1) as f32
}
/// The share of pairs of doings that they learned in the other order: 0 the same, 0.5 as if by chance.
fn order_apart(a: &Seen, b: &Seen) -> f32 {
    let at = |s: &Seen, d: usize| s.order.iter().position(|o| *o == d).unwrap_or(DOINGS);
    let (mut other, mut all) = (0.0, 0.0f32);
    for (d, e) in (0..DOINGS).flat_map(|d| (0..d).map(move |e| (d, e))) {
        let (x, y) = (at(a, d).cmp(&at(a, e)), at(b, d).cmp(&at(b, e)));
        if x.is_ne() && y.is_ne() {
            all += 1.0;
            other += f32::from(u8::from(x != y));
        }
    }
    other / all.max(1.0)
}

fn mean(v: impl Iterator<Item = f32>) -> f32 {
    let (n, sum) = v.fold((0.0f32, 0.0), |(n, s), x| (n + 1.0, s + x));
    sum / n.max(1.0)
}

pub fn run(lands: u64, from: u64, days: u64) {
    let next = AtomicU64::new(0);
    let one = |k: u64| {
        let mut w = World::new((k + from) * 7919 + 1);
        let bytes = save::save(&w);
        // The same land and the same people, but for one roll of everybody's dice.
        let mut again = save::open(&bytes).unwrap_or_else(|_| panic!("a save just written"));
        again.people.minds.people.iter_mut().for_each(|p| _ = p.luck.unit());
        w.people.minds.people[0].luck.unit();
        let out = [live(w, days), live(again, days)];
        eprintln!("land {k} done");
        out
    };
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    let all: Vec<[Vec<Vec<Seen>>; 2]> = std::thread::scope(|s| {
        let work = || std::iter::from_fn(|| Some(next.fetch_add(1, Relaxed)).filter(|k| *k < lands)).map(one).collect::<Vec<_>>();
        let hands: Vec<_> = (0..cores).map(|_| s.spawn(work)).collect();
        hands.into_iter().flat_map(|h| h.join().expect("a land crashed")).collect()
    });
    println!("how far apart, 0 to 1:              days     things    order");
    for (n, day) in DAYS.iter().enumerate().filter(|d| *d.1 <= days) {
        let big = |s: &&Seen| s.alive >= 4.0;
        // The largest people of a land stands for it.
        let chief = |a: &Vec<Vec<Seen>>| a[n].iter().filter(big).max_by(|x, y| x.alive.total_cmp(&y.alive)).cloned();
        let chiefs: Vec<_> = all.iter().map(|a| [chief(&a[0]), chief(&a[1])]).collect();
        let firsts: Vec<&Seen> = chiefs.iter().filter_map(|c| c[0].as_ref()).collect();
        let lands: Vec<_> = (0..firsts.len()).flat_map(|a| (0..a).map(move |b| (a, b))).map(|(a, b)| (firsts[a], firsts[b])).collect();
        let lucks: Vec<_> = chiefs.iter().filter_map(|c| c[0].as_ref().zip(c[1].as_ref())).collect();
        let side: Vec<_> = all
            .iter()
            .flatten()
            .flat_map(|a| {
                let own: Vec<&Seen> = a[n].iter().filter(big).collect();
                (0..own.len()).flat_map(|x| (0..x).map(move |y| (x, y))).map(|(x, y)| (own[x], own[y])).collect::<Vec<_>>()
            })
            .collect();
        for (name, pairs) in [("two lands", lands), ("one land, other luck", lucks), ("two peoples of a land", side)] {
            let of = |f: fn(&Seen, &Seen) -> f32| mean(pairs.iter().map(|(a, b)| f(a, b)));
            println!(
                "day {day:3}  {name:24} {:8.2} {:8.2} {:8.2}   ({} pairs)",
                of(days_apart),
                of(things_apart),
                of(order_apart),
                pairs.len()
            );
        }
        println!("         {:8} mean share of days, how much it varies between lands, place in the order, kinds of thing used", "");
        for (d, doing) in crate::teacher::NAMES.iter().enumerate() {
            let m = mean(firsts.iter().map(|s| s.did[d]));
            let off = mean(firsts.iter().map(|s| (s.did[d] - m) * (s.did[d] - m))).sqrt();
            let place = mean(firsts.iter().map(|s| s.order.iter().position(|o| *o == d).unwrap_or(DOINGS) as f32));
            let mut made: Vec<u32> = firsts.iter().filter_map(|s| s.with[d].map(|w| w.0)).collect();
            made.sort_unstable();
            let kinds: BTreeSet<u32> = made.iter().copied().collect();
            let most = kinds.iter().map(|k| made.iter().filter(|m| *m == k).count()).max().unwrap_or(0);
            println!(
                "         {doing:20} {:3.0}% +-{:3.0}   {place:4.1}   {} stuffs, {most} of {} use the same",
                100.0 * m,
                100.0 * off,
                kinds.len(),
                made.len()
            );
        }
    }
}
