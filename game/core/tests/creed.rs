//! Customs take root in a spot where they seem to work, and the god can feed them or break them. Numbers in `creed.txt`.

use aimpire_core::{
    people::{Goal, What},
    save,
    weather::DAY_STEPS,
    Deed, World,
};

const LANDS: u64 = 6;

/// Peoples that hold to something and peoples in all, left alone, after rain and after lightning; heaps; and how many blamed the god.
type Seen = ((usize, usize), (usize, usize), (usize, usize), usize, usize);

fn mm(at: [f32; 2]) -> [i32; 3] {
    [(at[0] * 1000.0) as i32, 0, (at[1] * 1000.0) as i32]
}

/// How many living peoples hold to something, and how many live.
fn count(w: &World) -> (usize, usize) {
    let lives = |t: &usize| w.people.bodies.iter().filter(|b| b.tribe as usize == *t).count() >= 4;
    let own: Vec<usize> = (0..w.people.tribes.len()).filter(lives).collect();
    (own.iter().filter(|t| w.people.tribes[**t].creed.is_some()).count(), own.len())
}

/// Lets a land pass for so many days. Once a day at most, a god who `answers` sends rain on a ring that asks for it.
fn pass(w: &mut World, days: u64, answers: bool) {
    let mut last = 0;
    for _ in 0..days * DAY_STEPS {
        let begs = |b: &&aimpire_core::people::Body| matches!(b.goal, Goal::Rite { led: true, lack: 0, until, .. } if until < w.step + 240);
        if let Some(at) = w.people.bodies.iter().find(begs).map(|b| b.at).filter(|_| answers && w.step > last + DAY_STEPS) {
            last = w.step;
            w.act(Deed::Rain { at: mm(at) });
        }
        w.pass();
    }
}

fn all<T: Send>(one: impl Fn(u64) -> T + Sync) -> Vec<T> {
    std::thread::scope(|s| {
        let hands: Vec<_> = (0..LANDS)
            .map(|n| (n + 400) * 7919 + 1)
            .map(|seed| (seed, &one))
            .map(|(seed, one)| s.spawn(move || one(seed)))
            .collect();
        hands.into_iter().map(|h| h.join().expect("a land")).collect()
    })
}

#[test]
fn an_answering_god_makes_customs_last_and_lightning_ends_them() {
    let lands = all(|seed| {
        let (mut alone, mut fed) = (World::new(seed), World::new(seed));
        pass(&mut alone, 32, false);
        pass(&mut fed, 32, true);
        let before = count(&fed);
        let heaps = fed.people.cairns.len();
        // Three strokes at each spot while they are near enough to notice, a day apart.
        for _ in 0..4 {
            let spots: Vec<[f32; 2]> = (0..fed.people.tribes.len())
                .filter_map(|t| {
                    let root = fed.people.tribes[t].creed.as_ref()?.root;
                    fed.people.bodies.iter().filter_map(|b| b.creed.as_ref()).find(|c| c.root == root).map(|c| c.at)
                })
                .collect();
            spots.into_iter().for_each(|at| fed.act(Deed::Bolt { at: mm(at) }));
            pass(&mut fed, 1, false);
        }
        let blamed = fed.people.tales.iter().filter(|t| matches!(t.what, What::Lapsed { god: true, .. })).count();
        (count(&alone), before, count(&fed), heaps, blamed)
    });
    println!("alone, fed, struck, heaps, blamed: {lands:?}");
    let sum = |of: fn(&Seen) -> usize| lands.iter().map(of).sum::<usize>();
    assert!(sum(|l| l.1 .0) >= sum(|l| l.0 .0) + 4, "a god who answers is held to");
    assert!(sum(|l| l.0 .0) * 2 < sum(|l| l.0 .1), "most peoples left alone have nothing of the kind so early");
    assert!(sum(|l| l.2 .0) * 2 <= sum(|l| l.1 .0), "and it is the god's to lose");
    assert!(sum(|l| l.3) > 0 && sum(|l| l.4) > 0);
}

#[test]
fn a_saved_land_goes_on_the_same() {
    let mut w = World::new(400 * 7919 + 1);
    pass(&mut w, 25, true);
    assert!(w.people.bodies.iter().any(|b| b.creed.is_some()), "somebody holds to a spot");
    let mut again = save::open(&save::save(&w)).expect("its own save opens");
    pass(&mut w, 2, false);
    pass(&mut again, 2, false);
    assert_eq!(w.digest(), again.digest());
}
