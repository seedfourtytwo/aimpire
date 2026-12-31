//! Do sounds come to mean something, and does that help? The same lands three times: with words, with calls that all sound
//! the same (so pointing still works), and with nobody calling.

use aimpire_core::{
    beasts::{Wild, MOMENT},
    craft::doings::DOINGS,
    land::Land,
    minds::tongue::spell,
    part::{Part, Shared},
    people::{speech::How, People, What},
    weather::{Dials, DAY_STEPS},
};

const LATE: u64 = 3;

fn dials() -> Dials {
    let v = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<f32>().ok());
    let mut d = Dials::default();
    if let Some(r) = v("RAIN") {
        d.rain = r;
    }
    if let Some(h) = v("HEAT") {
        d.warmth = h;
    }
    d
}

/// What one land came to, summed so that lands can be added up.
#[derive(Clone, Default)]
struct Sum {
    lives: f32,
    died: f32,
    lack: f32,
    done: f32,
    lacks: [f32; 3],
    born: f32,
    good: f32,
    helped: f32,
    calls: f32,
    right: f32,
    wrong: f32,
    /// Calls in the last third: how many ears, and how often each doing was meant, to know what a good guess is worth.
    ears: f32,
    meant: [f32; DOINGS],
    alive: f32,
    /// Of the doings both tribes have a word for, how many have the same one.
    shared: f32,
    both: f32,
    agree: Vec<f32>,
    /// How many different sounds a tribe uses for the doings it has words for.
    sounds: f32,
    named: f32,
}

/// The word most of a tribe uses for each doing, and the share of those with any word who use it.
fn words(people: &People, tribe: u8) -> Vec<Option<(u16, f32, usize)>> {
    let row = |d: usize| {
        let all: Vec<u16> = people.bodies.iter().filter(|b| b.tribe == tribe).filter_map(|b| Some(b.tongue.word_for(d)?.0)).collect();
        let count = |s: u16| all.iter().filter(|o| **o == s).count();
        let most = all.iter().copied().max_by_key(|s| (count(*s), *s))?;
        Some((most, count(most) as f32 / all.len() as f32, all.len()))
    };
    (0..DOINGS).map(row).collect()
}

fn one(seed: u64, days: u64, how: How, show: bool) -> Sum {
    let mut land = Land::new(seed, dials());
    let mut people = People::new(seed, &land);
    people.speech.how = how;
    let mut sum = Sum::default();
    for day in 0..days {
        land.pass_day();
        for turn in 0..DAY_STEPS / people.every() {
            let step = day * DAY_STEPS + turn * people.every();
            if step.is_multiple_of(MOMENT) {
                Wild.turn(&mut Shared { step, land: &mut land });
            }
            people.turn(&mut Shared { step, land: &mut land });
            sum.done += people.bodies.iter().filter(|b| b.last.as_ref().is_some_and(|l| l.0.step == step)).count() as f32;
            sum.good += people
                .bodies
                .iter()
                .filter_map(|b| b.last.as_ref())
                .filter(|l| l.0.step == step)
                .map(|l| l.0.gave.iter().map(|g| g.max(0.0)).sum::<f32>())
                .sum::<f32>();
            sum.died += people
                .tales
                .iter()
                .filter(|t| t.step == step && matches!(t.what, What::Died { how, .. } if how != aimpire_core::people::How::Age))
                .count() as f32;
            sum.born += people.tales.iter().filter(|t| t.step == step && matches!(t.what, What::Born { .. })).count() as f32;
            for c in people.speech.calls.iter().filter(|c| c.step == step && day * LATE >= days * (LATE - 1)) {
                sum.calls += 1.0;
                sum.right += f32::from(c.right);
                sum.wrong += f32::from(c.wrong);
                sum.ears += f32::from(c.heard);
                sum.meant[c.doing] += f32::from(c.heard);
            }
        }
        sum.lives += people.bodies.len() as f32;
        (0..3).for_each(|n| sum.lacks[n] += people.bodies.iter().map(|b| b.wants[n]).sum::<f32>());
        sum.lack += people.bodies.iter().map(|b| b.wants.iter().sum::<f32>() / 3.0).sum::<f32>();
    }
    sum.good += people.speech.extra;
    sum.helped = people.speech.helped as f32;
    let tribes = [words(&people, 0), words(&people, 1)];
    sum.alive = (0..2).filter(|t| people.bodies.iter().any(|b| b.tribe == *t)).count() as f32;
    for (a, b) in tribes[0].iter().zip(&tribes[1]) {
        if let (Some(a), Some(b)) = (a, b) {
            sum.both += 1.0;
            sum.shared += f32::from(u8::from(a.0 == b.0));
        }
    }
    sum.agree = tribes.iter().flatten().flatten().filter(|w| w.2 > 1).map(|w| w.1).collect();
    for all in &tribes {
        let named: Vec<u16> = all.iter().flatten().map(|w| w.0).collect();
        sum.named += named.len() as f32;
        sum.sounds += named.iter().collect::<std::collections::BTreeSet<_>>().len() as f32;
    }
    if show {
        for (t, all) in tribes.iter().enumerate() {
            let line: Vec<String> = all.iter().map(|w| w.map_or("-".into(), |w| format!("{} {:.0}%", spell(w.0), w.1 * 100.0))).collect();
            println!("  land {seed} tribe {t}: {}", line.join(", "));
        }
    }
    sum
}

