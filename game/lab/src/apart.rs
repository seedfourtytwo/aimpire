//! How different are the stories of many lands? If every land leads to the same people, nobody wants to see a second one.
//!
//! Every number is the mean over all pairs of lands: 0 means all alike, 1 nothing in common.

use aimpire_core::{beasts::KINDS, craft::doings::DOINGS, people::WEARS, weather::DAY_STEPS, World};

/// Half the sum of differences between two lists of shares.
pub fn unlike(a: &[f32], b: &[f32]) -> f32 {
    let (x, y) = (a.iter().sum::<f32>(), b.iter().sum::<f32>());
    if x <= 0.0 || y <= 0.0 {
        return if x == y { 0.0 } else { 1.0 };
    }
    a.iter().zip(b).map(|(p, q)| (p / x - q / y).abs()).sum::<f32>() / 2.0
}

/// What the look back on one land remembers.
struct Story {
    seed: u64,
    /// How often each doing was done, in all looks together.
    ways: Vec<f32>,
    /// Cells of each lying stuff in the best things they have and in what stands.
    stuff: Vec<f32>,
    /// How much of each kind of thing stands at the end.
    stands: Vec<f32>,
    /// How many live there, look by look.
    people: Vec<f32>,
    /// How many live in each people at the end, the largest first.
    left: Vec<usize>,
    animals: Vec<usize>,
    green: f32,
    heat: [f32; 2],
    dry: usize,
}

const EVERY: u64 = 20;

fn live(seed: u64, days: u64) -> Story {
    let mut w = World::new(seed);
    let (mut ways, mut people) = (vec![0.0; DOINGS], vec![]);
    let mut heat = [99.0f32, -99.0];
    let (mut month, mut sum) = (0, 0.0);
    for d in 1..=days {
        (0..DAY_STEPS).for_each(|_| w.pass());
        (month, sum) = (month + 1, sum + w.land.island.sky.heat);
        if d % EVERY == 0 {
            heat = [heat[0].min(sum / month as f32), heat[1].max(sum / month as f32)];
            (month, sum) = (0, 0.0);
            people.push(w.people.bodies.len() as f32);
            for (t, tribe) in w.people.tribes.iter().enumerate() {
                if w.people.bodies.iter().any(|b| b.tribe as usize == t) {
                    ways.iter_mut().zip(&tribe.spent).for_each(|(a, b)| *a += b);
                }
            }
        }
    }
    let mut stuff = vec![0.0; 20];
    let mut add = |thing: &aimpire_core::craft::Thing| {
        for kind in (0..thing.stuff.len()).filter_map(|i| thing.at(i)) {
            (0..20).filter(|n| kind.from >> n & 1 == 1).for_each(|n| stuff[n] += 1.0 / kind.from.count_ones() as f32);
        }
    };
    let best = w
        .people
        .bodies
        .iter()
        .filter_map(|b| w.people.minds.person(b.id))
        .flat_map(|p| p.known.iter().filter_map(|row| row.first()));
    best.for_each(|k| add(&w.people.minds.works[&k.work].thing));
    let mut stands = vec![0.0; DOINGS];
    for s in &w.land.marks.standing {
        stands[s.doing as usize] += 1.0;
    }
    stands[WEARS] += w.people.bodies.iter().filter(|b| b.worn.is_some()).count() as f32 / 4.0;
    let mut left: Vec<usize> = (0..w.people.tribes.len()).map(|t| w.people.bodies.iter().filter(|b| b.tribe as usize == t).count()).collect();
    left.sort_by(|a, b| b.cmp(a));
    left.retain(|n| *n > 0);
    let l = &w.land.island;
    Story {
        seed,
        ways,
        stuff,
        stands,
        people,
        left,
        animals: (0..KINDS.len()).map(|k| w.land.beasts.count(k)).collect(),
        green: l.order.iter().map(|i| l.plant[*i as usize]).sum::<f32>() / l.order.len().max(1) as f32,
        heat,
        dry: l.order.len(),
    }
}

