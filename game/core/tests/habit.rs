//! Praise makes a habit, but it must not starve a people: whoever goes hungry doing something turns to something else. Numbers in `habit.txt`.

use aimpire_core::{weather::DAY_STEPS, Deed, World};

const CLIMB: usize = 5;

/// A year on one land where the god praises climbing for food four times a day in each people: what the hungry and the others did, as
/// (climbed, all) for each.
fn live(seed: u64) -> [(u32, u32); 2] {
    let mut w = World::new(900 + seed * 7919);
    let mut did = [(0, 0); 2];
    for step in 0..125 * DAY_STEPS {
        if step % (DAY_STEPS / 4) == 0 {
            for t in 0..w.people.tribes.len() {
                let own = w.people.bodies.iter().filter(|b| b.tribe as usize == t);
                let climbs = own.filter_map(|b| b.last.as_ref().filter(|l| l.0.doing == CLIMB).map(|l| (b.id, l.0.gave[1])));
                if let Some((who, _)) = climbs.max_by(|a, b| a.1.total_cmp(&b.1)) {
                    w.act(Deed::Praise { who, much: 1000 });
                }
            }
        }
        let now = w.step;
        w.pass();
        for b in &w.people.bodies {
            if let Some(last) = b.last.as_ref().filter(|l| l.0.step == now) {
                let sum = &mut did[usize::from(b.wants[1] <= 0.8)];
                *sum = (sum.0 + u32::from(last.0.doing == CLIMB), sum.1 + 1);
            }
        }
    }
    did
}

/// Sixteen lands, as six gave 0.37 against 0.46 once by luck: on a land where little else feeds anybody, the hungry climb too.
#[test]
fn a_praised_habit_gives_way_to_hunger() {
    let all: Vec<_> = std::thread::scope(|s| {
        let work = |c: u64| (c..16).step_by(4).map(live).collect::<Vec<_>>();
        let hands: Vec<_> = (0..4).map(|c| s.spawn(move || work(c))).collect();
        hands.into_iter().flat_map(|h| h.join().expect("lands")).collect()
    });
    let share = |n: usize| {
        let (on, of) = all.iter().fold((0, 0), |sum, a| (sum.0 + a[n].0, sum.1 + a[n].1));
        on as f32 / of.max(1) as f32
    };
    let (hungry, fed) = (share(0), share(1));
    println!("the hungry climb {hungry:.2} of their time, the others {fed:.2}");
    assert!(fed > 0.25, "praise still makes a habit");
    assert!(hungry < fed * 0.75, "and hunger loosens it");
}
