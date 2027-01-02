//! Do names made of two known words help, and does a people settle on an order? Apart from the land: a people with words for its doings,
//! things they have met in their own lives, and nothing but naming and guessing.

use aimpire_core::{
    chance::Chance,
    craft::doings::DOINGS,
    minds::{
        coin::{Habit, Notion, Words},
        tongue::{Sound, Tongue},
    },
};

fn known(t: &Tongue) -> Words<'_> {
    static NONE: Tongue = Tongue { words: vec![] };
    Words {
        does: t,
        senses: &NONE,
        doings: DOINGS,
    }
}

struct One {
    tongue: Tongue,
    habit: Habit,
    notions: Vec<Notion>,
}

/// One people of `many`, `things` to name again and again. `alike` is how much of what they know of a thing they lived through together.
fn live(seed: u64, many: usize, things: usize, alike: f32, rounds: usize) -> ([f32; 4], f32, f32) {
    let mut luck = Chance::new(seed, "coin", 0);
    let words: Vec<Sound> = (0..DOINGS).map(|d| (d * 97 + 13) as Sound).collect();
    let mut folk: Vec<One> = (0..many)
        .map(|_| {
            let mut tongue = Tongue::default();
            (0..DOINGS).for_each(|d| tongue.link(words[d], d, DOINGS, 0.9));
            One {
                tongue,
                habit: Habit::default(),
                notions: vec![],
            }
        })
        .collect();
    // [right from the parts, guesses, right with the habit of somebody blank, by chance]
    let (mut early, mut late) = ([0.0f32; 2], [0.0f32; 2]);
    let mut blank = [0.0f32; 2];
    for round in 0..rounds {
        // New things each round: what they will be met with, one doing more than another.
        let of: Vec<Vec<usize>> = (0..things).map(|_| (0..3).map(|_| luck.below(DOINGS)).collect()).collect();
        for one in &mut folk {
            one.notions = vec![Notion::default(); things];
        }
        for m in 0..8 {
            for (t, goes) in of.iter().enumerate() {
                let shared = goes[[0, 0, 0, 1, 1, 2][luck.below(6)]];
                for one in &mut folk {
                    let own = if luck.unit() < alike { shared } else { luck.below(DOINGS) };
                    one.notions[t].meet(&[own], DOINGS, 1.0 / (m + 1) as f32);
                }
            }
        }
        for t in 0..things {
            let by = luck.below(many);
            let name = {
                let s = &folk[by];
                let all: Vec<&Notion> = s.notions.iter().collect();
                s.habit.coin(t, &all, known(&s.tongue), &[], &mut luck)
            };
            let Some(name) = name else { continue };
            for (_, one) in folk.iter_mut().enumerate().filter(|(j, _)| *j != by) {
                let all: Vec<&Notion> = one.notions.iter().collect();
                let right = |h: &Habit| f32::from(u8::from(h.guess(name, known(&one.tongue), &all).is_some_and(|g| g.0 == t)));
                let own = right(&one.habit);
                let to = if round < rounds / 10 { &mut early } else { &mut late };
                *to = [to[0] + own, to[1] + 1.0];
                if round >= rounds / 10 {
                    blank = [blank[0] + right(&Habit { first: 0.5 }), blank[1] + 1.0];
                }
                // Half of them see what was meant.
                if luck.unit() < 0.5 {
                    one.habit.learn(name, known(&one.tongue), t, &all);
                }
            }
        }
    }
    let first = folk.iter().map(|o| o.habit.first).sum::<f32>() / many as f32;
    let agree = folk.iter().filter(|o| (o.habit.first > 0.5) == (first > 0.5)).count() as f32 / many as f32;
    ([early[0] / early[1], late[0] / late[1], blank[0] / blank[1], 1.0 / things as f32], first, agree)
}

pub fn run() {
    println!("things  lived alike   guessed: early  late  (late, order ignored)  a new sound   peoples where the first word says more   agree");
    for things in [4, 8, 12] {
        for alike in [1.0, 0.7, 0.4] {
            let all: Vec<_> = (0..40).map(|s| live(s, 12, things, alike, 60)).collect();
            let mean = |k: usize| all.iter().map(|a| a.0[k]).sum::<f32>() / all.len() as f32 * 100.0;
            let firsts = all.iter().filter(|a| a.1 > 0.5).count();
            let agree = all.iter().map(|a| a.2).sum::<f32>() / all.len() as f32 * 100.0;
            println!(
                "{things:5} {alike:10.1} {:18.0}% {:5.0}% {:13.0}% {:16.0}% {firsts:18} of 40 {agree:30.0}%",
                mean(0),
                mean(1),
                mean(2),
                mean(3)
            );
        }
    }
}
