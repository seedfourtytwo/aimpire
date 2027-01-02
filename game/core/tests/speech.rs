//! Do sounds come to mean something, do two peoples end up with different words, and does a carved word reach anybody?
//! `lab speech 24 30` shows whether words also help.

use aimpire_core::{
    beasts::{Wild, MOMENT},
    deed::Deed,
    land::Land,
    minds::tongue::{spell, SOUNDS},
    part::{Part, Shared},
    people::{speech::How, People},
    save,
    weather::{Dials, DAY_STEPS},
    World,
};

/// People, animals and weather without stones, which is much faster. `each` sees every turn.
fn live(seed: u64, how: How, days: u64, mut each: impl FnMut(u64, &mut People, &mut Land)) -> People {
    let mut land = Land::new(seed, Dials::default());
    let mut people = People::new(seed, &land);
    people.speech.how = how;
    for step in (0..days * DAY_STEPS).step_by(people.every() as usize) {
        if step % DAY_STEPS == 0 {
            land.pass_day();
        }
        if step.is_multiple_of(MOMENT) {
            Wild.turn(&mut Shared { step, land: &mut land });
        }
        people.turn(&mut Shared { step, land: &mut land });
        each(step, &mut people, &mut land);
    }
    people
}

/// Of a hundred ears that heard a call after the first ten days, how many took it to mean what the caller meant.
fn understood(how: How) -> f32 {
    let one = |seed| {
        let (mut ears, mut right) = (0.0f32, 0.0f32);
        live(seed, how, 16, |step, people, _| {
            for c in people.speech.calls.iter().filter(|c| c.step == step && step > 10 * DAY_STEPS) {
                ears += f32::from(c.heard);
                right += f32::from(c.right);
            }
        });
        [ears, right]
    };
    let all: Vec<[f32; 2]> = std::thread::scope(|s| {
        let hands: Vec<_> = (1..=4).map(|seed| s.spawn(move || one(seed))).collect();
        hands.into_iter().map(|h| h.join().expect("a land crashed")).collect()
    });
    100.0 * all.iter().map(|a| a[1]).sum::<f32>() / all.iter().map(|a| a[0]).sum::<f32>()
}

#[test]
fn sounds_come_to_mean_something() {
    let (words, one_sound) = (understood(How::Words), understood(How::OneSound));
    println!("understood {words:.0} of 100, and {one_sound:.0} when every call sounds the same");
    assert!(words > 75.0 && words > one_sound + 20.0);
}

/// Neighbours who met now and then take over a word: on 1 of 12 lands both said the same for water. So this counts twelve lands together.
#[test]
fn two_peoples_have_words_of_their_own() {
    let one = |seed| {
        let people = live(seed, How::Words, 12, |_, _, _| {});
        let words = |tribe: u8| -> Vec<u16> {
            let own = people.bodies.iter().filter(|b| b.tribe == tribe);
            own.flat_map(|b| (0..aimpire_core::craft::doings::DOINGS).filter_map(|d| Some(b.tongue.word_for(d)?.0))).collect()
        };
        let (a, b) = (words(0), words(1));
        assert!(a.len() > 10 && b.len() > 10, "they hardly have words: {} and {}", a.len(), b.len());
        [a.iter().filter(|w| b.contains(w)).count(), a.len()]
    };
    let all: Vec<[usize; 2]> = std::thread::scope(|s| {
        let hands: Vec<_> = (1..=12).map(|seed| s.spawn(move || one(seed))).collect();
        hands.into_iter().map(|h| h.join().expect("a land crashed")).collect()
    });
    println!("{all:?}");
    let [same, of] = [0, 1].map(|k| all.iter().map(|a| a[k]).sum::<usize>());
    assert!(same * 10 < of, "{same} of {of} words are the same");
}

/// The god carves the tribe's own word beside its home. Those who read it do more of what it says than the same people do without it.
#[test]
fn a_carved_word_is_read_and_followed() {
    let share = |seed: u64, carve: bool| {
        let (mut all, mut did, mut meant) = (0.0f32, 0.0f32, None);
        live(seed, How::Words, 22, |step, people, land| {
            if step == 14 * DAY_STEPS {
                // The word for the thing most of them can say, other than drinking.
                let known = |d: usize| {
                    people
                        .bodies
                        .iter()
                        .filter(|b| b.tribe == 0)
                        .filter_map(|b| b.tongue.word_for(d))
                        .map(|w| (w.1 * 100.0) as u32)
                        .sum::<u32>()
                };
                let doing = (3..7).max_by_key(|d| known(*d)).expect("four to choose from");
                let word = people
                    .bodies
                    .iter()
                    .filter(|b| b.tribe == 0)
                    .filter_map(|b| b.tongue.word_for(doing))
                    .max_by(|a, b| a.1.total_cmp(&b.1));
                meant = word.map(|_| doing);
                if let (Some((sound, _)), true) = (word, carve) {
                    let [x, z] = people.tribes[0].home.map(|v| (v * 1000.0) as i32);
                    people.deed(&Deed::Word { x, z, sound }, &mut Shared { step, land });
                    assert_eq!(people.speech.carvings.len(), 1);
                }
            }
            if let Some(doing) = meant {
                for (t, _) in people.bodies.iter().filter(|b| b.tribe == 0).filter_map(|b| b.last.as_ref()).filter(|l| l.0.step == step) {
                    all += 1.0;
                    did += f32::from(u8::from(t.doing == doing));
                }
            }
        });
        did / all.max(1.0)
    };
    let pairs: Vec<[f32; 2]> = std::thread::scope(|s| {
        let hands: Vec<_> = (1..=24).map(|seed| s.spawn(move || [share(seed, false), share(seed, true)])).collect();
        hands.into_iter().map(|h| h.join().expect("a land crashed")).collect()
    });
    let mean = |n: usize| pairs.iter().map(|p| p[n]).sum::<f32>() / pairs.len() as f32;
    println!(
        "what the carved word says is {:.0}% of what they do without it, {:.0}% with it: {pairs:.2?}",
        mean(0) * 100.0,
        mean(1) * 100.0
    );
    // With twelve lands luck alone could hide it. `lab carved 48 22` says how strong it is, and `speech.txt` keeps the numbers.
    let more = pairs.iter().filter(|p| p[1] > p[0]).count();
    // Only the direction: on 48 lands the word brings 2.2 points more, give or take 0.9, and more of it on two lands of three.
    assert!(mean(1) > mean(0) && more * 2 > pairs.len(), "more of it on {more} of {} lands", pairs.len());
}

#[test]
fn words_survive_a_save_and_bad_carvings_do_no_harm() {
    let mut w = World::new(4);
    for s in 0..3600u64 {
        if s % 600 == 0 {
            w.act(Deed::Word {
                x: s as i32,
                z: -500,
                sound: (s % 3600) as u16,
            });
        }
        w.pass();
    }
    assert_eq!(w.people.speech.carvings.len(), 1, "a new word nearby takes the place of the old one");
    w.act(Deed::Word { x: i32::MAX, z: 0, sound: 3 });
    w.act(Deed::Word { x: 0, z: 9000, sound: SOUNDS });
    assert_eq!(w.people.speech.carvings.len(), 1);
    let mut again = save::open(&save::save(&w)).expect("its own save opens");
    for _ in 0..1200 {
        w.pass();
        again.pass();
    }
    assert_eq!(w.digest(), again.digest());
    assert_eq!((spell(0), spell(SOUNDS - 1)), ("baba".into(), "wuwu".into()));
}
