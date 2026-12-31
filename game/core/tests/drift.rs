//! What makes two tribes become different peoples? An experiment, not a check, so it only runs when asked:
//! `cargo test -p aimpire-core --test drift -- --ignored --nocapture`

mod workshop;

use aimpire_core::{
    chance::Chance,
    minds::{
        body::{Body, NEEDS},
        person::Known,
        Habits, Minds, Work,
    },
};
use std::{
    collections::BTreeMap,
    sync::atomic::{AtomicUsize, Ordering},
};
use workshop::{grid::Grid, Place, Tribe, Workshop, PLAIN};

const SHORE: Place = Place {
    stuff: &[4, 4, 5, 3, 3, 6, 6, 6, 1],
    gives: [1.0, 1.0, 1.3, 0.8, 0.7, 0.4, 1.4],
    grows: [0.06, 0.09, 0.08],
};
const FOREST: Place = Place {
    stuff: &[1, 1, 1, 1, 5, 5, 5, 4, 3],
    gives: [1.0, 1.0, 0.3, 0.9, 1.1, 1.5, 0.5],
    grows: [0.05, 0.09, 0.08],
};
const MOUNTAIN: Place = Place {
    stuff: &[2, 2, 2, 2, 6, 6, 4, 1],
    gives: [1.0, 1.0, 0.0, 1.4, 1.2, 0.8, 0.4],
    grows: [0.05, 0.1, 0.13],
};
const STEPPE: Place = Place {
    stuff: &[4, 4, 4, 5, 6, 6, 3],
    gives: [0.8, 1.0, 0.0, 1.0, 1.5, 0.3, 0.3],
    grows: [0.08, 0.09, 0.09],
};
/// The same gains and needs as the plain, but other materials lie around.
const PLAIN_WOODS: Place = Place { stuff: FOREST.stuff, ..PLAIN };
const PLAIN_BEACH: Place = Place { stuff: SHORE.stuff, ..PLAIN };

const STEPS: u64 = 12000;

#[derive(Clone)]
struct Setup {
    name: &'static str,
    lands: [Place; 2],
    /// How often somebody who watches comes from the other tribe.
    contact: f32,
    /// How many watch each try.
    watchers: usize,
    people: usize,
    /// Each tribe starts with one good thing for a doing of its own.
    first_find: bool,
    /// Bodies get better at what they do often, and slowly lose what they do not.
    practice: f32,
    /// People can only take over things made of what lies around where they live.
    own_stuff: bool,
}

const SAME: Setup = Setup {
    name: "same land, nothing else",
    lands: [PLAIN, PLAIN],
    contact: 0.0,
    watchers: 2,
    people: 8,
    first_find: false,
    practice: 0.0,
    own_stuff: false,
};

/// Two tribes in one set of minds, each person living on their own tribe's land.
struct Pair {
    lands: [Workshop; 2],
    skill: BTreeMap<u32, [f32; 7]>,
    practice: f32,
    own_stuff: bool,
    home: BTreeMap<u32, usize>,
    now: usize,
}

impl Body for Pair {
    type Thing = Grid;
    fn doings(&self) -> usize {
        self.lands[0].doings()
    }
    fn senses(&self) -> usize {
        self.lands[0].senses()
    }
    fn nothing(&self) -> Grid {
        Grid::default()
    }
    fn change(&self, thing: &mut Grid, other: Option<&Grid>, who: u32, luck: &mut Chance) -> bool {
        self.lands[self.now].change(thing, other, who, luck)
    }
    fn sense(&self, from: &Grid, to: &Grid, out: &mut [f32]) {
        self.lands[self.now].sense(from, to, out);
    }
    fn looks(&self, thing: &Grid) -> u64 {
        self.lands[self.now].looks(thing)
    }
    fn within_reach(&self, who: u32, thing: &Grid) -> bool {
        // Fired clay and charcoal are made from what lies around.
        let around = self.lands[self.home[&who]].place.stuff;
        !self.own_stuff || thing.stuff.iter().all(|k| matches!(k, 0 | 7 | 8) || around.contains(k))
    }
    fn wants(&self, who: u32) -> [f32; NEEDS] {
        self.lands[self.now].wants(who)
    }
    fn attempt(&mut self, who: u32, thing: &Grid, doing: usize) -> [f32; NEEDS] {
        let skill = self.skill.entry(who).or_insert([0.0; 7]);
        let better = 1.0 + self.practice * (skill[doing] - 0.3);
        for (d, s) in skill.iter_mut().enumerate() {
            *s += if d == doing { 0.05 * (1.0 - *s) } else { -0.005 * *s };
        }
        let land = &mut self.lands[self.now];
        let usual = land.place.gives[doing];
        land.place.gives[doing] = usual * better;
        let gave = land.attempt(who, thing, doing);
        land.place.gives[doing] = usual;
        gave
    }
}

