//! A land outlives its peoples, and a people can forget what the god wanted.

use aimpire_core::{people::Gift, save, weather::DAY_STEPS, Deed, World};

fn days(w: &mut World, n: u64) {
    (0..n * DAY_STEPS).for_each(|_| {
        w.pass();
    });
}

#[test]
fn new_peoples_wake_on_an_empty_land_and_guess_at_what_the_old_ones_left() {
    let tried = |seed: u64| {
        let mut w = World::new(seed);
        days(&mut w, 25);
        let had = w.people.bodies.len();
        w.act(Deed::Wake);
        w.pass();
        assert!(w.people.bodies.len() <= had + 1, "nobody wakes while others live");
        w.people.bodies.iter_mut().for_each(|b| b.strength = 0.0);
        days(&mut w, 1);
        assert!(w.people.bodies.is_empty());
        let (left, before) = (w.people.tribes.iter().map(|t| t.legacy.len()).sum::<usize>(), w.people.tribes.len());
        w.act(Deed::Wake);
        w.pass();
        assert_eq!((w.people.tribes.len(), w.people.bodies.len()), (before + 2, 16));
        assert!(w
            .people
            .bodies
            .iter()
            .all(|b| b.tribe as usize >= before && b.days(w.step) >= 6 && b.trust == 0.0 && b.beliefs.is_empty()));
        assert!(!w.people.gifts.is_empty() && w.people.gifts.len() <= left);
        // Where a find came from is still known to the player, down to who made it.
        assert!(w.people.gifts.iter().all(|g| w.people.minds.line(g.work).len() > 1));
        days(&mut w, 8);
        let mut again = save::open(&save::save(&w)).expect("its own save opens");
        days(&mut w, 1);
        days(&mut again, 1);
        assert_eq!(w.digest(), again.digest());
        assert!(w.people.bodies.len() > 6);
        let uses = |g: &Gift| g.uses.len();
        (w.people.gifts.iter().filter(|g| g.of.is_some()).map(uses).sum::<usize>(), w.people.gifts.len())
    };
    let all: Vec<(usize, usize)> = std::thread::scope(|s| {
        let work: Vec<_> = (1..=6).map(|seed| s.spawn(move || tried(seed))).collect();
        work.into_iter().map(|w| w.join().expect("a land")).collect()
    });
    println!("uses tried of relics, and relics: {all:?}");
    assert!(all.iter().filter(|a| a.0 > 0).count() >= 2);
}

#[test]
fn a_people_forgets_what_the_god_wanted_of_a_doing_and_nothing_else() {
    let mut w = World::new(3);
    for step in 0..6 * DAY_STEPS {
        w.pass();
        if step % 200 == 0 {
            let who = w.people.bodies[(step / 200) as usize % w.people.bodies.len()].id;
            w.act(Deed::Praise { who, much: 1000 });
        }
    }
    let due = |w: &World, tribe: u8, doing: usize| -> f32 {
        let own = w.people.bodies.iter().filter(|b| b.tribe == tribe);
        own.filter_map(|b| w.people.minds.person(b.id)).map(|p| p.likes[doing].due.abs()).sum()
    };
    let most = (0..11).max_by(|a, b| due(&w, 0, *a).total_cmp(&due(&w, 0, *b))).expect("a doing");
    let (had, others): (f32, f32) = (due(&w, 0, most), (0..11).filter(|d| *d != most).map(|d| due(&w, 0, d)).sum::<f32>() + due(&w, 1, most));
    assert!(had > 0.3, "{had}");
    w.act(Deed::Forget { tribe: 0, doing: most as u8 });
    let now: f32 = (0..11).filter(|d| *d != most).map(|d| due(&w, 0, d)).sum::<f32>() + due(&w, 1, most);
    assert!(due(&w, 0, most) < 1e-6 && (now - others).abs() < 1e-3, "{now} {others}");
    assert!(w.people.bodies.iter().filter(|b| b.tribe == 0).all(|b| !b.beliefs.iter().any(|k| k.god && k.doing as usize == most)));
}
