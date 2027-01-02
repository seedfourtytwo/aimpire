//! Peoples on good terms work side by side and take on each other's words. Others don't.

use aimpire_core::{people::What, save, weather::DAY_STEPS, World};

/// Two months on one land. Returns for how many doings two peoples of different origin say the same, for how many both have a word, and how many words
/// were told of as taken on from others.
fn live(seed: u64, mingles: bool) -> (usize, usize, usize) {
    let mut w = World::new(seed * 7919 + 1);
    w.people.mingles = mingles;
    (0..50 * DAY_STEPS).for_each(|_| w.pass());
    let many = w.people.tribes.len() as u8;
    // Peoples that parted from each other share their words from before.
    let pairs = (0..many).flat_map(|a| (0..a).map(move |b| (a, b))).filter(|(a, b)| w.people.root(*a) != w.people.root(*b));
    let (same, both) = pairs.map(|(a, b)| w.people.alike(a, b)).fold((0, 0), |sum, x| (sum.0 + x.0, sum.1 + x.1));
    let told = w.people.tales.iter().filter(|t| matches!(t.what, What::Loan { .. })).count();
    println!(
        "land {seed}, mingles {mingles}: {same} of {both} the same, {told} told, worked side by side {}",
        w.people.between.beside
    );
    if seed == 500 {
        let mut again = save::open(&save::save(&w)).expect("its own save opens");
        (0..DAY_STEPS).for_each(|_| {
            w.pass();
            again.pass();
        });
        assert_eq!(w.digest(), again.digest());
    }
    (same, both, told)
}

#[test]
fn words_go_from_people_to_people_only_where_they_mingle() {
    let run = |mingles: bool, lands: u64| {
        let all: Vec<_> = std::thread::scope(|s| {
            let hands: Vec<_> = (500..500 + lands).map(|seed| s.spawn(move || live(seed, mingles))).collect();
            hands.into_iter().map(|h| h.join().expect("a land")).collect()
        });
        all.iter().fold((0, 0, 0), |sum, a| (sum.0 + a.0, sum.1 + a.1, sum.2 + a.2))
    };
    let (alone, met) = (run(false, 4), run(true, 12));
    println!("apart {alone:?}, met {met:?}");
    assert!(alone.0 == 0 && alone.2 == 0, "whoever never meets shares no word");
    assert!(met.0 > 2 && met.2 > 2, "some take on words of others: {met:?}");
    assert!(met.0 * 2 < met.1, "but most words stay their own: {met:?}");
}
