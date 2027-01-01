//! Do clothes and fire save lives in winter? Each land lives to day 80 once and then goes on several times: as it is, with the warmest
//! clothes and the best fire anybody there knows for everybody, and without any. `once` is done on day 80, `daily` every morning after it.
//! Without a god.

use aimpire_core::{
    craft::{doings::outcome, Thing},
    minds::person::Known,
    people::{How, People, What, BURNS, WEARS},
    save,
    weather::{DAY_STEPS, YEAR},
    World,
};

const PART: u64 = 80;
const WINTER: u64 = 85;
const ENDS: u64 = 118;
const ARMS: [&str; 5] = ["as it is", "best once", "best daily", "none once", "none daily"];

/// People on the first day of winter and at the end, dead of thirst, hunger and cold, and how warm clothes were on average over winter.
#[derive(Default, Clone, Copy)]
struct End {
    before: f32,
    after: f32,
    dead: [f32; 3],
    warm: f32,
    heat: f32,
    /// Share of the land, over the winter, where ice and where snow shut things.
    iced: f32,
    snowed: f32,
}

/// The best way of a doing that anybody here knows, and the thing for it.
fn best(people: &People, doing: usize) -> Option<(Known, Thing)> {
    let all = people.minds.people.iter().flat_map(|p| &p.known[doing]);
    let things = all.filter_map(|k| Some((k.clone(), people.minds.works.get(&k.work)?.thing.clone())));
    things.max_by(|a, b| outcome(&a.1, doing)[2].total_cmp(&outcome(&b.1, doing)[2]))
}

fn change(people: &mut People, give: bool, had: &[Option<(Known, Thing)>; 2]) {
    for (doing, best) in [WEARS, BURNS].into_iter().zip(had) {
        for p in &mut people.minds.people {
            p.known[doing].clear();
            if let Some((known, _)) = best.as_ref().filter(|_| give) {
                p.known[doing].push(known.clone());
            }
        }
    }
    for b in &mut people.bodies {
        b.worn = None;
        if let Some((_, thing)) = had[0].as_ref().filter(|_| give) {
            b.dress(thing, outcome(thing, WEARS)[2]);
        }
    }
}

fn day(w: &mut World) {
    (0..DAY_STEPS).for_each(|_| w.pass());
}

/// How many live at the end of each of the first winters, if nobody helps.
pub fn years(lands: u64, years: u64) {
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get() as u64);
    let lived = |k: u64| {
        let mut w = World::new((k + 200) * 7919 + 1);
        let mut left = vec![];
        for d in 0..(years - 1) * u64::from(YEAR) + ENDS {
            let of_year = d % u64::from(YEAR);
            if of_year == WINTER || of_year == ENDS - 1 {
                left.push(w.people.bodies.len());
            }
            day(&mut w);
        }
        left
    };
    let mut all: Vec<(u64, Vec<usize>)> = std::thread::scope(|s| {
        let work: Vec<_> = (0..cores)
            .map(|c| s.spawn(move || (c..lands).step_by(cores as usize).map(|k| (k, lived(k))).collect::<Vec<_>>()))
            .collect();
        work.into_iter().flat_map(|w| w.join().expect("a land")).collect()
    });
    all.sort_by_key(|a| a.0);
    for y in 0..years as usize {
        let sum = |n: usize| all.iter().map(|a| a.1[n]).sum::<usize>();
        let empty = all.iter().filter(|a| a.1[2 * y + 1] == 0).count();
        println!("winter {}: {} people before, {} after, nobody left on {empty} of {lands} lands", y + 1, sum(2 * y), sum(2 * y + 1));
        println!("  {}", all.iter().map(|a| format!("{}>{}", a.1[2 * y], a.1[2 * y + 1])).collect::<Vec<_>>().join(" "));
    }
}

