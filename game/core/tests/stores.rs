//! Food that is put by: it can be found out, it spoils, it feeds the hungry, and nobody starves beside it.

use aimpire_core::{people::stores::PUTS, save, weather::DAY_STEPS, World};

fn days(w: &mut World, n: u64) {
    (0..n * DAY_STEPS).for_each(|_| {
        w.pass();
    });
}

#[test]
fn food_is_put_by_spoils_and_is_eaten_and_survives_a_save() {
    let mut w = World::new(3);
    days(&mut w, 12);
    let [put, eaten, bad, lost] = w.people.stores.tally;
    let left: f32 = w.people.stores.all.iter().map(|s| s.food).sum();
    println!("put by {put:.0}, eaten {eaten:.0}, gone bad {bad:.0}, left {left:.0}");
    assert!(put > 20.0 && eaten > 1.0 && bad > 1.0);
    // Nothing comes from nowhere.
    assert!((put - eaten - bad - lost - left).abs() < 0.01 * put);
    let mut again = save::open(&save::save(&w)).expect("its own save opens");
    days(&mut w, 1);
    days(&mut again, 1);
    assert_eq!(w.digest(), again.digest());
}

#[test]
fn it_is_never_what_the_hungry_do() {
    let mut w = World::new(5);
    let (mut all, mut hungry) = (0, 0);
    for _ in 0..8 * DAY_STEPS {
        let wants: Vec<(u32, f32)> = w.people.bodies.iter().map(|b| (b.id, b.wants[1])).collect();
        w.pass();
        for b in w.people.bodies.iter() {
            let Some(l) = b.last.as_ref().filter(|l| l.0.step + 1 == w.step && l.0.doing == PUTS) else {
                continue;
            };
            all += 1;
            let was = wants.iter().find(|x| x.0 == b.id).map_or(0.0, |x| x.1);
            hungry += usize::from(was > 0.8 && !l.0.why.whim && !l.0.why.called);
        }
    }
    println!("{all} times, {hungry} of them by somebody starving who did not just play");
    assert!(all > 20 && hungry * 20 <= all);
}
