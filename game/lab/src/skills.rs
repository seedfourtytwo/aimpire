//! Which learned skill decides who lives through winter? Each land lives to day 75 once, and then goes on in many copies: as it is; with one
//! skill taken from everybody, and kept from them; or with the best thing anybody on the land has for it shown to everybody who could make
//! it, which is the most that teaching could do. A copy that is as it was, but for one stone's throw of chance, says how much is luck.

use aimpire_core::{
    minds::Known,
    people::{How, What},
    save,
    weather::DAY_STEPS,
    World,
};

const PART: u64 = 75;
const STARTS: u64 = 85;
const ENDS: u64 = 118;
const NAMES: [&str; 11] = [
    "carry water",
    "lie under",
    "fish from it",
    "swing",
    "dig",
    "climb",
    "sweep the shallows",
    "eat it",
    "burn",
    "wear",
    "keep food",
];
const NEED: [usize; 11] = [0, 2, 1, 1, 1, 1, 1, 1, 2, 2, 1];

#[derive(Clone, Copy, PartialEq)]
pub enum Way {
    AsIs,
    /// Nothing but another roll of the dice for one person.
    Luck,
    Without(usize),
    Taught(usize),
    /// Every way to get food at once.
    AllFood,
    /// Bare hands only.
    NoFood,
}

/// One people on the first day of winter: how many, how good everybody's best is at each doing, and how many died of hunger.
struct People {
    many: f32,
    best: [f32; 11],
    share: [f32; 11],
    dead: f32,
}

#[derive(Default)]
struct Came {
    before: f32,
    after: f32,
    dead: f32,
    peoples: Vec<People>,
}

fn day(w: &mut World) {
    (0..DAY_STEPS).for_each(|_| w.pass());
}

fn teach(w: &mut World, doing: usize) {
    let minds = &w.people.minds;
    let mut best: Vec<(f32, Known)> = minds.people.iter().filter_map(|p| p.known[doing].first()).map(|k| (k.worth(), k.clone())).collect();
    best.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.work.cmp(&b.1.work)));
    best.dedup_by_key(|b| b.1.work);
    let all: Vec<(u32, u32)> = w.people.bodies.iter().map(|b| (b.id, w.people.tribes[b.tribe as usize].seen)).collect();
    for (who, seen) in all {
        let fits = |k: &Known| w.people.minds.works.get(&k.work).is_some_and(|o| o.thing.kinds.iter().all(|m| m.from & !seen == 0));
        let Some((_, known)) = best.iter().find(|b| fits(&b.1)) else { continue };
        let (maker, thing) = (w.people.minds.works[&known.work].maker, w.people.minds.works[&known.work].thing.clone());
        w.people.minds.proved(w.step, who, doing, (known.work, maker, None), &thing, known.gave, 0.0);
    }
}

fn winter(mut w: World, way: Way) -> Came {
    let mut came = Came::default();
    match way {
        Way::Taught(d) => teach(&mut w, d),
        Way::AllFood => (2..8).for_each(|d| teach(&mut w, d)),
        Way::Luck => drop(w.people.minds.people[0].luck.unit()),
        _ => {}
    }
    let gone = match way {
        Way::Without(d) => d..d + 1,
        Way::NoFood => 2..8,
        _ => 0..0,
    };
    for d in PART..ENDS {
        if d == STARTS {
            came.before = w.people.bodies.len() as f32;
            for t in 0..w.people.tribes.len() {
                let own: Vec<_> = w.people.bodies.iter().filter(|b| b.tribe as usize == t).filter_map(|b| w.people.minds.person(b.id)).collect();
                let many = own.len() as f32;
                let did: Vec<f32> = (0..11).map(|d| own.iter().map(|p| p.did[d]).sum()).collect();
                let food = did[2..8].iter().sum::<f32>().max(0.01);
                came.peoples.push(People {
                    many,
                    best: std::array::from_fn(|d| own.iter().filter_map(|p| p.known[d].first()).map(|k| k.gave[NEED[d]]).sum::<f32>() / many.max(1.0)),
                    share: std::array::from_fn(|d| did[d] / food),
                    dead: 0.0,
                });
            }
        }
        for _ in 0..DAY_STEPS {
            for x in gone.clone() {
                // Every second is often enough: nobody gets far with what they saw a moment ago.
                if w.step.is_multiple_of(60) {
                    for p in &mut w.people.minds.people {
                        p.known[x].clear();
                        p.treasure[x] = None;
                    }
                }
            }
            w.pass();
        }
    }
    came.after = w.people.bodies.len() as f32;
    for tale in w.people.tales.iter().filter(|t| t.step >= STARTS * DAY_STEPS) {
        if let What::Died {
            how: how @ (How::Thirst | How::Hunger | How::Cold),
            god: false,
            ..
        } = tale.what
        {
            came.dead += 1.0;
            if let (How::Hunger, Some(p)) = (how, came.peoples.get_mut(tale.tribe as usize)) {
                p.dead += 1.0;
            }
        }
    }
    came
}

