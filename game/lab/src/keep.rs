//! Do peoples come upon keeping food, does it spread, and does it feed them in winter? Without stones, which is much faster. A god does nothing,
//! or looks in four times a day from day 50 until
//! winter and praises, in each people, whoever just put food by in the way that kept it longest.

use aimpire_core::{
    beasts::{Wild, MOMENT},
    land::Land,
    part::{Part, Shared},
    people::{stores::PUTS, How, People, What},
    weather::{Dials, DAY_STEPS},
    Deed,
};

const PRAISE: std::ops::Range<u64> = 50..85;
const WINTER: std::ops::Range<u64> = 85..118;

#[derive(Default, Clone)]
struct Year {
    /// Share of what they do that is putting food by: days 0 to 50, 50 to 85, winter.
    share: [[f32; 2]; 3],
    /// Put by and eaten from it in the same spans.
    food: [[f32; 2]; 3],
    /// On the first day of winter: put by for each person, and how many have liked or known it.
    stock: f32,
    know: f32,
    before: f32,
    after: f32,
    dead: f32,
    praised: f32,
    carved: f32,
    /// For each ten days: people, put by, eaten, gone bad, and what is there at the end.
    tens: [[f32; 6]; 12],
    /// Peoples alive on the first day of winter, how many live by it (1.5 food for each put by), and dead of want in those and the others.
    peoples: [f32; 2],
    want: [f32; 2],
    /// Dead of thirst, hunger and cold, in peoples without a store and with one.
    of: [[f32; 3]; 2],
    people: [f32; 2],
}

/// What the god does.
#[derive(Clone, Copy, PartialEq)]
enum God {
    Nothing,
    Praises,
    /// Carves the way that kept food longest into a stone by the home, every ten days.
    Carves,
    Both,
}

fn live(seed: u64, god: God) -> Year {
    let mut land = Land::new(seed, Dials::default());
    let mut people = People::new(seed, &land);
    let mut year = Year::default();
    let (mut keeps, mut carved) = ([false; 4], [None; 4]);
    for step in (0..WINTER.end * DAY_STEPS).step_by(people.every() as usize) {
        let day = step / DAY_STEPS;
        let span = usize::from(day >= PRAISE.start) + usize::from(day >= WINTER.start);
        if step % DAY_STEPS == 0 {
            land.pass_day();
        }
        if step == WINTER.start * DAY_STEPS {
            year.before = people.bodies.len() as f32;
            let stock: f32 = people.stores.all.iter().map(|s| s.food).sum();
            year.stock = stock / year.before.max(1.0);
            let knows = |b: &&aimpire_core::people::Body| people.minds.person(b.id).is_some_and(|p| p.known[PUTS].first().is_some_and(|k| k.worth() > 1.5));
            year.know = people.bodies.iter().filter(knows).count() as f32 / year.before.max(1.0);
            for (t, tribe) in people.tribes.iter().enumerate() {
                let own = people.bodies.iter().filter(|b| b.tribe as usize == t).count() as f32;
                let near = |s: &&aimpire_core::people::stores::Store| (s.at[0] - tribe.home[0]).hypot(s.at[1] - tribe.home[1]) < 8.0;
                keeps[t] = people.stores.all.iter().filter(near).map(|s| s.food).sum::<f32>() > own * 1.5;
                if own > 0.0 {
                    year.peoples[usize::from(keeps[t])] += 1.0;
                    year.people[usize::from(keeps[t])] += own;
                }
            }
        }
        if step.is_multiple_of(MOMENT) {
            Wild.turn(&mut Shared { step, land: &mut land });
        }
        let had = people.stores.tally;
        people.turn(&mut Shared { step, land: &mut land });
        (0..2).for_each(|k| year.food[span][k] += people.stores.tally[k] - had[k]);
        let ten = &mut year.tens[day as usize / 10];
        ten[0] += people.bodies.len() as f32 * people.every() as f32 / DAY_STEPS as f32;
        (0..3).for_each(|k| ten[k + 1] += people.stores.tally[k] - had[k]);
        ten[5] += people.stores.tally[3] - had[3];
        ten[4] = people.stores.all.iter().map(|s| s.food).sum();
        for l in people.bodies.iter().filter_map(|b| b.last.as_ref()).filter(|l| l.0.step == step) {
            year.share[span][0] += 1.0;
            year.share[span][1] += f32::from(u8::from(l.0.doing == PUTS));
        }
        // Like somebody who looks in now and then: of those who just put food by, the one whose way kept food longest so far.
        if god != God::Nothing && PRAISE.contains(&day) && step % (DAY_STEPS / 4) == DAY_STEPS / 24 * 3 {
            for t in 0..people.tribes.len() {
                let just = people
                    .bodies
                    .iter()
                    .filter(|b| b.tribe as usize == t)
                    .filter_map(|b| Some((b.id, b.last.as_ref().filter(|l| l.0.doing == PUTS)?.0.work)));
                let kept = |work: u32| people.stores.all.iter().filter(|s| s.work == work).map(|s| s.lasted.max(s.age * s.good)).fold(0.0, f32::max);
                let best = just.map(|(who, work)| (who, kept(work))).filter(|b| b.1 > 2.0).max_by(|a, b| a.1.total_cmp(&b.1));
                let Some((who, _)) = best else { continue };
                if god != God::Praises && carved[t].is_none_or(|d| day >= d + 10) {
                    people.deed(&Deed::Carve { stone: t as u32, who }, &mut Shared { step, land: &mut land });
                    // There are no stones here, so it stands by the home.
                    let at = people.tribes[t].home;
                    land.meet.carved.iter_mut().filter(|c| c.stone == t as u32).for_each(|c| c.at = at);
                    carved[t] = Some(day);
                    year.carved += 1.0;
                }
                if god != God::Carves {
                    people.deed(&Deed::Praise { who, much: 800 }, &mut Shared { step, land: &mut land });
                    year.praised += 1.0;
                }
            }
        }
        if day >= WINTER.start {
            for t in people.tales.iter().rev().take_while(|t| t.step == step) {
                if let What::Died {
                    how: how @ (How::Thirst | How::Hunger | How::Cold),
                    ..
                } = t.what
                {
                    year.dead += 1.0;
                    let kept = usize::from(keeps[t.tribe as usize]);
                    year.want[kept] += 1.0;
                    let of = match how {
                        How::Thirst => 0,
                        How::Hunger => 1,
                        _ => 2,
                    };
                    year.of[kept][of] += 1.0;
                }
            }
        }
    }
    year.after = people.bodies.len() as f32;
    year
}

