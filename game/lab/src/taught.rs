//! Does teaching work, and does it save lives? `curve`: how many can do something, day by day. `run`: the same land with and without a
//! teacher until winter, and then hard days on which only some ways to get food are left.

use crate::teacher::{act, can, God, GODS, NAMES};
use aimpire_core::{
    people::{ground::RAW, hunt::HERDS, How, What},
    save,
    weather::DAY_STEPS,
    World,
};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

/// When the copies of a land part, and when winter starts and ends.
const PART: u64 = 20;
const STARTS: u64 = 85;
const ENDS: u64 = 118;
const DAYS: [u64; 7] = [6, 10, 20, 30, 45, 60, 85];

/// The same work for every land, on every core.
pub fn lands<T: Send>(many: u64, from: u64, work: impl Fn(u64) -> T + Sync) -> Vec<T> {
    let (next, work) = (AtomicU64::new(0), &work);
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    let mut all: Vec<(u64, T)> = std::thread::scope(|s| {
        let one = || {
            let mine = std::iter::from_fn(|| Some(next.fetch_add(1, Relaxed)).filter(|k| *k < many));
            mine.map(|k| (k, work((k + from) * 7919 + 1))).collect::<Vec<_>>()
        };
        let hands: Vec<_> = (0..cores).map(|_| s.spawn(one)).collect();
        hands.into_iter().flat_map(|h| h.join().expect("a land crashed")).collect()
    });
    all.sort_by_key(|a| a.0);
    all.into_iter().map(|a| a.1).collect()
}

/// The share of everybody on the land who can do it well.
fn everybody(w: &World, skill: &[usize]) -> f32 {
    let many = |t: usize| w.people.bodies.iter().filter(|b| b.tribe as usize == t).count() as f32;
    (0..w.people.tribes.len()).map(|t| can(w, t, skill) * many(t)).sum::<f32>() / w.people.bodies.len().max(1) as f32
}

pub fn mean(v: &[f32]) -> (f32, f32) {
    let many = v.len() as f32;
    let mean = v.iter().sum::<f32>() / many;
    (mean, (v.iter().map(|x| (x - mean) * (x - mean)).sum::<f32>() / (many - 1.0).max(1.0) / many).sqrt())
}

/// How many can do it on each day, with each god.
pub fn curve(many: u64, from: u64, skill: &[usize]) {
    println!("% who can: {}, on days {DAYS:?}", skill.iter().map(|d| NAMES[*d]).collect::<Vec<_>>().join(" or "));
    for (god, name) in GODS {
        let all = lands(many, from, |seed| {
            let mut w = World::new(seed);
            DAYS.map(|day| {
                while w.step < day * DAY_STEPS {
                    act(&mut w, god, skill);
                    w.pass();
                }
                100.0 * everybody(&w, skill)
            })
        });
        let row = (0..DAYS.len()).map(|d| mean(&all.iter().map(|a| a[d]).collect::<Vec<_>>()));
        println!("{name:32}{}", row.map(|(m, off)| format!("{m:5.0} +-{off:2.0}")).collect::<Vec<_>>().join("  "));
    }
}

struct Came {
    acts: usize,
    before: f32,
    after: f32,
    want: f32,
    can: f32,
    /// In winter, day by day: the share that wears something warm (half of what is best or more), how warm it is, and how hungry and cold everybody is.
    worn: [f32; 4],
    /// For each people on the first day of winter: how many, whether half of them can do it, and how many died of want.
    peoples: Vec<(f32, bool, f32)>,
}

fn winter(mut w: World, god: God, skill: &[usize], hard: std::ops::Range<u64>, open: &[usize]) -> Came {
    let had = w.deeds.len();
    while w.step < STARTS * DAY_STEPS {
        act(&mut w, god, skill);
        w.pass();
    }
    let mut came = Came {
        acts: w.deeds.len() - had,
        before: w.people.bodies.len() as f32,
        after: 0.0,
        want: 0.0,
        can: 100.0 * everybody(&w, skill),
        worn: [0.0; 4],
        peoples: vec![],
    };
    for t in 0..w.people.tribes.len() {
        let many = w.people.bodies.iter().filter(|b| b.tribe as usize == t).count() as f32;
        came.peoples.push((many, can(&w, t, skill) >= 0.5, 0.0));
    }
    let shut: Vec<usize> = [2, 3, 4, 5, 6, 7, RAW, HERDS].into_iter().filter(|d| !open.contains(d)).collect();
    while w.step < ENDS * DAY_STEPS {
        let now = hard.contains(&(w.step / DAY_STEPS));
        if w.step.is_multiple_of(DAY_STEPS / 4) && !w.people.bodies.is_empty() {
            let all = (w.people.bodies.len() as u64 * 4 * (ENDS - STARTS)) as f32;
            for b in &w.people.bodies {
                let warm = b.worn.as_ref().map_or(0.0, |w| w.warm);
                [f32::from(u8::from(warm >= 0.5)), warm, b.wants[1], b.wants[2]]
                    .iter()
                    .enumerate()
                    .for_each(|(n, v)| came.worn[n] += v / all);
            }
        }
        w.people.ground.shut = if now { shut.clone() } else { vec![] };
        w.pass();
    }
    came.after = w.people.bodies.len() as f32;
    for t in w.people.tales.iter().filter(|t| t.step >= STARTS * DAY_STEPS) {
        if matches!(
            t.what,
            What::Died {
                how: How::Thirst | How::Hunger | How::Cold,
                god: false,
                ..
            }
        ) {
            came.want += 1.0;
            came.peoples.get_mut(t.tribe as usize).into_iter().for_each(|p| p.2 += 1.0);
        }
    }
    came
}

