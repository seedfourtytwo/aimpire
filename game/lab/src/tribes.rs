//! Lets people live on their land without stones, on every core, and says how they fared.

use std::fmt::Write;

use aimpire_core::{
    beasts::{Wild, MOMENT},
    craft::doings::DOINGS,
    fires::{self, Burning},
    land::Land,
    marks::Wear,
    part::{Part, Shared},
    people::{How, People, What},
    weather::{Dials, Weather, DAY_STEPS},
};

/// What became of one land.
struct Fate {
    line: String,
    alive: bool,
    /// How differently the two tribes spent the last quarter, how much they changed since the one before, and how different the stuff in what they have is.
    apart: [f32; 3],
}

/// Half the sum of differences between two lists of shares: 0 the same, 1 nothing in common.
fn unlike(a: &[f32], b: &[f32]) -> f32 {
    let (x, y) = (a.iter().sum::<f32>().max(1.0), b.iter().sum::<f32>().max(1.0));
    a.iter().zip(b).map(|(p, q)| (p / x - q / y).abs()).sum::<f32>() / 2.0
}

/// How many cells of each lying stuff are in the best things a tribe has.
fn stuff(people: &People, tribe: u8) -> Vec<f32> {
    let mut sum = vec![0.0; 19];
    for b in people.bodies.iter().filter(|b| b.tribe == tribe) {
        let known = people.minds.person(b.id).map(|p| &p.known);
        for k in known.into_iter().flatten().filter_map(|row| row.first()) {
            let thing = &people.minds.works[&k.work].thing;
            for kind in (0..thing.stuff.len()).filter_map(|i| thing.at(i)) {
                (0..19).filter(|n| kind.from >> n & 1 == 1).for_each(|n| sum[n] += 1.0 / kind.from.count_ones() as f32);
            }
        }
    }
    sum
}

