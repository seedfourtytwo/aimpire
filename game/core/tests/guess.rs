//! People learn to read their god from nothing but what it does. Numbers in `guess.txt`.

use aimpire_core::{
    chance::Chance,
    people::{
        guess::{ASKS, HARM, WATER},
        Goal, What,
    },
    save,
    weather::DAY_STEPS,
    Deed, World,
};

const LANDS: u64 = 8;
const DAYS: u64 = 24;
const REST: u64 = DAY_STEPS / 2;

fn mm(at: [f32; 2]) -> [i32; 3] {
    [(at[0] * 1000.0) as i32, 0, (at[1] * 1000.0) as i32]
}

/// Rain, plants and praise, by number, for somebody.
fn does(w: &mut World, what: u8, n: usize) {
    let (who, at) = (w.people.bodies[n].id, mm(w.people.bodies[n].at));
    w.act([Deed::Rain { at }, Deed::Grow { at }, Deed::Praise { who, much: 400 }][what as usize].clone());
}

/// The same answer to the same thing: what a ring asks for, and praise for a new best thing. Gives back what it did and when.
fn steady(w: &mut World) -> Vec<(u64, u8)> {
    let (mut last, mut all) = ([0; 3], vec![]);
    for step in 1..=DAYS * DAY_STEPS {
        if step % 60 == 0 {
            let asks = w.people.bodies.iter().enumerate().find_map(|(n, b)| match b.goal {
                Goal::Rite { led: true, lack, until, .. } if lack < 2 && until < step + 240 => Some((lack, n)),
                _ => None,
            });
            let made = w.people.tales.iter().rev().take_while(|t| t.step + 120 > step).find_map(|t| match t.what {
                What::Better { who, .. } => Some((2, w.people.bodies.iter().position(|b| b.id == who)?)),
                _ => None,
            });
            if let Some((what, n)) = asks.into_iter().chain(made).find(|d| step > last[d.0 as usize] + REST) {
                last[what as usize] = step;
                all.push((step, what));
                does(w, what, n);
            }
        }
        w.pass();
    }
    all
}

/// The very same acts, each at a time drawn by lot and to anybody.
fn fickle(w: &mut World, seed: u64, acts: &[(u64, u8)]) {
    let mut luck = Chance::new(seed, "fickle god", 0);
    let mut plan: Vec<(u64, u8)> = acts.iter().map(|a| ((luck.unit() * (DAYS * DAY_STEPS) as f32) as u64, a.1)).collect();
    plan.sort_unstable();
    let mut next = plan.into_iter().peekable();
    for step in 1..=DAYS * DAY_STEPS {
        while let Some((_, what)) = next.next_if(|p| p.0 <= step) {
            let n = luck.below(w.people.bodies.len());
            does(w, what, n);
        }
        w.pass();
    }
}

fn all<T: Send>(one: impl Fn(u64) -> T + Sync) -> Vec<T> {
    std::thread::scope(|s| {
        let hands: Vec<_> = (0..LANDS).map(|n| ((n + 700) * 7919 + 1, &one)).map(|(seed, one)| s.spawn(move || one(seed))).collect();
        hands.into_iter().map(|h| h.join().expect("a land")).collect()
    })
}

/// Acts named beforehand, what always naming the commonest would have hit, peoples that count on rain after asking, and trust on average.
fn read(w: &World) -> [f32; 4] {
    let sum = |of: fn(&aimpire_core::people::Tribe) -> u32| w.people.tribes.iter().map(of).sum::<u32>() as f32;
    let counts = |t: &aimpire_core::people::Tribe| u32::from(t.watch.reckons.iter().any(|r| r.cue as usize == ASKS && r.kind as usize == WATER));
    let trust = w.people.bodies.iter().map(|b| b.trust).sum::<f32>() / w.people.bodies.len() as f32;
    [sum(|t| t.watch.right), sum(|t| t.watch.common), sum(counts), trust]
}

#[test]
fn a_god_of_habits_is_read_and_a_fickle_one_is_not() {
    let lands = all(|seed| {
        let (mut a, mut b) = (World::new(seed), World::new(seed));
        let acts = steady(&mut a);
        fickle(&mut b, seed, &acts);
        // What they worked out is kept.
        let mut again = save::open(&save::save(&a)).expect("its own save opens");
        (0..600).for_each(|_| {
            a.pass();
            again.pass();
        });
        assert_eq!(a.digest(), again.digest(), "the saved land went another way");
        (read(&a), read(&b))
    });
    let sum = |of: &dyn Fn(&([f32; 4], [f32; 4])) -> f32| lands.iter().map(of).sum::<f32>();
    let steady = [0, 1, 2, 3].map(|n| sum(&|l| l.0[n]));
    let fickle = [0, 1, 2, 3].map(|n| sum(&|l| l.1[n]));
    println!("named, commonest, count on rain, trust: steady {steady:?}, fickle {fickle:?}");
    assert!(steady[0] > steady[1] * 1.15, "their guesses are no better than always naming the commonest");
    assert!(fickle[0] < fickle[1] * 1.15, "they read a god that has no habits");
    assert!(steady[2] >= 4.0 && fickle[2] <= 1.0, "what they count on does not come from what the god does");
    assert!(steady[3] > fickle[3] + 0.1 * LANDS as f32, "a god nobody can make out is trusted as much");
}

#[test]
fn whoever_is_scolded_for_asking_hardly_asks_any_more() {
    let lands = all(|seed| {
        let rings = |scolds: bool| {
            let mut w = World::new(seed);
            let (mut last, mut rings) = (0, 0);
            for step in 1..=DAYS * DAY_STEPS {
                let begun = w
                    .people
                    .bodies
                    .iter()
                    .find(|b| matches!(b.goal, Goal::Rite { led: true, began, .. } if began + 120 == step))
                    .map(|b| b.id);
                rings += u32::from(begun.is_some() && step > DAYS * DAY_STEPS / 2);
                if let Some(who) = begun.filter(|_| scolds && step > last + REST) {
                    last = step;
                    w.act(Deed::Praise { who, much: -400 });
                }
                w.pass();
            }
            let fear = w.people.tribes.iter().any(|t| t.watch.reckons.iter().any(|r| r.kind as usize == HARM));
            (rings, u32::from(fear))
        };
        (rings(true), rings(false))
    });
    let sum = |of: fn(&((u32, u32), (u32, u32))) -> u32| lands.iter().map(of).sum::<u32>();
    let (scolded, alone, fear) = (sum(|l| l.0 .0), sum(|l| l.1 .0), sum(|l| l.0 .1));
    println!("rings in the second half: {scolded} when scolded, {alone} when left alone; {fear} lands fear it");
    assert!(scolded * 3 < alone * 2, "scolding them for asking changed little");
}

#[test]
fn a_land_nobody_touches_is_the_same_without_it() {
    let (mut a, mut b) = (World::new(77), World::new(77));
    b.people.reads = false;
    for _ in 0..12 * DAY_STEPS {
        a.pass();
        b.pass();
    }
    let all = |w: &World| w.people.bodies.iter().map(|b| (b.id, b.at, b.wants, b.trust)).collect::<Vec<_>>();
    assert!(all(&a) == all(&b), "expecting nothing of a god nobody saw changed their lives");
}
