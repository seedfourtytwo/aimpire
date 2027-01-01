//! What minds must do. They are tested in a small stand-in world, see `workshop`.

mod workshop;

use aimpire_core::{
    digest::Digest,
    minds::{person::Source, Habits, Minds, Tried, Work},
};
use std::sync::atomic::{AtomicU64, Ordering};
use workshop::{grid::Grid, Tribe};

fn print(minds: &Minds<Grid>) -> u64 {
    let mut d = Digest::new();
    minds.digest(&mut d);
    d.end()
}

/// The best things of many tribes after 9,000 tries each: one row per tribe, one number per doing. Uses every processor.
fn tribes(count: u64, blind: bool, alone: bool) -> Vec<[f32; 7]> {
    let next = AtomicU64::new(0);
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get());
    let mut rows: Vec<(u64, [f32; 7])> = std::thread::scope(|s| {
        let work = || {
            let mut rows = vec![];
            loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= count {
                    return rows;
                }
                let mut tribe = Tribe::new(2001 + i, Habits { blind, ..Habits::default() });
                tribe.alone = alone;
                (0..9000).for_each(|_| {
                    tribe.pass();
                });
                rows.push((i, tribe.best()));
            }
        };
        let hands: Vec<_> = (0..workers).map(|_| s.spawn(work)).collect();
        hands.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    rows.sort_by_key(|r| r.0);
    rows.into_iter().map(|r| r.1).collect()
}

fn mean(rows: &[[f32; 7]]) -> f32 {
    rows.iter().flatten().sum::<f32>() / rows.len() as f32
}

/// The standing test that brains are worth having. The JavaScript version scored 21.9 against 14.4 on 24 tribes.
#[test]
fn brains_invent_better_than_blind_luck() {
    let (brains, blind, alone) = (tribes(24, false, false), tribes(24, true, false), tribes(24, false, true));
    for (name, rows) in [("brains", &brains), ("blind", &blind), ("never copy", &alone)] {
        let each: Vec<String> = (0..7).map(|d| format!("{:.2}", rows.iter().map(|r| r[d]).sum::<f32>() / rows.len() as f32)).collect();
        let spread = (rows.iter().map(|r| (r.iter().sum::<f32>() - mean(rows)).powi(2)).sum::<f32>() / 23.0 / 24.0).sqrt();
        println!("{name:10} {:.2} give or take {spread:.2} | {}", mean(rows), each.join(" "));
    }
    assert!(mean(&brains) > mean(&blind) * 1.2, "brains {} blind {}", mean(&brains), mean(&blind));
    assert!(mean(&brains) > mean(&alone) * 1.5, "with copying {} without {}", mean(&brains), mean(&alone));
}

#[test]
fn the_same_seed_gives_the_same_minds_and_a_save_goes_on_exactly() {
    let (mut a, mut b) = (Tribe::new(5, Habits::default()), Tribe::new(5, Habits::default()));
    for _ in 0..1200 {
        assert_eq!(a.pass(), b.pass());
    }
    assert_eq!(print(&a.minds), print(&b.minds));
    let bytes = postcard::to_stdvec(&b.minds).unwrap();
    println!("eight people take {} KB", bytes.len() / 1024);
    b.minds = postcard::from_bytes(&bytes).unwrap();
    for _ in 0..1200 {
        assert_eq!(a.pass(), b.pass());
    }
    assert_eq!(print(&a.minds), print(&b.minds));
    let mut c = Tribe::new(6, Habits::default());
    (0..2400).for_each(|_| {
        c.pass();
    });
    assert_ne!(print(&a.minds), print(&c.minds), "another seed must give other minds");
}

/// Early praise for one doing must still show long after it stopped, and the note must say where the liking came from.
#[test]
fn praise_leaves_a_mark_that_can_be_traced() {
    let climb = 5;
    let share = |praised: bool| {
        let (mut late, mut by_god, mut by_person) = (0, false, false);
        for seed in 1..=6 {
            let mut tribe = Tribe::new(seed, Habits::default());
            for step in 0..9000 {
                let Some(tried) = tribe.pass() else { continue };
                if praised && step < 3000 && tried.doing == climb {
                    tribe.minds.praise(tried.step, tried.who, 0.6);
                }
                if step >= 7000 && tried.doing == climb {
                    late += 1;
                    by_god |= tried.liking_from == Some(Source::God);
                    by_person |= matches!(tried.liking_from, Some(Source::Person(_)));
                }
            }
        }
        (late as f32 / 12000.0, by_god, by_person)
    };
    let (without, god, _) = share(false);
    let (with, _, passed_on) = share(true);
    println!("climbing at the end: {without:.2} without praise, {with:.2} with");
    assert!(!god && passed_on, "the young should have it from their elders");
    assert!(with > without * 2.0, "{with} against {without}");
}

