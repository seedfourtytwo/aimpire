//! People find out whose word is worth following. Some peoples come to listen to one of them, others don't.

use aimpire_core::{people::What, save, weather::DAY_STEPS, Deed, World};

/// Sixty days on one land: how many peoples lasted, and how many of them came to listen to somebody.
fn live(seed: u64) -> (usize, usize, World) {
    let mut w = World::new(seed * 7919 + 1);
    (0..60 * DAY_STEPS).for_each(|_| w.pass());
    let heard = |t: usize| w.people.tales.iter().any(|x| x.tribe as usize == t && matches!(x.what, What::Voice { .. }));
    let there: Vec<usize> = (0..w.people.tribes.len()).filter(|t| w.people.bodies.iter().filter(|b| b.tribe as usize == *t).count() >= 5).collect();
    (there.len(), there.iter().filter(|t| heard(**t)).count(), w)
}

/// The same praise for the same person in a world where nobody goes by anybody, and in this one: how much the others' liking for the doing moves.
fn reaches(w: &World) -> Option<(f32, f32)> {
    let (who, doing) = {
        let heeded = |id: u32| w.people.bodies.iter().map(|o| o.heeds(id)).sum::<f32>();
        let all = w.people.bodies.iter().filter_map(|b| Some((b.id, heeded(b.id), b.last.as_ref()?.0.doing)));
        all.max_by(|a, b| a.1.total_cmp(&b.1)).map(|a| (a.0, a.2))?
    };
    let moved = |deaf: bool| {
        let mut w = save::open(&save::save(w)).expect("its own save opens");
        if deaf {
            w.people.bodies.iter_mut().for_each(|b| b.heed.clear());
        }
        let likes = |w: &World| w.people.minds.people.iter().filter(|p| p.id != who).map(|p| p.likes[doing].much).sum::<f32>();
        let before = likes(&w);
        // Dealings with strangers are praised in another way.
        w.people.bodies.iter_mut().for_each(|b| b.dealt = None);
        w.act(Deed::Praise { who, much: 1000 });
        w.pass();
        likes(&w) - before
    };
    Some((moved(true), moved(false)))
}

#[test]
fn some_peoples_come_to_listen_to_one_and_praise_reaches_through_them() {
    let all: Vec<_> = std::thread::scope(|s| {
        let hands: Vec<_> = (700..712).map(|seed| s.spawn(move || live(seed))).collect();
        hands.into_iter().map(|h| h.join().expect("a land")).collect()
    });
    let (many, heard) = all.iter().fold((0, 0), |sum, a| (sum.0 + a.0, sum.1 + a.1));
    println!("{heard} of {many} peoples came to listen to one of them");
    assert!(heard >= 2 && heard < many, "some do and some don't");

    let (mut deaf, mut through) = (0.0, 0.0);
    for (_, _, w) in &all {
        if let Some((a, b)) = reaches(w) {
            (deaf, through) = (deaf + a, through + b);
        }
    }
    println!("praise moved the others by {deaf:.3} where nobody heeds anybody, and by {through:.3}");
    assert!(through > deaf * 1.2 && through > 0.0);

    let mut w = save::open(&save::save(&all[0].2)).expect("its own save opens");
    let mut again = save::open(&save::save(&w)).expect("its own save opens");
    (0..DAY_STEPS + 60).for_each(|_| {
        w.pass();
        again.pass();
    });
    assert_eq!(w.digest(), again.digest());
}
