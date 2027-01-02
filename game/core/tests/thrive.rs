//! People live longer than a year, and a people that lives well can become many.

use aimpire_core::{
    people::{How, What},
    weather::DAY_STEPS,
    World,
};

#[test]
fn the_old_have_seen_more_than_a_year_and_a_people_can_grow_to_twenty() {
    // Several lands at once, because one alone may have a bad year.
    let lands: Vec<(Vec<i64>, usize, usize)> = std::thread::scope(|s| {
        let runs: Vec<_> = (0..4)
            .map(|n| {
                s.spawn(move || {
                    let mut w = World::new(600 + n * 7919);
                    let mut born: std::collections::BTreeMap<u32, i64> = w.people.bodies.iter().map(|b| (b.id, b.born)).collect();
                    let (mut ages, mut largest, mut most) = (vec![], 0, 0);
                    for _ in 0..150 {
                        let until = w.step + DAY_STEPS;
                        let seen = w.step;
                        while w.step < until {
                            w.pass();
                        }
                        born.extend(w.people.bodies.iter().map(|b| (b.id, b.born)));
                        for t in w.people.tales.iter().filter(|t| t.step >= seen) {
                            if let What::Died { who, how: How::Age, .. } = t.what {
                                ages.extend(born.get(&who).map(|b| (t.step as i64 - b) / DAY_STEPS as i64));
                            }
                        }
                        let size = |t: usize| w.people.bodies.iter().filter(|b| b.tribe as usize == t).count();
                        largest = largest.max((0..w.people.tribes.len()).map(size).max().unwrap_or(0));
                        most = most.max(w.people.bodies.len());
                    }
                    (ages, largest, most)
                })
            })
            .collect();
        runs.into_iter().map(|r| r.join().unwrap()).collect()
    });
    let mut ages: Vec<i64> = lands.iter().flat_map(|l| l.0.clone()).collect();
    ages.sort_unstable();
    println!("ages {ages:?}, largest and most {:?}", lands.iter().map(|l| (l.1, l.2)).collect::<Vec<_>>());
    assert!(ages.len() > 20 && ages[0] > 100 && ages[ages.len() / 2] > 115, "the old die too young: {ages:?}");
    assert!(lands.iter().filter(|l| l.1 >= 18).count() >= 2, "nobody thrives");
    assert!(lands.iter().any(|l| l.2 >= 36) && lands.iter().all(|l| l.2 <= 40), "the land holds too few or too many");
}
