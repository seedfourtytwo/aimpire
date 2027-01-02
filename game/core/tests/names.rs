//! Names made of two known words: they say more than a new sound would, a people agrees on them, and the god can use them. Numbers in `names.txt`.

use aimpire_core::{people::names::Topic, save, weather::DAY_STEPS, Deed, World};

/// Thirty days with a god who rains and heals now and then.
fn live(seed: u64) -> World {
    let mut w = World::new(seed);
    for step in 1..=30 * DAY_STEPS {
        if step % DAY_STEPS == 5000 {
            let day = step / DAY_STEPS;
            let b = &w.people.bodies[(day * 7) as usize % w.people.bodies.len()];
            let (who, at) = (b.id, [(b.at[0] * 1000.0) as i32, 0, (b.at[1] * 1000.0) as i32]);
            w.act(if day % 2 == 0 { Deed::Rain { at } } else { Deed::Heal { who } });
        }
        w.pass();
    }
    w
}

fn lands(n: u64) -> Vec<World> {
    std::thread::scope(|s| {
        let all: Vec<_> = (0..n).map(|k| s.spawn(move || live(700 + k * 7919))).collect();
        all.into_iter().map(|a| a.join().expect("a land")).collect()
    })
}

#[test]
fn a_name_says_more_than_a_new_sound_and_a_people_agrees_on_it() {
    let all = lands(8);
    let sum = |n: usize| all.iter().flat_map(|w| &w.people.named.tally.first).map(|f| f[n]).sum::<f32>();
    let (heard, right, blind) = (sum(0), sum(1), sum(3));
    let you: Vec<(usize, usize)> = all
        .iter()
        .flat_map(|w| (0..w.people.tribes.len() as u8).filter_map(|t| w.people.name_of(t, Topic::You).map(|n| (n.1, n.2))))
        .filter(|n| n.1 > 3)
        .collect();
    println!("heard first {heard}, right {right}, blind {blind}; say the same name for the god: {you:?}");
    assert!(heard > 200.0 && right > blind * 1.25, "{right} of {heard} right, {blind} by chance");
    assert!(you.len() >= 12 && you.iter().filter(|n| n.0 * 4 >= n.1 * 3).count() * 4 >= you.len() * 3, "{you:?}");
}

#[test]
fn a_name_the_god_carves_is_read_and_all_this_is_saved() {
    let mut w = live(700);
    let (t, name) = (0..w.people.tribes.len() as u8)
        .filter_map(|t| {
            let n = w.people.name_of(t, Topic::You)?;
            Some((n.1, t, n.0))
        })
        .max()
        .map(|n| (n.1, n.2))
        .expect("a name for the god");
    let home = w.people.tribes[t as usize].home.map(|v| (v * 1000.0) as i32);
    for (n, sound) in name.into_iter().enumerate() {
        w.act(Deed::Word {
            x: home[0] + n as i32 * 2200,
            z: home[1],
            sound,
        });
    }
    (0..DAY_STEPS).for_each(|_| w.pass());
    let reads = &w.people.named.reads;
    let right = reads.iter().filter(|r| r.name == name && r.took == Some(Topic::You)).count();
    assert!(right > 1 && right * 3 >= reads.len() * 2, "{right} of {}", reads.len());
    let mut again = save::open(&save::save(&w)).expect("its own save opens");
    for w in [&mut w, &mut again] {
        (0..3000).for_each(|_| w.pass());
    }
    assert_eq!(w.digest(), again.digest());
}