/// `hard` are the days on which only the doings in `open` give food.
pub fn run(many: u64, from: u64, skill: &[usize], hard: std::ops::Range<u64>, open: &[usize]) {
    let gods = [
        (God::Nothing, "no god"),
        (God::PraisesOnce { from: PART, every: 1 }, "praise, once a day"),
        (God::PraisesOnce { from: STARTS - 22, every: 1 }, "praise, once a day, last 22 days"),
        (God::PraisesOnce { from: PART, every: 3 }, "praise, every third day"),
    ];
    let all = lands(many, from, |seed| {
        let mut w = World::new(seed);
        (0..PART * DAY_STEPS).for_each(|_| w.pass());
        let bytes = save::save(&w);
        let copy = || save::open(&bytes).unwrap_or_else(|_| panic!("a save just written"));
        let mut came: Vec<Came> = gods.iter().map(|g| winter(copy(), g.0, skill, hard.clone(), open)).collect();
        // The same again without a god, but for one roll of the dice: how much is luck.
        let mut other = copy();
        other.people.minds.people[0].luck.unit();
        came.push(winter(other, God::Nothing, skill, hard.clone(), open));
        // Said at once, so that a long run that is cut off is not lost: land, god, people before and after, dead of want, % who can, warm.
        for (n, c) in came.iter().enumerate() {
            eprintln!("land {seed} {n} {} {} {} {:.0} {:.3} {}", c.before, c.after, c.want, c.can, c.worn[0], c.acts);
        }
        came
    });
    println!("only {open:?} give food on days {hard:?}; taught: {}", skill.iter().map(|d| NAMES[*d]).collect::<Vec<_>>().join(" or "));
    println!(
        "{:32} acts a land   can when winter starts   people before, after   dead of want   more alive a land than without a god",
        ""
    );
    for (n, name) in gods.iter().map(|g| g.1).chain(["no god, other luck"]).enumerate() {
        let sum = |f: &dyn Fn(&Came) -> f32| all.iter().map(|a| f(&a[n])).sum::<f32>();
        let more = mean(&all.iter().map(|a| a[n].after - (a[0].after + a[gods.len()].after) / 2.0).collect::<Vec<_>>());
        println!(
            "{name:32} {:6.1}     {:4.0}%      {:5} {:5}     {:5}     {:5.2} +- {:.2}",
            sum(&|c| c.acts as f32) / many as f32,
            sum(&|c| c.can) / many as f32,
            sum(&|c| c.before),
            sum(&|c| c.after),
            sum(&|c| c.want),
            more.0,
            more.1
        );
        let share = |c: &Came| 100.0 * c.want / c.before.max(1.0);
        let fewer = mean(&all.iter().map(|a| share(&a[n]) - (share(&a[0]) + share(&a[gods.len()])) / 2.0).collect::<Vec<_>>());
        println!("      of 100 alive before winter, {:.1} +- {:.1} more die of want than without a god", fewer.0, fewer.1);
        let of = [0, 1, 2, 3].map(|k| sum(&|c| c.worn[k]) / many as f32);
        println!(
            "      in winter {:.0}% are warmly dressed, {:.2} warm over everybody; hunger {:.2}, cold {:.2}",
            100.0 * of[0],
            of[1],
            of[2],
            of[3]
        );
        for (good, says) in [(true, "half of them or more can"), (false, "fewer can")] {
            let those: Vec<_> = all.iter().flat_map(|a| &a[n].peoples).filter(|p| p.0 > 0.0 && p.1 == good).collect();
            let (people, dead) = those.iter().fold((0.0, 0.0), |s, p| (s.0 + p.0, s.1 + p.2));
            println!("      {says}: {} peoples, {dead} of {people} dead of want", those.len());
        }
    }
}
