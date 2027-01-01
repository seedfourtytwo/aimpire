//! What is in people's heads: how well they judge changes at each age, and the rules they live by, right and wrong.

use aimpire_core::{craft::doings::DOINGS, weather::DAY_STEPS, World};

pub fn run(lands: u64, days: u64, silent: bool) {
    let (mut ages, mut right, mut wrong, mut none) = ([[(0.0f32, 0.0f32); 7]; 3], 0, 0, 0);
    let (mut memories, mut others, mut dead, mut oldest) = (0, 0, 0, 0);
    for seed in 1..=lands {
        let mut w = World::new(seed * 7919 + 1);
        w.people.minds.habits.tells = !silent;
        for day in 1..=days {
            (0..DAY_STEPS).for_each(|_| w.pass());
            if day % 5 != 0 {
                continue;
            }
            for b in &w.people.bodies {
                let born = w.people.minds.person(b.id).map_or(0, |p| p.born) / DAY_STEPS;
                let (age, when) = (
                    (w.step / DAY_STEPS - born) as usize,
                    if born < 2 {
                        0
                    } else if born < 60 {
                        1
                    } else {
                        2
                    },
                );
                for d in 0..DOINGS {
                    let Some(i) = w.people.insight(b.id, d) else { continue };
                    if let Some(j) = i.judges {
                        let slot = &mut ages[when][(age / 10).min(6)];
                        *slot = (slot.0 + 1.0, slot.1 + j);
                    }
                    for r in i.rules.iter().take(3) {
                        match r.is * r.thinks {
                            x if x > 0.0 => right += 1,
                            x if x < 0.0 => wrong += 1,
                            _ => none += 1,
                        }
                    }
                }
            }
        }
        for b in w.people.bodies.iter().take(3) {
            for d in 0..DOINGS {
                let Some(i) = w.people.insight(b.id, d) else { continue };
                let rules: Vec<String> = i.rules.iter().take(3).map(|r| format!("{} {:+.2} (is {:+.2})", r.about, r.thinks, r.is)).collect();
                println!("land {seed} person {} {}: judges {:?}; {}", b.id, crate::teacher::NAMES[d], i.judges, rules.join(", "));
            }
            let head = &w.people.minds.heads[&b.id];
            let t = head
                .thought
                .as_ref()
                .map(|t| (t.doing, t.many, t.blind, t.had, t.ideas.iter().map(|i| (i.hope * 100.0).round() / 100.0).collect::<Vec<_>>(), t.came));
            println!("    last thought {t:?}, {} lessons", head.lessons.len());
        }
        for b in &w.people.bodies {
            let Some(p) = w.people.minds.person(b.id) else { continue };
            let lived = p.memory.lived();
            memories += lived.len();
            others += lived.iter().filter(|l| l.0 != b.id).count();
            dead += lived.iter().filter(|l| w.people.body(l.0).is_none()).count();
            oldest = oldest.max((w.step - lived.iter().map(|l| l.1).min().unwrap_or(w.step)) / DAY_STEPS);
        }
    }
    for (ages, when) in ages.iter().zip(["the first ones", "born before day 60", "born later"]) {
        println!(
            "{when} pick the better of two changes, by age in tens of days: {}",
            ages.map(|(n, s)| format!("{:.2} ({n})", s / n.max(1.0))).join("  ")
        );
    }
    println!("of {memories} memories {others} were lived by others, {dead} by people who are dead; the oldest is {oldest} days old");
    println!("their three clearest rules: {right} right, {wrong} the wrong way round, {none} that make no difference");
}

/// Changes people could make, with what their hands feel of them and what they would really give: `person doing worth-before worth-after best senses...`.
pub fn dump(lands: u64, days: u64) {
    use aimpire_core::{
        chance::Chance,
        craft::{change, outcome, sense},
    };
    for seed in 1..=lands {
        let mut w = World::new(seed * 7919 + 1);
        for day in 1..=days {
            (0..DAY_STEPS).for_each(|_| w.pass());
            if day % 8 != 0 {
                continue;
            }
            let mut luck = Chance::new(seed, "dump", day);
            for b in &w.people.bodies {
                let (Some(p), place) = (w.people.minds.person(b.id), &w.people.tribes[b.tribe as usize].place) else {
                    continue;
                };
                let all: Vec<_> = p.known.iter().flatten().filter_map(|k| Some(&w.people.minds.works.get(&k.work)?.thing)).collect();
                for d in (0..DOINGS - 1).filter(|d| !p.known[*d].is_empty()) {
                    for n in 0..30 {
                        let Some(from) = w.people.minds.works.get(&p.known[d][n % p.known[d].len()].work).map(|w| &w.thing) else {
                            continue;
                        };
                        let mut to = from.clone();
                        change::change(&mut to, Some(all[luck.below(all.len())]), place, &mut luck);
                        if to.cells() == 0 || aimpire_core::craft::looks(&to) == aimpire_core::craft::looks(from) {
                            continue;
                        }
                        let mut senses = [0.0; sense::SENSES];
                        sense::sense(from, &to, &mut senses);
                        let gives = |t| outcome(t, d, 1.0).iter().sum::<f32>();
                        let (a, b2) = (sense::facts(from), sense::facts(&to));
                        let text: Vec<String> = senses.iter().chain(&a).chain(&b2).map(|v| format!("{v:.3}")).collect();
                        println!("{seed}{:03} {d} {:.4} {:.4} {:.4} {}", b.id, gives(from), gives(&to), p.best(d), text.join(" "));
                    }
                }
            }
        }
    }
}