fn winter(mut w: World, arm: usize) -> End {
    let had = [best(&w.people, WEARS), best(&w.people, BURNS)];
    let mut end = End::default();
    let mut days = 0.0;
    for d in PART..ENDS {
        if d == WINTER {
            end.before = w.people.bodies.len() as f32;
        }
        if arm > 0 && (d == PART || arm.is_multiple_of(2)) {
            change(&mut w.people, arm < 3, &had);
        }
        day(&mut w);
        if d >= WINTER && !w.people.bodies.is_empty() {
            days += 1.0;
            end.warm += w.people.bodies.iter().filter_map(|b| b.worn.as_ref()).map(|c| c.warm).sum::<f32>() / w.people.bodies.len() as f32;
        }
        if d >= WINTER {
            let l = &w.land.island;
            let days = (ENDS - WINTER) as f32;
            let shore: Vec<usize> = l.order.iter().map(|i| *i as usize).filter(|i| l.is_shore(*i)).collect();
            end.iced += shore.iter().filter(|i| l.ice[**i] > 0.065).count() as f32 / shore.len() as f32 / days;
            end.snowed += l.order.iter().filter(|i| l.snow[**i as usize] > 0.17).count() as f32 / l.order.len() as f32 / days;
            end.heat += w.land.island.sky.heat / (ENDS - WINTER) as f32;
        }
    }
    end.warm /= f32::max(days, 1.0);
    end.after = w.people.bodies.len() as f32;
    for tale in w.people.tales.iter().filter(|t| t.step >= PART * DAY_STEPS) {
        let What::Died { how, god: false, .. } = tale.what else { continue };
        if let Some(of) = [How::Thirst, How::Hunger, How::Cold].iter().position(|h| *h == how) {
            end.dead[of] += 1.0;
        }
    }
    end
}

/// `one` only lives on as it is, which is five times faster.
pub fn run(lands: u64, from: u64, one: bool) {
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get() as u64);
    let lived = |k: u64| {
        let seed = (k + from) * 7919 + 1;
        let mut w = World::new(seed);
        (0..PART).for_each(|_| day(&mut w));
        let bytes = save::save(&w);
        [0, 1, 2, 3, 4].map(|arm| {
            if arm > 0 && one {
                End::default()
            } else {
                winter(save::open(&bytes).unwrap_or_else(|_| panic!("a save just written")), arm)
            }
        })
    };
    let mut all: Vec<(u64, [End; 5])> = std::thread::scope(|s| {
        let work: Vec<_> = (0..cores)
            .map(|c| s.spawn(move || (c..lands).step_by(cores as usize).map(|k| (k, lived(k))).collect::<Vec<_>>()))
            .collect();
        work.into_iter().flat_map(|w| w.join().expect("a land")).collect()
    });
    all.sort_by_key(|a| a.0);
    for (arm, name) in ARMS.iter().enumerate() {
        let sum = |f: &dyn Fn(&End) -> f32| all.iter().map(|a| f(&a.1[arm])).sum::<f32>();
        // Compared land by land with the same land left as it is, and how far off that may be by chance.
        let more: Vec<f32> = all.iter().map(|a| a.1[arm].after - a.1[0].after).collect();
        let n = more.len() as f32;
        let mean = more.iter().sum::<f32>() / n;
        let off = (more.iter().map(|m| (m - mean) * (m - mean)).sum::<f32>() / (n - 1.0).max(1.0) / n).sqrt();
        println!(
            "{name:10}: {} before, {} after; dead of thirst {}, hunger {}, cold {}; clothes {:.2}; alive a land {mean:+.1} (± {off:.1})",
            sum(&|e| e.before),
            sum(&|e| e.after),
            sum(&|e| e.dead[0]),
            sum(&|e| e.dead[1]),
            sum(&|e| e.dead[2]),
            sum(&|e| e.warm) / n
        );
        println!(
            "  {}",
            all.iter()
                .map(|a| format!("{}({:.0}° {:.0}/{:.0})", a.1[arm].after, a.1[arm].heat, a.1[arm].iced * 100.0, a.1[arm].snowed * 100.0))
                .collect::<Vec<_>>()
                .join(" ")
        );
    }
}