#[derive(Clone, Copy, Default)]
struct Life {
    doings: [f32; 7],
    stuff: [f32; 9],
}

fn apart(a: &[f32], b: &[f32]) -> f32 {
    let part = |l: &[f32], v: f32| v / l.iter().sum::<f32>().max(1e-6);
    a.iter().zip(b).map(|(x, y)| (part(a, *x) - part(b, *y)).abs()).sum::<f32>() / 2.0
}

/// How each tribe lived in each quarter of the time.
fn live(setup: &Setup, seed: u64) -> [[Life; 4]; 2] {
    let mut minds: Minds<Grid> = Minds::new(seed, Habits::default());
    let mut body = Pair {
        lands: setup.lands.clone().map(Workshop::new),
        skill: BTreeMap::new(),
        practice: setup.practice,
        own_stuff: setup.own_stuff,
        home: BTreeMap::new(),
        now: 0,
    };
    let mut luck = Chance::new(seed, "drift", 0);
    let mut tribes: [Vec<u32>; 2] = std::array::from_fn(|t| (0..setup.people).map(|_| minds.birth(t as u64, None, &body)).collect());
    for (t, tribe) in tribes.iter().enumerate() {
        for p in tribe {
            body.home.insert(*p, t);
        }
    }
    if setup.first_find {
        // Two different doings, each with a thing some unrelated tribe made for it.
        let first = luck.below(7);
        let second = (first + 1 + luck.below(6)) % 7;
        for (t, doing) in [first, second].into_iter().enumerate() {
            let mut others = Tribe::new(seed + 5000 * (t as u64 + 1), Habits::default());
            (0..5000).for_each(|_| {
                others.pass();
            });
            let Some(best) = others.minds.people.iter().filter_map(|p| p.known[doing].first()).max_by(|a, b| a.worth().total_cmp(&b.worth())) else {
                continue;
            };
            let number = u32::MAX - t as u32;
            let work = Work {
                from: None,
                ..others.minds.works[&best.work].clone()
            };
            minds.works.insert(number, work);
            for person in minds.people.iter_mut().filter(|p| tribes[t].contains(&p.id)) {
                person.known[doing].push(Known {
                    work: number,
                    gave: best.gave,
                    shown_by: None,
                });
            }
        }
    }
    let mut lives = [[Life::default(); 4]; 2];
    for step in 1..=STEPS * 2 {
        let t = (step % 2) as usize;
        body.now = t;
        let mut any = |tribe: &Vec<u32>| tribe[luck.below(tribe.len())];
        let who = any(&tribes[t]);
        let mut watchers: Vec<u32> = (0..setup.watchers).map(|_| any(&tribes[t])).collect();
        for w in &mut watchers {
            if luck.unit() < setup.contact {
                *w = tribes[1 - t][luck.below(tribes[1 - t].len())];
            }
        }
        watchers.sort_unstable();
        watchers.dedup();
        let quarter = ((step - 1) * 4 / (STEPS * 2)) as usize;
        if let Some(tried) = minds.act(step, who, &watchers, &mut body) {
            lives[t][quarter].doings[tried.doing] += 1.0;
        }
        if step % 100 < 2 {
            for k in minds.people.iter().filter(|p| tribes[t].contains(&p.id)).flat_map(|p| p.known.iter().flatten()) {
                let thing = &minds.works[&k.work].thing;
                let share = 1.0 / thing.cells() as f32;
                thing.stuff.iter().filter(|s| **s != 0).for_each(|s| lives[t][quarter].stuff[*s as usize] += share);
            }
        }
        // As in a tribe of eight: each person's place is taken by a child every 4,000 steps of the tribe on average.
        if step % (8000 / setup.people as u64) < 2 && step > 2 {
            let (gone, elder) = (luck.below(tribes[t].len()), luck.below(tribes[t].len()));
            let child = minds.birth(step, Some(tribes[t][elder]), &body);
            minds.death(tribes[t][gone]);
            tribes[t][gone] = child;
            body.home.insert(child, t);
        }
    }
    lives
}

