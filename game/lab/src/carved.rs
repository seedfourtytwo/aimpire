//! How much a carved word moves a tribe. Each land lives twice, with and without the word, and the same doing is counted in both.
//! The tribe's own word for what most of them can say, other than drinking, is carved beside its home after two weeks.

use aimpire_core::{
    beasts::{Wild, MOMENT},
    deed::Deed,
    land::Land,
    part::{Part, Shared},
    people::{Body, People},
    weather::{Dials, DAY_STEPS},
};

/// The day it is carved.
const DAY: u64 = 14;

#[derive(Default)]
struct Life {
    all: f32,
    did: f32,
    good: f32,
    deaths: f32,
    /// Times it was read, by somebody who knew what it says, who took it as the god meant, and who went.
    read: [f32; 4],
}

fn own(people: &People) -> impl Iterator<Item = &Body> {
    people.bodies.iter().filter(|b| b.tribe == 0)
}

fn live(seed: u64, days: u64, carve: bool, trust: Option<f32>) -> Life {
    let mut land = Land::new(seed, Dials::default());
    let mut people = People::new(seed, &land);
    let (mut life, mut meant, mut alive) = (Life::default(), None, 0);
    for step in (0..days * DAY_STEPS).step_by(people.every() as usize) {
        if step % DAY_STEPS == 0 {
            land.pass_day();
        }
        if step.is_multiple_of(MOMENT) {
            Wild.turn(&mut Shared { step, land: &mut land });
        }
        if let Some(trust) = trust {
            people.bodies.iter_mut().for_each(|b| b.trust = trust);
        }
        people.turn(&mut Shared { step, land: &mut land });
        if step == DAY * DAY_STEPS {
            let known = |d: usize| own(&people).filter_map(|b| b.tongue.word_for(d)).map(|w| (w.1 * 100.0) as u32).sum::<u32>();
            let doing = (3..7).max_by_key(|d| known(*d)).expect("four to choose from");
            let word = own(&people).filter_map(|b| b.tongue.word_for(doing)).max_by(|a, b| a.1.total_cmp(&b.1));
            meant = word.map(|_| doing);
            alive = own(&people).count();
            if let (Some((sound, _)), true) = (word, carve) {
                let [x, z] = people.tribes[0].home.map(|v| (v * 1000.0) as i32);
                people.deed(&Deed::Word { x, z, sound }, &mut Shared { step, land: &mut land });
            }
        }
        let Some(doing) = meant else { continue };
        for (t, _) in own(&people).filter_map(|b| b.last.as_ref()).filter(|l| l.0.step == step) {
            life.all += 1.0;
            life.did += f32::from(u8::from(t.doing == doing));
            life.good += t.gave.iter().sum::<f32>();
        }
        let ours = |who: u32| own(&people).any(|b| b.id == who);
        for r in people.speech.readings.iter().filter(|r| r.step == step && ours(r.who)) {
            let is = [true, r.took.is_some(), r.took == Some(doing), r.went];
            is.iter().zip(&mut life.read).for_each(|(yes, n)| *n += f32::from(u8::from(*yes)));
        }
    }
    life.deaths = alive as f32 - own(&people).count() as f32;
    life
}

fn mean(all: &[f32]) -> (f32, f32) {
    let n = all.len() as f32;
    let m = all.iter().sum::<f32>() / n;
    (m, (all.iter().map(|v| (v - m).powi(2)).sum::<f32>() / (n - 1.0).max(1.0) / n).sqrt())
}

/// `trust` holds everybody's trust in the god where it is, from -1 to 1.
pub fn run(worlds: u64, days: u64, trust: Option<f32>) {
    let next = std::sync::atomic::AtomicU64::new(1);
    let work = || {
        let mut mine = vec![];
        loop {
            let seed = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            if seed > worlds {
                return mine;
            }
            mine.push([live(seed, days, false, trust), live(seed, days, true, trust)]);
        }
    };
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    let pairs: Vec<[Life; 2]> = std::thread::scope(|s| {
        let hands: Vec<_> = (0..cores).map(|_| s.spawn(work)).collect();
        hands.into_iter().flat_map(|h| h.join().expect("a land crashed")).collect()
    });
    let lived = (days - DAY) as f32;
    let share = |l: &Life| 100.0 * l.did / l.all.max(1.0);
    let of = |f: &dyn Fn(&[Life; 2]) -> f32| mean(&pairs.iter().map(f).collect::<Vec<_>>());
    let say = |what: &str, (m, e): (f32, f32)| println!("{what}: {m:.2} give or take {e:.2}");
    say("share of what they do that the word names, without it", of(&|p| share(&p[0])));
    say("    with it", of(&|p| share(&p[1])));
    say("    more with it", of(&|p| share(&p[1]) - share(&p[0])));
    println!("    more of it on {} of {} lands", pairs.iter().filter(|p| share(&p[1]) > share(&p[0])).count(), pairs.len());
    say("good a day for the tribe without it", of(&|p| p[0].good / lived));
    say("    more with it", of(&|p| (p[1].good - p[0].good) / lived));
    say("people lost, more with it", of(&|p| p[1].deaths - p[0].deaths));
    let read = |n: usize| of(&|p| p[1].read[n] / lived).0;
    println!(
        "a day it is read {:.1} times, {:.1} by somebody it means something to, {:.1} as meant; {:.1} go and do it; they do {:.1} things",
        read(0),
        read(1),
        read(2),
        read(3),
        of(&|p| p[1].all / lived).0
    );
}