fn one(seed: u64, days: u64, show: bool, blind: bool) -> Fate {
    let mut land = Land::new(seed, Dials::default());
    let mut people = People::new(seed, &land);
    people.minds.habits.blind = blind;
    // What each tribe did, by quarter of the whole time.
    let mut did = vec![[[0.0f32; DOINGS]; 8]; 4];
    let (mut born, mut died, mut told) = (0, [0; 8], 0);
    let (mut line, mut lit) = (String::new(), [0; 8]);
    for day in 0..days {
        for turn in 0..DAY_STEPS / people.every() {
            let step = day * DAY_STEPS + turn * people.every();
            if step.is_multiple_of(Weather.every()) {
                Weather.turn(&mut Shared { step, land: &mut land });
            }
            if step.is_multiple_of(MOMENT) {
                Wild.turn(&mut Shared { step, land: &mut land });
            }
            if step.is_multiple_of(fires::MOMENT) {
                Burning.turn(&mut Shared { step, land: &mut land });
            }
            if step.is_multiple_of(Wear.every()) {
                Wear.turn(&mut Shared { step, land: &mut land });
            }
            people.turn(&mut Shared { step, land: &mut land });
            for (tried, _) in people.bodies.iter().filter_map(|b| b.last.as_ref()).filter(|l| l.0.step == step) {
                let tribe = people.body(tried.who).map_or(0, |b| b.tribe as usize);
                did[(day * 4 / days) as usize][tribe][tried.doing] += 1.0;
            }
            for t in people.tales.iter().filter(|t| t.step == step) {
                match t.what {
                    What::Born { .. } => born += 1,
                    What::Died { how, .. } => {
                        died[match how {
                            How::Thirst => 0,
                            How::Hunger => 1,
                            How::Cold => 2,
                            How::Age => 3,
                            How::Struck => 4,
                            How::Fell => 5,
                            How::Mauled => 6,
                            How::Fought => 7,
                        }] += 1
                    }
                    What::Met { .. } => told += 1,
                    What::Gone => {
                        let _ = writeln!(line, "  tribe {} gone on day {day}, {:.0} degrees", t.tribe, land.island.sky.heat);
                    }
                    _ => {}
                }
            }
        }
        people.tribes.iter().enumerate().filter(|(_, t)| t.place.fire).for_each(|(n, _)| lit[n] += 1);
        if show && day % 10 == 9 {
            let count = |t: u8| people.bodies.iter().filter(|b| b.tribe == t).count();
            let mean = |n: usize| people.bodies.iter().map(|b| b.wants[n]).sum::<f32>() / people.bodies.len().max(1) as f32;
            println!(
                "  day {:3} {:5.1} degrees, people {:?}, wants {:.2} {:.2} {:.2}, tries {}",
                day + 1,
                land.island.sky.heat,
                [count(0), count(1)],
                mean(0),
                mean(1),
                mean(2),
                people.minds.people.iter().map(|p| p.tried.len()).sum::<usize>()
            );
        }
    }
    let left: Vec<usize> = (0..people.tribes.len()).map(|t| people.bodies.iter().filter(|b| b.tribe as usize == t).count()).collect();
    line += &format!(
        "seed {seed}: people {left:?}, born {born}, died of thirst {} hunger {} cold {} age {} an animal {}, meetings {told}\n",
        died[0], died[1], died[2], died[3], died[6]
    );
    let _ = writeln!(line, "    {:?}, days with fire at home {:?}", land.fires.tally, lit);
    let m = &land.marks;
    let lost = m
        .standing
        .iter()
        .map(|s| format!("{}:{:.1}@{}", s.doing, s.gives.iter().sum::<f32>(), s.age))
        .collect::<Vec<_>>()
        .join(" ");
    let _ = writeln!(line, "    {:?}, standing (doing:worth@age) {lost}, worn {:.0} cells", m.tally, m.worn.iter().sum::<f32>());
    let _ = writeln!(line, "    {:?}, animals left {:?}", land.beasts.tally, [0, 1, 2, 3].map(|k| land.beasts.count(k)));
    let dressed: Vec<String> = people.bodies.iter().filter_map(|b| b.worn.as_ref()).map(|w| format!("{:.1}", w.warm)).collect();
    let _ = writeln!(line, "    dressed {} of {}: {}", dressed.len(), people.bodies.len(), dressed.join(" "));
    for t in &people.tribes {
        let best: Vec<String> = t.best.iter().map(|b| format!("{b:.1}")).collect();
        line += &format!("    lies {:018b}, best {}\n", t.seen, best.join(" "));
    }
    let apart = [
        unlike(&did[3][0], &did[3][1]),
        (unlike(&did[2][0], &did[3][0]) + unlike(&did[2][1], &did[3][1])) / 2.0,
        unlike(&stuff(&people, 0), &stuff(&people, 1)),
    ];
    let _ = writeln!(line, "    days differ {:.2}, from the quarter before {:.2}, stuff differs {:.2}", apart[0], apart[1], apart[2]);
    Fate {
        line,
        alive: left[..2].iter().all(|n| *n > 0),
        apart,
    }
}

pub fn run(worlds: u64, days: u64, blind: bool) {
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get() as u64);
    let mut fates: Vec<(u64, Fate)> = std::thread::scope(|s| {
        let work = |c: u64| move || (c..worlds).step_by(cores as usize).map(|w| (w, one(w + 1, days, worlds == 1, blind))).collect::<Vec<_>>();
        let hands: Vec<_> = (0..cores).map(|c| s.spawn(work(c))).collect();
        hands.into_iter().flat_map(|h| h.join().expect("a land crashed")).collect()
    });
    fates.sort_by_key(|f| f.0);
    fates.iter().for_each(|f| print!("{}", f.1.line));
    let alive: Vec<&Fate> = fates.iter().map(|f| &f.1).filter(|f| f.alive).collect();
    let mean = [0, 1, 2].map(|n| alive.iter().map(|f| f.apart[n]).sum::<f32>() / alive.len().max(1) as f32);
    println!("where both live: days differ {:.2}, from the quarter before {:.2}, stuff differs {:.2}", mean[0], mean[1], mean[2]);
    println!("both tribes alive in {} of {worlds}", fates.iter().filter(|f| f.1.alive).count());
}
