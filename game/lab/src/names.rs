//! Do names made of two known words work on a real land? A god that rains, praises and heals now and then, and everything else that happens by itself.

use crate::taught::{lands, mean};
use aimpire_core::{
    chance::Chance,
    craft::doings::DOINGS,
    minds::tongue::spell,
    people::{
        names::{Names, Topic},
        senses::{ALL, SENSES},
        What,
    },
    weather::DAY_STEPS,
    Deed, World,
};

#[derive(Default)]
struct Life {
    first: [[f32; 4]; 6],
    shouts: [u32; 4],
    starved: usize,
    alive: usize,
    /// For each people at the end: how much the first word says on average, and how many lean the same way.
    order: Vec<(f32, f32)>,
    /// Kind of thing, how many have any name for it, and the share with the commonest one.
    settled: Vec<(usize, usize, f32)>,
    /// How alike two people of one people know a thing, by kind.
    alike: [Vec<f32>; 6],
    /// Share of a people that use the same word for a sense.
    senses: Vec<f32>,
    lines: Vec<String>,
}

const KINDS: [&str; 6] = ["you", "a people", "a spot", "a gift", "star", "sea"];

fn live(seed: u64, days: u64, how: Names) -> Life {
    let mut w = World::new(seed);
    w.people.named.how = how;
    let mut luck = Chance::new(seed, "namer", 0);
    for step in 1..=days * DAY_STEPS {
        if step % DAY_STEPS == 5000 && !w.people.bodies.is_empty() {
            let b = &w.people.bodies[luck.below(w.people.bodies.len())];
            let (who, at) = (b.id, [(b.at[0] * 1000.0) as i32, 0, (b.at[1] * 1000.0) as i32]);
            w.act(match luck.below(4) {
                0 => Deed::Rain { at },
                1 => Deed::Grow { at },
                2 => Deed::Heal { who },
                _ => Deed::Praise { who, much: 800 },
            });
        }
        w.pass();
    }
    let p = &w.people;
    let mut life = Life {
        first: p.named.tally.first,
        shouts: p.named.tally.shouts,
        starved: p.tales.iter().filter(|t| matches!(t.what, What::Died { how, .. } if (how as usize) < 3)).count(),
        alive: p.bodies.len(),
        ..Life::default()
    };
    for t in 0..p.tribes.len() as u8 {
        let own: Vec<_> = p.bodies.iter().filter(|b| b.tribe == t).collect();
        if own.len() < 4 {
            continue;
        }
        let f = own.iter().map(|b| b.naming.habit.first).sum::<f32>() / own.len() as f32;
        life.order.push((f, own.iter().filter(|b| (b.naming.habit.first > 0.5) == (f > 0.5)).count() as f32 / own.len() as f32));
        life.senses.extend(p.sense_words(t).into_iter().flatten().filter(|w| w.2 > 2).map(|w| w.1 as f32 / own.len() as f32));
        let topics: std::collections::BTreeSet<Topic> = own.iter().flat_map(|b| b.naming.known.iter().map(|k| k.topic)).collect();
        for topic in topics {
            let notions: Vec<&Vec<f32>> = own.iter().filter_map(|b| b.naming.of(topic)).filter(|k| k.met > 2).map(|k| &k.notion.0).collect();
            for (n, a) in notions.iter().enumerate() {
                for b in &notions[..n] {
                    life.alike[topic.kind()].push(a.iter().zip(*b).map(|(x, y)| x.min(*y)).sum());
                }
            }
            let Some((name, say, any)) = p.name_of(t, topic) else { continue };
            life.settled.push((topic.kind(), any, say as f32 / any as f32));
            let most = |s: u16| {
                let of = |d: usize| own.iter().filter(|b| b.words().understand(s) == Some(d)).count();
                let m = (0..DOINGS + SENSES).max_by_key(|d| of(*d)).filter(|d| of(*d) > 0);
                m.map_or("?".into(), |d| if d < DOINGS { format!("doing {d}") } else { format!("{:?}", ALL[d - DOINGS]) })
            };
            life.lines.push(format!(
                "  land {seed} people {t} ({} alive) call {topic:?} {} {} ({} + {}), {say} of {any}",
                own.len(),
                spell(name[0]),
                spell(name[1]),
                most(name[0]),
                most(name[1])
            ));
        }
    }
    life
}

pub fn run(many: u64, days: u64, from: u64, how: Option<&str>) {
    let how = match how {
        Some("fresh") => Names::Fresh,
        Some("off") => Names::Off,
        _ => Names::Parts,
    };
    let all = lands(many, from, |seed| live(seed, days, how));
    let first = [0, 1, 2, 3].map(|n| all.iter().flat_map(|l| &l.first).map(|f| f[n]).sum::<f32>());
    let of = |n: usize| 100.0 * first[n] / first[0].max(1.0);
    println!(
        "{how:?}: {:.0} names heard for the first time: {:.0}% right, {:.0}% wrong; a blind guess {:.0}%",
        first[0],
        of(1),
        of(2),
        of(3)
    );
    let s = [0, 1, 2, 3].map(|n| all.iter().map(|l| l.shouts[n]).sum::<u32>());
    println!("  shouts {}, heard by {}, understood by {}, {} came", s[0], s[1], s[2], s[3]);
    println!("  died of want {}, alive {}", all.iter().map(|l| l.starved).sum::<usize>(), all.iter().map(|l| l.alive).sum::<usize>());
    println!(
        "  how much the first word says, for each people: {:?}",
        all.iter().flat_map(|l| l.order.iter().map(|o| (o.0 * 100.0) as u32)).collect::<Vec<_>>()
    );
    println!(
        "  lean the same way in a people: {:.0}%",
        100.0 * mean(&all.iter().flat_map(|l| l.order.iter().map(|o| o.1)).collect::<Vec<_>>()).0
    );
    let words: Vec<f32> = all.iter().flat_map(|l| l.senses.clone()).collect();
    println!("  words for what they sense: {} in all, each said by {:.0}% of a people", words.len(), 100.0 * mean(&words).0);
    for (k, name) in KINDS.iter().enumerate() {
        let here: Vec<f32> = all.iter().flat_map(|l| &l.settled).filter(|s| s.0 == k && s.1 > 3).map(|s| s.2).collect();
        let alike: Vec<f32> = all.iter().flat_map(|l| l.alike[k].clone()).collect();
        let f = [0, 1, 2, 3].map(|n| all.iter().map(|l| l.first[k][n]).sum::<f32>());
        if f[0] > 0.0 {
            println!(
                "  {name}: first heard {:.0}, right {:.0}%, wrong {:.0}%, blind {:.0}%",
                f[0],
                100.0 * f[1] / f[0],
                100.0 * f[2] / f[0],
                100.0 * f[3] / f[0]
            );
        }
        if !here.is_empty() {
            println!(
                "  {name}: {} names, {:.0}% say the commonest; two of a people know it {:.0}% alike",
                here.len(),
                100.0 * mean(&here).0,
                100.0 * mean(&alike).0
            );
        }
    }
    all.iter().take(2).flat_map(|l| &l.lines).for_each(|l| println!("{l}"));
}