pub fn run(worlds: u64, from: u64) {
    // One number from 0 to 3 as the last word runs only that god.
    let only: Option<usize> = std::env::args().nth(4).and_then(|a| a.parse().ok());
    for (n, (god, name)) in [(God::Nothing, "no god"), (God::Praises, "praise"), (God::Carves, "carving"), (God::Both, "praise and carving")]
        .into_iter()
        .enumerate()
    {
        if only.is_some_and(|o| o != n) {
            continue;
        }
        let next = std::sync::atomic::AtomicU64::new(1);
        let work = || {
            let seeds = std::iter::from_fn(|| Some(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)).filter(|s| *s <= worlds));
            seeds.map(|s| (s, live(s + from, god))).collect::<Vec<_>>()
        };
        let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
        let mut all: Vec<(u64, Year)> = std::thread::scope(|s| {
            let hands: Vec<_> = (0..cores).map(|_| s.spawn(work)).collect();
            hands.into_iter().flat_map(|h| h.join().expect("a land crashed")).collect()
        });
        all.sort_by_key(|a| a.0);
        let sum = |f: &dyn Fn(&Year) -> f32| all.iter().map(|y| f(&y.1)).sum::<f32>();
        println!("{name}");
        println!(
            "    people {} before winter, {} after, {} dead of want; praised {} times, carved {}",
            sum(&|y| y.before),
            sum(&|y| y.after),
            sum(&|y| y.dead),
            sum(&|y| y.praised),
            sum(&|y| y.carved)
        );
        for (n, span) in ["until day 50", "until winter", "in winter"].iter().enumerate() {
            let share = 100.0 * sum(&|y| y.share[n][1]) / sum(&|y| y.share[n][0]);
            println!("    {span}: {share:.1}% of what they do; {:.0} put by, {:.0} eaten", sum(&|y| y.food[n][0]), sum(&|y| y.food[n][1]));
        }
        let n = worlds as f32;
        println!(
            "    on the first day of winter {:.2} meals put by for each, {:.0}% have a thing that loses less than about 6% a day",
            sum(&|y| y.stock) / n / 1.5,
            100.0 * sum(&|y| y.know) / n
        );
        for (k, name) in ["peoples without a store", "peoples with one"].iter().enumerate() {
            let of = [0, 1, 2].map(|h| sum(&|y| y.of[k][h]));
            println!(
                "    {name}: {}, {} of their {} people dead of want: {} thirst, {} hunger, {} cold",
                sum(&|y| y.peoples[k]),
                sum(&|y| y.want[k]),
                sum(&|y| y.people[k]),
                of[0],
                of[1],
                of[2]
            );
        }
        println!("    for one person a day, from day 0 in tens: put by, eaten, gone bad, given up for room; and what is there for each at the end");
        for t in 0..12 {
            let days = sum(&|y| y.tens[t][0]).max(0.01);
            let flow = [1, 2, 3, 5].map(|k| sum(&|y| y.tens[t][k]) / days);
            println!(
                "      {:3}: {:.2} {:.2} {:.2} {:.2}; {:.2}",
                t * 10,
                flow[0],
                flow[1],
                flow[2],
                flow[3],
                sum(&|y| y.tens[t][4]) * if t == 11 { 8.0 } else { 10.0 } / days
            );
        }
        println!("    after winter, land by land: {}", all.iter().map(|y| y.1.after.to_string()).collect::<Vec<_>>().join(" "));
    }
}