/// How well one thing goes with another by rank, from -1 to 1.
fn goes_with(a: &[f32], b: &[f32]) -> f32 {
    let rank = |v: &[f32]| {
        v.iter()
            .map(|x| v.iter().filter(|y| *y < x).count() as f32 + v.iter().filter(|y| *y == x).count() as f32 / 2.0)
            .collect::<Vec<_>>()
    };
    let (a, b) = (rank(a), rank(b));
    let mid = a.len() as f32 / 2.0;
    let of = |x: &[f32], y: &[f32]| x.iter().zip(y).map(|(x, y)| (x - mid) * (y - mid)).sum::<f32>();
    of(&a, &b) / (of(&a, &a) * of(&b, &b)).sqrt().max(0.001)
}

/// `few` runs only the copies that matter most.
pub fn run(lands: u64, from: u64, few: bool) {
    let mut ways = vec![(Way::AsIs, "as it is".to_string())];
    if few {
        ways.push((Way::Luck, "other luck".into()));
        ways.push((Way::Without(3), "nobody can: swing".into()));
        ways.push((Way::NoFood, "nobody can: any food".into()));
        ways.push((Way::AllFood, "best for all: every food".into()));
    } else {
        ways.push((Way::Luck, "other luck".into()));
        ways.extend([2, 3, 4, 5, 6, 7, 10].map(|d| (Way::Without(d), format!("nobody can: {}", NAMES[d]))));
        ways.extend([2, 3, 4, 5, 6, 7, 10].map(|d| (Way::Taught(d), format!("best for all: {}", NAMES[d]))));
        ways.push((Way::AllFood, "best for all: every food".into()));
    }
    let next = std::sync::atomic::AtomicU64::new(0);
    let work = || {
        let seeds = std::iter::from_fn(|| Some(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)).filter(|s| *s < lands));
        seeds
            .map(|k| {
                let mut w = World::new((k + from) * 7919 + 1);
                (0..PART).for_each(|_| day(&mut w));
                let bytes = save::save(&w);
                let came: Vec<Came> = ways.iter().map(|way| winter(save::open(&bytes).unwrap_or_else(|_| panic!("a save just written")), way.0)).collect();
                (k, came)
            })
            .collect::<Vec<_>>()
    };
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    let mut all: Vec<(u64, Vec<Came>)> = std::thread::scope(|s| {
        let hands: Vec<_> = (0..cores).map(|_| s.spawn(work)).collect();
        hands.into_iter().flat_map(|h| h.join().expect("a land crashed")).collect()
    });
    all.sort_by_key(|a| a.0);
    println!("{:32} before  after  dead of want   more alive a land than as it is", "");
    for (n, (_, name)) in ways.iter().enumerate() {
        let sum = |f: &dyn Fn(&Came) -> f32| all.iter().map(|a| f(&a.1[n])).sum::<f32>();
        let more: Vec<f32> = all.iter().map(|a| a.1[n].after - a.1[0].after).collect();
        let (many, mean) = (more.len() as f32, more.iter().sum::<f32>() / more.len() as f32);
        let off = (more.iter().map(|m| (m - mean) * (m - mean)).sum::<f32>() / (many - 1.0).max(1.0) / many).sqrt();
        println!("{name:32} {:6} {:6} {:6}         {mean:5.2} +- {off:.2}", sum(&|c| c.before), sum(&|c| c.after), sum(&|c| c.dead));
    }
    println!("\nalive after winter, a row for each land, a column for each line above:");
    for (k, came) in &all {
        println!("  {}: {}", k + from, came.iter().map(|c| c.after.to_string()).collect::<Vec<_>>().join(" "));
    }
    let peoples: Vec<&People> = all.iter().flat_map(|a| &a.1[0].peoples).filter(|p| p.many >= 4.0).collect();
    let lost: Vec<f32> = peoples.iter().map(|p| p.dead / p.many).collect();
    println!(
        "\n{} peoples of four or more as they are. How well each goes with the share dead of hunger, -1 to 1 by rank:",
        peoples.len()
    );
    println!("  how many they are: {:.2}", goes_with(&peoples.iter().map(|p| p.many).collect::<Vec<_>>(), &lost));
    for (d, name) in NAMES.iter().enumerate() {
        let of = |f: &dyn Fn(&People) -> f32| goes_with(&peoples.iter().map(|p| f(p)).collect::<Vec<_>>(), &lost);
        let mean = peoples.iter().map(|p| p.best[d]).sum::<f32>() / peoples.len().max(1) as f32;
        println!("  {name:20} how good {:5.2} (mean {mean:.2})   how much they do it {:5.2}", of(&|p| p.best[d]), of(&|p| p.share[d]));
    }
}
