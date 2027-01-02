//! The sun goes dark: seldom, only for a god many feel strongly about, and each people makes its own of it.

use aimpire_core::{
    people::{omens::Cause, Act, What},
    save,
    weather::DAY_STEPS,
    Deed, World,
};

/// A land after some days, at noon, where everybody feels this about the god.
fn land(seed: u64, trust: f32) -> World {
    let mut w = World::new(seed);
    while w.step < 9 * DAY_STEPS || w.land.light() < 0.9 {
        w.pass();
    }
    // As if they had all been born here, long ago.
    w.people.bodies.iter_mut().for_each(|b| (b.trust, b.parent) = (trust, b.parent.or(Some(0))));
    w
}

fn said(w: &World) -> Vec<(u8, Cause, bool)> {
    let tales = w.people.tales.iter();
    tales
        .filter_map(|t| if let What::Omen { cause, good, .. } = t.what { Some((t.tribe, cause, good)) } else { None })
        .collect()
}

#[test]
fn a_god_nobody_cares_about_cannot_and_nobody_can_twice() {
    let mut w = land(1, 0.0);
    w.act(Deed::Darken);
    assert!(w.people.omen.since.is_none());
    let mut w = land(1, -0.8);
    w.act(Deed::Darken);
    w.pass();
    let first = w.people.omen.since;
    assert!(first.is_some());
    (0..1200).for_each(|_| w.pass());
    w.act(Deed::Darken);
    w.pass();
    assert_eq!(w.people.omen.since, first);
}

#[test]
fn all_stand_and_look_and_then_each_people_says_what_it_was_and_a_save_goes_on_the_same() {
    let mut w = land(2, 0.8);
    w.act(Deed::Darken);
    (0..12).for_each(|_| w.pass());
    let at: Vec<(u32, [f32; 2])> = w.people.bodies.iter().filter(|b| !b.swims).map(|b| (b.id, b.at)).collect();
    (0..300).for_each(|_| w.pass());
    let still = at.iter().filter(|(id, at)| w.people.body(*id).is_some_and(|b| b.at == *at)).count();
    assert!(still * 10 >= at.len() * 8, "{still} of {}", at.len());
    let mut again = save::open(&save::save(&w)).expect("its own save opens");
    [&mut w, &mut again].into_iter().for_each(|w| {
        (0..600).for_each(|_| {
            w.pass();
        })
    });
    assert_eq!(w.digest(), again.digest());
    assert_eq!(said(&w).len(), w.people.tribes.len());
    // It is the biggest thing a god does, so they will tell of it.
    let of = |id: u32| w.people.truths.iter().any(|t| t.id == id && t.act == Act::Darkened);
    let tell = w.people.bodies.iter().filter(|b| b.stories.iter().any(|s| of(s.of))).count();
    assert!(tell * 2 > w.people.bodies.len(), "only {tell} tell of it");
}

#[test]
fn nobody_can_say_beforehand_what_they_make_of_it_but_love_and_fear_show() {
    let tell = |trust: f32| -> Vec<(u8, Cause, bool)> {
        std::thread::scope(|s| {
            let all: Vec<_> = (1..=12)
                .map(|seed| {
                    s.spawn(move || {
                        let mut w = land(seed, trust);
                        w.act(Deed::Darken);
                        (0..700).for_each(|_| {
                            w.pass();
                        });
                        said(&w)
                    })
                })
                .collect();
            all.into_iter().flat_map(|a| a.join().expect("a land")).collect()
        })
    };
    let (loved, feared) = (tell(0.7), tell(-0.7));
    let good = |all: &[(u8, Cause, bool)]| all.iter().filter(|a| a.2).count();
    println!("loved {loved:?}\nfeared {feared:?}");
    assert!(good(&loved) * 3 > loved.len() * 2 && good(&feared) * 3 < feared.len());
    let mut kinds: Vec<String> = loved.iter().chain(&feared).map(|a| format!("{:?}", a.1)).collect();
    kinds.sort();
    kinds.dedup();
    assert!(kinds.len() >= 4, "{kinds:?}");
}