#[test]
#[ignore = "an experiment that takes minutes"]
fn what_makes_tribes_drift_apart() {
    let lands = [SHORE, FOREST];
    let all = [
        SAME,
        Setup {
            name: "same land, four people",
            people: 4,
            ..SAME
        },
        Setup {
            name: "same land, everybody watches",
            watchers: 7,
            ..SAME
        },
        Setup {
            name: "same land, other first find",
            first_find: true,
            ..SAME
        },
        Setup {
            name: "same land, practice",
            practice: 1.0,
            ..SAME
        },
        Setup {
            name: "same land, practice, first find",
            practice: 1.0,
            first_find: true,
            ..SAME
        },
        Setup {
            name: "only other materials",
            lands: [PLAIN_BEACH, PLAIN_WOODS],
            ..SAME
        },
        Setup {
            name: "other land",
            lands: lands.clone(),
            ..SAME
        },
        Setup {
            name: "other land, 0.1% contact",
            lands: lands.clone(),
            contact: 0.001,
            ..SAME
        },
        Setup {
            name: "other land, 0.5% contact",
            lands: lands.clone(),
            contact: 0.005,
            ..SAME
        },
        Setup {
            name: "other land, 2% contact",
            lands: lands.clone(),
            contact: 0.02,
            ..SAME
        },
        Setup {
            name: "other land, 10% contact",
            lands: lands.clone(),
            contact: 0.1,
            ..SAME
        },
        Setup {
            name: "other land, practice",
            lands,
            practice: 1.0,
            ..SAME
        },
    ];
    let far = [MOUNTAIN, STEPPE];
    let own = Setup {
        contact: 0.005,
        own_stuff: true,
        ..SAME
    };
    let all = all.into_iter().chain([
        Setup {
            name: "0.5% contact, own stuff, shore and forest",
            lands: [SHORE, FOREST],
            ..own.clone()
        },
        Setup {
            name: "alone, mountain and steppe",
            lands: far.clone(),
            contact: 0.0,
            ..own.clone()
        },
        Setup {
            name: "0.5% contact, mountain and steppe",
            lands: far.clone(),
            own_stuff: false,
            ..own.clone()
        },
        Setup {
            name: "0.5% contact, own stuff, mountain and steppe",
            lands: far.clone(),
            ..own.clone()
        },
        Setup {
            name: "10% contact, own stuff, mountain and steppe",
            lands: far,
            contact: 0.1,
            ..own
        },
    ]);
    let only = std::env::var("ONLY").unwrap_or_default();
    let pairs: u64 = std::env::var("PAIRS").map_or(16, |p| p.parse().unwrap());
    let from: u64 = std::env::var("FROM").map_or(7001, |p| p.parse().unwrap());
    println!("{:46} | days differ, by quarter | same tribe, a quarter later | things differ in stuff, by quarter", "");
    for setup in all.filter(|s| s.name.contains(&only)) {
        let next = AtomicUsize::new(0);
        let workers = std::thread::available_parallelism().map_or(1, |n| n.get());
        let runs: Vec<[[Life; 4]; 2]> = std::thread::scope(|s| {
            let hands: Vec<_> = (0..workers)
                .map(|_| {
                    s.spawn(|| {
                        let mut runs = vec![];
                        loop {
                            let i = next.fetch_add(1, Ordering::Relaxed) as u64;
                            if i >= pairs {
                                return runs;
                            }
                            runs.push(live(&setup, from + i));
                        }
                    })
                })
                .collect();
            hands.into_iter().flat_map(|h| h.join().unwrap()).collect()
        });
        let count = runs.len() as f32;
        let mean = |f: &dyn Fn(&[[Life; 4]; 2]) -> f32| runs.iter().map(f).sum::<f32>() / count;
        let doings: Vec<String> = (0..4).map(|q| format!("{:.2}", mean(&|r| apart(&r[0][q].doings, &r[1][q].doings)))).collect();
        let end = mean(&|r| apart(&r[0][3].doings, &r[1][3].doings));
        let spread = (mean(&|r| (apart(&r[0][3].doings, &r[1][3].doings) - end).powi(2)) / (count - 1.0)).sqrt();
        let itself = mean(&|r| (apart(&r[0][2].doings, &r[0][3].doings) + apart(&r[1][2].doings, &r[1][3].doings)) / 2.0);
        let stuff: Vec<String> = (0..4).map(|q| format!("{:.2}", mean(&|r| apart(&r[0][q].stuff, &r[1][q].stuff)))).collect();
        println!("{:46} | {} ± {spread:.2} | {itself:.2} | {}", setup.name, doings.join(" "), stuff.join(" "));
    }
}
