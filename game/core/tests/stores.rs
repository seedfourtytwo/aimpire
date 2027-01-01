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

#[test]
fn what_they_build_on_praise_is_judged_when_it_is_eaten_from() {
    let mut w = World::new(3);
    days(&mut w, 12);
    let store = w.people.stores.all[0].clone();
    let person = w.people.minds.people.iter_mut().find(|p| p.treasure[PUTS].is_none()).expect("somebody nobody praised");
    let praised = aimpire_core::minds::person::Known {
        work: 9_999_999,
        gave: [0.0; 3],
        shown_by: None,
    };
    person.treasure[PUTS] = Some(praised);
    let who = person.id;
    let eaten = |w: &mut World, work: u32, good: f32| w.people.minds.proved(w.step, who, PUTS, (work, who, Some(9_999_999)), &store.thing, [0.0, good, 0.0], 1.0);
    eaten(&mut w, 10_000_000, 2.0);
    let now = w.people.minds.people.iter().find(|p| p.id == who).and_then(|p| p.treasure[PUTS].clone());
    assert_eq!(now.expect("they still hold on to it").work, 10_000_000, "the better one should have taken its place");
    assert!(
        w.people.minds.works.contains_key(&10_000_000),
        "what they hold on to must be on record, or they fail when they build on it"
    );
}
