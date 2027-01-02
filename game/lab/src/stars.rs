//! What becomes of stars that fall: when, who fetched how many pieces, and what they made of them.

use aimpire_core::{
    people::{stars::STAR, How, What},
    weather::{Event, DAY_STEPS},
    world::World,
};

/// What is left of a land: people, peoples, pieces given and taken, killed by strangers, and how the peoples that are left feel about each other.
type End = (f32, f32, f32, f32, f32, Vec<f32>);

fn live(seed: u64, days: u64, none: bool) -> (String, End) {
    let mut w = World::new(seed);
    for _ in 0..days * DAY_STEPS {
        w.pass();
        if none {
            w.land.island.stars.clear();
        }
    }
    let began = w.land.island.day - days as u32;
    let fell: Vec<String> = w
        .land
        .island
        .news
        .iter()
        .filter(|n| n.what == Event::Star && n.day >= began)
        .map(|n| (n.day - began).to_string())
        .collect();
    let fetched: Vec<String> = w
        .people
        .tales
        .iter()
        .filter_map(|t| match t.what {
            What::Fetched { left, .. } => Some(format!("{}:{}({left})", t.step / DAY_STEPS, t.tribe)),
            _ => None,
        })
        .collect();
    let dealt: Vec<String> = w
        .people
        .tales
        .iter()
        .filter_map(|t| match t.what {
            What::Dealt { deed: 2, star: true, other, .. } => Some(format!("{}:{} gave to {other}", t.step / DAY_STEPS, t.tribe)),
            What::Dealt { deed: 3, star: true, other, .. } => Some(format!("{}:{} took from {other}", t.step / DAY_STEPS, t.tribe)),
            _ => None,
        })
        .collect();
    let of = |thing: &aimpire_core::craft::Thing| thing.kinds.iter().any(|k| k.from >> STAR & 1 == 1);
    let mut line = format!("{seed}: fell {}; fetched {}\n    {}\n", fell.join(" "), fetched.join(" "), dealt.join(", "));
    for (t, tribe) in w.people.tribes.iter().enumerate() {
        let own: Vec<u32> = w.people.bodies.iter().filter(|b| b.tribe as usize == t).map(|b| b.id).collect();
        // For each doing where the best they have is made with it: how much that gives, and the best without it.
        let best = |doing: usize, with: bool| {
            let known = own.iter().filter_map(|id| w.people.minds.person(*id)).flat_map(|p| &p.known[doing]);
            known
                .filter(|k| w.people.minds.works.get(&k.work).is_some_and(|o| of(&o.thing) == with))
                .map(|k| k.worth())
                .fold(0.0, f32::max)
        };
        let uses: Vec<String> = (0..tribe.best.len())
            .filter(|d| best(*d, true) > best(*d, false))
            .map(|d| format!("{d}: {:.2} for {:.2}", best(d, true), best(d, false)))
            .collect();
        line += &format!(
            "    people {t}, {} of them, {} pieces, prize them {:.2}; best with it {}\n",
            own.len(),
            tribe.have[STAR],
            tribe.prizes,
            uses.join(", ")
        );
    }
    let count = |f: fn(&What) -> bool| w.people.tales.iter().filter(|t| f(&t.what)).count() as f32;
    let lives = |t: u8| w.people.bodies.iter().any(|b| b.tribe == t);
    let living: Vec<u8> = (0..w.people.tribes.len() as u8).filter(|t| lives(*t)).collect();
    let feel = |a: u8, b: u8| (w.people.stands(a, b).unwrap_or(0.0) + w.people.stands(b, a).unwrap_or(0.0)) / 2.0;
    let pairs = living.iter().flat_map(|a| living.iter().filter(move |b| a < b).map(move |b| (*a, *b)));
    let end = (
        w.people.bodies.len() as f32,
        living.len() as f32,
        count(|t| matches!(t, What::Dealt { deed: 2, star: true, .. })),
        count(|t| matches!(t, What::Dealt { deed: 3, star: true, .. })),
        count(|t| matches!(t, What::Died { how: How::Fought, .. })),
        pairs.map(|(a, b)| feel(a, b)).collect(),
    );
    (line, end)
}

/// With `none`, every star is gone as soon as it has fallen, to compare.
pub fn run(lands: u64, days: u64, none: bool) {
    println!("days a star fell; day:people(pieces left) for each piece fetched");
    let all: Vec<End> = std::thread::scope(|s| {
        let work: Vec<_> = (0..4)
            .map(|c| {
                s.spawn(move || {
                    let one = |k: u64| {
                        let (line, end) = live((k + 300) * 7919 + 1, days, none);
                        print!("{line}");
                        end
                    };
                    (c..lands).step_by(4).map(one).collect::<Vec<_>>()
                })
            })
            .collect();
        work.into_iter().flat_map(|w| w.join().expect("a land")).collect()
    });
    let mean = |f: &dyn Fn(&End) -> f32| {
        let n = all.len() as f32;
        let m = all.iter().map(f).sum::<f32>() / n;
        let v = all.iter().map(|e| (f(e) - m) * (f(e) - m)).sum::<f32>() / (n - 1.0).max(1.0);
        format!("{m:.1} +- {:.1}", (v / n).sqrt())
    };
    println!(
        "a land: people {}, peoples {}, told of pieces given {}, taken {}, killed by strangers {}",
        mean(&|e| e.0),
        mean(&|e| e.1),
        mean(&|e| e.2),
        mean(&|e| e.3),
        mean(&|e| e.4)
    );
    let pairs: Vec<f32> = all.iter().flat_map(|e| e.5.clone()).collect();
    println!(
        "pairs {}: fond {}, hostile {}",
        pairs.len(),
        pairs.iter().filter(|m| **m > 0.25).count(),
        pairs.iter().filter(|m| **m < -0.25).count()
    );
}