pub fn run(worlds: u64, days: u64) {
    println!("deaths are those of want, lack is the mean of three needs, together counts doings done side by side");
    for how in [How::Words, How::OneSound, How::Mute] {
        let cores = std::thread::available_parallelism().map_or(1, |n| n.get() as u64);
        let all: Vec<Sum> = std::thread::scope(|s| {
            let work = |c: u64| move || (c..worlds).step_by(cores as usize).map(|w| one(w + 1, days, how, how == How::Words && w < 1)).collect::<Vec<_>>();
            let hands: Vec<_> = (0..cores).map(|c| s.spawn(work(c))).collect();
            hands.into_iter().flat_map(|h| h.join().expect("a land crashed")).collect()
        });
        let add = |f: fn(&Sum) -> f32| all.iter().map(f).sum::<f32>();
        let (lives, ears) = (add(|s| s.lives), add(|s| s.ears).max(1.0));
        let meant = (0..DOINGS).map(|d| all.iter().map(|s| s.meant[d]).sum::<f32>()).fold(0.0, f32::max);
        let agree: Vec<f32> = all.iter().flat_map(|s| s.agree.clone()).collect();
        println!(
            "{how:?}: people {:.1}, tribes alive {:.0} of {}, deaths and births per 100 days lived {:.2} {:.2}, lack {:.3} (water {:.2}, food {:.2}, warmth {:.2}), doings a day {:.1} bringing {:.2} good, together {:.1}%",
            lives / days as f32 / worlds as f32,
            add(|s| s.alive),
            worlds * 2,
            add(|s| s.died) / lives * 100.0,
            add(|s| s.born) / lives * 100.0,
            add(|s| s.lack) / lives,
            add(|s| s.lacks[0]) / lives,
            add(|s| s.lacks[1]) / lives,
            add(|s| s.lacks[2]) / lives,
            add(|s| s.done) / lives,
            add(|s| s.good) / lives,
            add(|s| s.helped) / add(|s| s.done) * 100.0
        );
        // Land by land, so that a few lucky lands don't decide.
        let each: Vec<f32> = all.iter().map(|s| s.good / s.lives.max(1.0)).collect();
        let mean = each.iter().sum::<f32>() / each.len() as f32;
        let error = (each.iter().map(|g| (g - mean).powi(2)).sum::<f32>() / (each.len().max(2) - 1) as f32 / each.len() as f32).sqrt();
        println!("    good a day, land by land: {mean:.2} give or take {error:.2}");
        println!(
            "    last third: calls {:.0}, understood {:.0}%, misunderstood {:.0}%, best blind guess {:.0}%; tribe agrees {:.0}%; same word in both tribes {:.0} of {:.0}",
            add(|s| s.calls),
            add(|s| s.right) / ears * 100.0,
            add(|s| s.wrong) / ears * 100.0,
            meant / ears * 100.0,
            agree.iter().sum::<f32>() / agree.len().max(1) as f32 * 100.0,
            add(|s| s.shared),
            add(|s| s.both)
        );
        println!(
            "    a tribe has words for {:.1} doings, with {:.1} different sounds",
            add(|s| s.named) / worlds as f32 / 2.0,
            add(|s| s.sounds) / worlds as f32 / 2.0
        );
    }
}