pub fn run(lands: u64, days: u64) {
    let from: u64 = std::env::args().nth(4).and_then(|a| a.parse().ok()).unwrap_or(200);
    let next = &std::sync::atomic::AtomicU64::new(0);
    let mut all: Vec<Story> = std::thread::scope(|s| {
        let work: Vec<_> = (0..4)
            .map(|_| {
                s.spawn(move || {
                    let mut mine = vec![];
                    loop {
                        let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        if k >= lands {
                            return mine;
                        }
                        mine.push(live((k + from) * 7919 + 1, days));
                    }
                })
            })
            .collect();
        work.into_iter().flat_map(|w| w.join().expect("a land")).collect()
    });
    all.sort_by_key(|s| s.seed);
    for s in &all {
        let of = s.ways.iter().sum::<f32>().max(1.0);
        println!(
            "{}: {} cells, {:.0} to {:.0} degrees, green {:.2}, animals {:?}, people {:?}, left {:?}\n    ways {}",
            s.seed,
            s.dry,
            s.heat[0],
            s.heat[1],
            s.green,
            s.animals,
            s.people.iter().map(|p| *p as u32).collect::<Vec<_>>(),
            s.left,
            s.ways.iter().map(|w| format!("{:.0}", w / of * 100.0)).collect::<Vec<_>>().join(" ")
        );
    }
    let pairs = |far: &dyn Fn(&Story, &Story) -> f32, fits: &dyn Fn(&Story) -> bool| {
        let some: Vec<&Story> = all.iter().filter(|s| fits(s)).collect();
        let (mut sum, mut n) = (0.0, 0);
        for (i, a) in some.iter().enumerate() {
            for b in &some[..i] {
                (sum, n) = (sum + far(a, b), n + 1);
            }
        }
        sum / n.max(1) as f32
    };
    let lived = |s: &Story| !s.left.is_empty();
    let crowd = |a: &Story, b: &Story| a.people.iter().zip(&b.people).map(|(p, q)| (p - q).abs() / 28.0).sum::<f32>() / a.people.len() as f32;
    println!(
        "{} lands after {days} days: somebody lives on {}, two peoples or more on {}, {:.1} people a land",
        all.len(),
        all.iter().filter(|s| lived(s)).count(),
        all.iter().filter(|s| s.left.len() > 1).count(),
        all.iter().map(|s| s.left.iter().sum::<usize>()).sum::<usize>() as f32 / all.len() as f32
    );
    println!(
        "how different: ways of living {:.3}, stuffs they use {:.3}, what stands {:.3}, how many they are {:.3}",
        pairs(&|a, b| unlike(&a.ways, &b.ways), &|s| s.ways.iter().sum::<f32>() > 0.0),
        pairs(&|a, b| unlike(&a.stuff, &b.stuff), &lived),
        pairs(&|a, b| unlike(&a.stands, &b.stands), &lived),
        pairs(&crowd, &|_| true)
    );
}

/// The land alone, quickly: what came out of its nature before anybody lived there.
/// How many cells each island has, the largest first. Smaller ones than ten are rocks in the sea.
fn pieces(l: &aimpire_core::weather::Island) -> Vec<usize> {
    let (mut seen, mut all) = (vec![false; l.rock.len()], vec![]);
    for start in 0..seen.len() {
        let (mut next, mut many) = (vec![start], 0);
        while let Some(i) = next.pop() {
            if seen[i] || !l.is_land(i) {
                continue;
            }
            seen[i] = true;
            many += 1;
            next.extend(aimpire_core::weather::island::around(i).map(|n| n.0));
        }
        if many >= 10 {
            all.push(many);
        }
    }
    all.sort_by(|a, b| b.cmp(a));
    all
}

pub fn lands(lands: u64) {
    for k in 0..lands {
        let seed = (k + 200) * 7919 + 1;
        let l = aimpire_core::land::Land::wild(seed, aimpire_core::weather::Dials::default()).island;
        let of = |f: &dyn Fn(usize) -> bool| l.order.iter().filter(|i| f(**i as usize)).count() as f32 / l.order.len() as f32;
        let d = l.dials;
        println!(
            "{seed}: {} cells in pieces of {:?}, year {}, warmth {:.1} rain {:.1} seasons {:.1}, humps {}, top {:.0}; green {:.2}, wood {:.2}, pools {:.2}, sand {:.2}, chalk {:.2}, metal {:.2}, animals {:?}",
            l.order.len(),
            pieces(&l),
            l.day / 120,
            d.warmth,
            d.rain,
            d.seasons,
            l.nature.humps.len(),
            l.nature.tall,
            l.order.iter().map(|i| l.plant[*i as usize]).sum::<f32>() / l.order.len() as f32,
            of(&|i| l.plant[i] > 0.55),
            of(&|i| l.pool[i] > 0.1),
            of(&|i| l.sandy[i] > 0.7),
            of(&|i| l.bed[i] == aimpire_core::weather::Bed::Chalk),
            of(&|i| matches!(l.bed[i], aimpire_core::weather::Bed::Green | aimpire_core::weather::Bed::Red)),
            l.nature.animals.map(|a| (a * 10.0).round() / 10.0)
        );
        if k < 6 {
            for z in (0..aimpire_core::land::SIDE).step_by(2) {
                println!(
                    "{}",
                    (0..aimpire_core::land::SIDE)
                        .map(|x| {
                            let i = z * aimpire_core::land::SIDE + x;
                            if l.rock[i] <= 0.0 {
                                ' '
                            } else if l.pool[i] > 0.1 {
                                '~'
                            } else if l.plant[i] > 0.55 {
                                'T'
                            } else if l.plant[i] > 0.25 {
                                '"'
                            } else {
                                '.'
                            }
                        })
                        .collect::<String>()
                );
            }
        }
    }
}