/// A thing that does no good is soon forgotten, unless the god praised it: then they go on from it. Scolding ends that.
#[test]
fn they_go_on_from_what_was_praised() {
    let mut tribe = Tribe::new(5, Habits::default());
    let useless = (0..2000).find_map(|_| tribe.pass().filter(|t| t.changed && t.gave.iter().sum::<f32>() <= 0.0)).unwrap();
    assert!(!tribe.minds.works.contains_key(&useless.work));
    tribe.minds.praise(useless.step, useless.who, 1.0);
    assert!(tribe.minds.works.contains_key(&useless.work));
    let grew = (0..400).filter_map(|_| tribe.pass()).filter(|t| t.from == Some(useless.work)).count();
    println!("a praised thing that does no good was changed further {grew} times");
    assert!(grew > 0);

    // Praise for what somebody does all day is seldom heard, so not every praise makes them treasure a thing.
    let treasured = |tribe: &Tribe, last: &Tried| tribe.minds.person(last.who).unwrap().treasure[last.doing].as_ref().is_some_and(|k| k.work == last.work);
    let last = (0..20).find_map(|_| {
        let last = (0..2000).find_map(|_| tribe.pass().filter(|t| t.changed)).unwrap();
        tribe.minds.praise(last.step, last.who, 1.0);
        treasured(&tribe, &last).then_some(last)
    });
    let last = last.expect("one praise in twenty should be heard");
    tribe.minds.praise(last.step, last.who, -1.0);
    assert!(!treasured(&tribe, &last));
}

/// What the god shows them they first make just as it is, even if nobody they know ever did. Without that, a carving taught almost nobody.
#[test]
fn they_make_what_a_carving_shows() {
    // The best way to do each thing in one tribe, shown to everybody in another.
    let (mut old, mut new) = (Tribe::new(5, Habits::default()), Tribe::new(6, Habits::default()));
    (0..9000).for_each(|_| {
        old.pass();
    });
    let doing = 3;
    let (known, thing) = old
        .minds
        .people
        .iter()
        .filter_map(|p| p.known[doing].first())
        .map(|k| (k.clone(), old.minds.works[&k.work].clone()))
        .max_by(|a, b| a.0.worth().total_cmp(&b.0.worth()))
        .unwrap();
    // A number nobody in the new tribe uses.
    let known = aimpire_core::minds::Known { work: 1_000_000, ..known };
    new.minds.works.insert(known.work, Work { from: None, ..thing });
    new.minds.carved = vec![known.work];
    let all: Vec<u32> = new.minds.people.iter().map(|p| p.id).collect();
    for who in &all {
        new.minds.shown(*who, doing, &known, true);
    }
    (0..600).for_each(|_| {
        new.pass();
    });
    let can = new.minds.people.iter().filter(|p| all.contains(&p.id) && p.known[doing].iter().any(|k| k.work == known.work)).count();
    println!("{can} of {} do it as the carving shows", all.len());
    assert!(can * 2 > all.len());
}

#[test]
fn scolding_puts_them_off() {
    let mut tribe = Tribe::new(8, Habits::default());
    let count = |tribe: &mut Tribe, scold: bool| {
        let mut swings = 0;
        for _ in 0..2000 {
            let Some(tried) = tribe.pass() else { continue };
            if tried.doing == 3 {
                swings += 1;
                if scold {
                    tribe.minds.praise(tried.step, tried.who, -0.6);
                }
            }
        }
        swings
    };
    count(&mut tribe, false);
    let before = count(&mut tribe, false);
    count(&mut tribe, true);
    let after = count(&mut tribe, false);
    println!("swings in 2000 tries: {before} before, {after} after being scolded for it");
    assert!(after < before);
}

/// Every kept work can be followed back to something made from nothing, also after deaths.
#[test]
fn every_work_knows_what_it_grew_from() {
    let mut tribe = Tribe::new(3, Habits::default());
    (0..6000).for_each(|_| {
        tribe.pass();
    });
    let works = &tribe.minds.works;
    let mut longest = 0;
    for start in tribe.minds.people.iter().flat_map(|p| p.known.iter().flatten()) {
        let (mut next, mut steps) = (Some(start.work), 0);
        while let Some(number) = next {
            next = works[&number].from;
            steps += 1;
        }
        longest = longest.max(steps);
    }
    println!("{} works kept, the longest line has {longest} steps", works.len());
    assert!(longest > 5);
}
