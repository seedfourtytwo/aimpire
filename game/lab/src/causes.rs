//! What would save people in winter? The same land from the same day, changed in one way each time and lived on. This tests causes:
//! peoples that winter spares differ in many things from the others, and most of those turn out to be only signs of a good place.

use aimpire_core::{
    people::{ground, How, What},
    save,
    weather::DAY_STEPS,
    World,
};

const PART: u64 = 80;
const ENDS: u64 = 118;
/// Ways to get food that go on in the cold.
const LASTS: [usize; 4] = [2, 3, 4, 6];
/// Peoples do not live closer together than this, in metres.
const APART: f32 = 12.0;
const ARMS: [&str; 5] = [
    "untouched",
    "stores emptied",
    "an endless larder at home",
    "every home at the best place",
    "everybody knows the best food ways",
];

fn day(w: &mut World) {
    (0..DAY_STEPS).for_each(|_| w.pass());
}

/// What lasts through winter within ten metres, and water.
fn good(w: &World, at: [f32; 2]) -> f32 {
    let (mut food, mut wet) = (0.0, 0.0);
    for (x, z) in (-10..=10).flat_map(|x| (-10..=10).map(move |z| (at[0] + x as f32, at[1] + z as f32))) {
        let gives = |doing| w.people.ground.gives(&w.land, ground::cell([x, z]), doing);
        food += gives(2) + gives(3) + gives(4);
        wet += gives(0);
    }
    if wet < 5.0 {
        food * 0.3
    } else {
        food
    }
}

fn to_best_places(w: &mut World) {
    for t in 0..w.people.tribes.len() {
        let home = w.people.tribes[t].home;
        let mut best = (good(w, home), home);
        for at in (-14..=14).flat_map(|x| (-14..=14).map(move |z| [x as f32 * 2.0, z as f32 * 2.0])) {
            let (l, i) = (&w.land.island, ground::cell(at));
            let close = |o: &[f32; 2]| (o[0] - at[0]).hypot(o[1] - at[1]) < APART;
            let others = w.people.tribes.iter().enumerate().any(|(o, other)| o != t && close(&other.home));
            if !others && l.is_land(i) && l.pool[i] <= 0.05 && good(w, at) > best.0 {
                best = (good(w, at), at);
            }
        }
        w.people.tribes[t].home = best.1;
    }
}

fn teach_all(w: &mut World) {
    let minds = &mut w.people.minds.people;
    for d in LASTS {
        let best = minds.iter().flat_map(|p| &p.known[d]).max_by(|a, b| a.worth().total_cmp(&b.worth())).cloned();
        if let Some(best) = best {
            minds.iter_mut().for_each(|p| p.keep(d, best.clone()));
        }
    }
}

/// How many die of thirst, hunger or cold from here to the end of winter.
fn winter(bytes: &[u8], arm: usize) -> usize {
    let mut w = save::open(bytes).unwrap_or_else(|_| panic!("a save just written"));
    match arm {
        1 => w.people.stores.all.clear(),
        3 => to_best_places(&mut w),
        4 => teach_all(&mut w),
        _ => {}
    }
    for _ in PART..ENDS {
        if arm == 2 {
            // Every morning the stores by each home are full and fresh.
            let homes: Vec<[f32; 2]> = w.people.tribes.iter().map(|t| t.home).collect();
            for (n, s) in w.people.stores.all.iter_mut().enumerate() {
                (s.at, s.food, s.age, s.good) = (homes[n % homes.len()], 30.0, 0.0, 1.0);
            }
        }
        day(&mut w);
    }
    let want = |what: &What| {
        matches!(
            what,
            What::Died {
                how: How::Thirst | How::Hunger | How::Cold,
                god: false,
                ..
            }
        )
    };
    w.people.tales.iter().filter(|t| t.step >= PART * DAY_STEPS && want(&t.what)).count()
}

pub fn run(lands: u64) {
    let from = std::env::args().nth(3).and_then(|a| a.parse().ok()).unwrap_or(200);
    let lived = |k: u64| {
        let mut w = World::new((k + from) * 7919 + 1);
        (0..PART).for_each(|_| day(&mut w));
        let bytes = save::save(&w);
        [0, 1, 2, 3, 4].map(|arm| winter(&bytes, arm) as f32)
    };
    let all: Vec<[f32; 5]> = std::thread::scope(|s| {
        let work: Vec<_> = (0..4u64).map(|c| s.spawn(move || (c..lands).step_by(4).map(lived).collect::<Vec<_>>())).collect();
        work.into_iter().flat_map(|w| w.join().expect("a land")).collect()
    });
    for (arm, name) in ARMS.iter().enumerate() {
        let dead: f32 = all.iter().map(|a| a[arm]).sum();
        // How far chance alone moves the difference: twice this is a safe bar.
        let spread = all.iter().map(|a| (a[arm] - a[0]).powi(2)).sum::<f32>().sqrt();
        println!("{name}: {dead} dead of want on {lands} lands (difference gives or takes {spread:.0})");
    }
}