/// What happens on many lands in some years, without anybody living there: how many lands see each event, and how often.
pub fn events(lands: u64, years: u32) {
    use aimpire_core::{
        land::Land,
        weather::{watch::EVENTS, Dials, YEAR},
    };
    let (mut on, mut all) = ([0; EVENTS], [0; EVENTS]);
    let mut winters = vec![];
    for k in 0..lands {
        let mut l = Land::wild((k + 200) * 7919 + 1, Dials::default());
        let from = l.island.day;
        let (mut cold, mut sum) = (vec![], 0.0);
        for d in 1..=years * YEAR {
            l.pass_day();
            sum += if (85..118).contains(&(d % YEAR)) { l.island.sky.heat / 33.0 } else { 0.0 };
            if d % YEAR == 0 {
                cold.push(sum);
                sum = 0.0;
            }
        }
        for e in 0..EVENTS {
            let n = l.island.news.iter().filter(|n| n.day > from && n.what as usize == e).count();
            on[e] += usize::from(n > 0);
            all[e] += n;
        }
        let seldom: Vec<_> = l.island.news.iter().filter(|n| n.day > from && n.what as usize >= 8).map(|n| (n.what, n.day - from)).collect();
        println!("{}: {seldom:?}", (k + 200) * 7919 + 1);
        winters.push(cold.iter().map(|c| format!("{c:.0}")).collect::<Vec<_>>().join(" "));
    }
    println!("storm flood drought wildfire slide frost quake lava blight sea-ice veil");
    println!("lands that saw it in {years} years: {on:?} of {lands}; times in all: {all:?}");
    println!("mean degrees of each winter: {}", winters.join(" | "));
}

/// Old homes and other ground, after some days: how much goodness is in it, how green it is and how much food it gives.
pub fn gardens(lands: u64, days: u64) {
    use aimpire_core::people::ground::middle;
    println!("    seed  day   cells rich  baked | green, fruit, roots on rich ground | and on all other land");
    std::thread::scope(|s| {
        for k in 0..lands {
            s.spawn(move || {
                let mut w = World::new((k + 200) * 7919 + 1);
                for d in 1..=days {
                    (0..DAY_STEPS).for_each(|_| w.pass());
                    if d % 60 == 0 {
                        let l = &w.land.island;
                        let (good, rest): (Vec<usize>, Vec<usize>) = l.order.iter().map(|i| *i as usize).partition(|i| l.rich[*i] > 0.3);
                        let mean = |list: &[usize], f: &dyn Fn(usize) -> f32| list.iter().map(|i| f(*i)).sum::<f32>() / list.len().max(1) as f32;
                        let three = |list: &[usize]| {
                            [
                                mean(list, &|i| l.plant[i]),
                                mean(list, &|i| w.people.ground.gives(&w.land, i, 5)),
                                mean(list, &|i| w.people.ground.gives(&w.land, i, 4)),
                            ]
                        };
                        let lived = |i: &&usize| {
                            w.people
                                .tribes
                                .iter()
                                .enumerate()
                                .any(|(t, tribe)| w.people.bodies.iter().any(|b| b.tribe as usize == t) && (middle(**i)[0] - tribe.home[0]).hypot(middle(**i)[1] - tribe.home[1]) < 9.0)
                        };
                        let baked = l.baked.iter().filter(|b| **b > 0.3).count();
                        println!(
                            "{:8} {d:4}  {:4} ({} by a home), {baked:3} | {:.2?} | {:.2?} | people {}",
                            w.seed,
                            good.len(),
                            good.iter().filter(lived).count(),
                            three(&good),
                            three(&rest),
                            w.people.bodies.len()
                        );
                    }
                }
            });
        }
    });
}
