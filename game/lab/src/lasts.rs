//! How much a land changes its looks over the years, with people on it and without. Compared is what the page draws from afar: the three places
//! for a tree in each cell, what stands there and how tall, and ground that feet have bared.

use aimpire_core::{
    beasts::{Wild, MOMENT},
    fires::{self, Burning},
    land::{Land, SIDE},
    marks::Wear,
    part::{Part, Shared},
    weather::{Weather, DAY_STEPS, YEAR},
    World,
};

/// Days on which it is looked at: the same time of year, except for the first.
const LOOKS: [u64; 4] = [30, 150, 270, 390];
/// Trees the page draws in a cell, and where it takes them from: see `plant` in `page/country.js`.
const TREES: usize = 3;

fn chance(i: usize, k: usize) -> f64 {
    let s = (i as f64 * 127.1 + k as f64 * 311.7).sin() * 43758.5453;
    s - s.floor()
}

/// What stands at each place for a tree: 0 nothing, else its sort and whether it is low or tall; and after those, whether the cell is bare.
fn sight(land: &Land) -> Vec<u8> {
    let l = &land.island;
    let mut out = vec![];
    for i in (0..SIDE * SIDE).filter(|i| l.is_land(*i)) {
        for t in 0..TREES {
            let grown = (l.plant[i] as f64 - 0.3 - chance(i, t + 3) * 0.6) * 3.2;
            out.push(if grown < 0.06 { 0 } else { 1 + sort(land, i, t) });
        }
        out.push(u8::from(land.marks.worn_in(i) > 0.25));
    }
    out
}

/// Which sort the tree at this place is, as `plant` in `page/country.js` picks it, and whether it is low, half or fully grown.
fn sort(land: &Land, i: usize, t: usize) -> u8 {
    let l = &land.island;
    let (mut left, mut sort) = (chance(i, t + 53) as f32, 0);
    while sort < 3 && left >= l.sorts[i][sort] {
        left -= l.sorts[i][sort];
        sort += 1;
    }
    sort as u8 * 3 + if sort == 0 { 0 } else { (l.tall[i] * 3.0).min(2.0) as u8 }
}

fn apart(a: &[u8], b: &[u8]) -> f32 {
    a.iter().zip(b).filter(|(a, b)| a != b).count() as f32 / a.len().min(b.len()) as f32 * 4.0 / 3.0
}

fn empty(land: &mut Land, step: u64) {
    let mut shared = Shared { step, land };
    for (part, every) in [
        (&mut Weather as &mut dyn Part, Weather.every()),
        (&mut Wild, MOMENT),
        (&mut Burning, fires::MOMENT),
        (&mut Wear, Wear.every()),
    ] {
        if step.is_multiple_of(every) {
            part.turn(&mut shared);
        }
    }
}

pub fn run(lands: u64) {
    println!(
        "land, with people or without: share of what one sees that differs from day {} on days {:?}; from the day a year before",
        LOOKS[0],
        &LOOKS[1..]
    );
    let all: Vec<(u64, [Vec<f32>; 2])> = std::thread::scope(|s| {
        let lanes: Vec<_> = (0..4)
            .map(|c| {
                s.spawn(move || {
                    (c..lands)
                        .step_by(4)
                        .map(|k| {
                            let seed = (k + 900) * 7919 + 1;
                            let (mut w, mut alone) = (World::new(seed), World::new(seed).land);
                            let mut seen = [vec![], vec![]];
                            for day in 1..=LOOKS[3] {
                                for n in 0..DAY_STEPS {
                                    w.pass();
                                    empty(&mut alone, (day - 1) * DAY_STEPS + n);
                                }
                                if LOOKS.contains(&day) {
                                    seen[0].push(sight(&w.land));
                                    seen[1].push(sight(&alone));
                                }
                            }
                            let tell = |v: &Vec<Vec<u8>>| vec![apart(&v[0], &v[1]), apart(&v[0], &v[2]), apart(&v[0], &v[3]), apart(&v[1], &v[2]), apart(&v[2], &v[3])];
                            let out = [tell(&seen[0]), tell(&seen[1])];
                            println!("{k} {} people: {:.2?} without {:.2?}", w.people.bodies.len(), out[0], out[1]);
                            (k, out)
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        lanes.into_iter().flat_map(|l| l.join().unwrap()).collect()
    });
    for (n, name) in ["with people", "without"].iter().enumerate() {
        let mean: Vec<String> = (0..5).map(|k| format!("{:.3}", all.iter().map(|a| a.1[n][k]).sum::<f32>() / all.len() as f32)).collect();
        println!("{name}: {} (year {YEAR} days)", mean.join(" "));
    }
}
