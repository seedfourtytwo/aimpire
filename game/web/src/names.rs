//! Names made of two words, for the page: what each people calls you, its neighbours and its places, and what the parts mean.

use crate::with;
use aimpire_core::{
    craft::doings::DOINGS,
    minds::coin::Name,
    people::{names::Topic, senses::SENSES, People},
    World, STEPS_PER_SECOND,
};

/// What a name is for, as one number: its kind, and eight for each people or gift.
pub fn number(topic: Topic) -> u32 {
    match topic {
        Topic::You => 0,
        Topic::People(t) => 1 + 8 * u32::from(t),
        Topic::Spot(..) => 2,
        Topic::Gift(work) => 3 + 8 * work,
        Topic::Star => 4,
        Topic::Sea => 5,
    }
}

/// What most of a people take a sound to mean: a doing, or a sense after all doings. -1 if nobody knows any more.
fn part(p: &People, tribe: u8, sound: u16) -> f32 {
    let own = || p.bodies.iter().filter(|b| b.tribe == tribe);
    let many = |m: usize| own().filter(|b| b.words().understand(sound) == Some(m)).count();
    let best = (0..DOINGS + SENSES).max_by_key(|m| (many(*m), usize::MAX - m)).filter(|m| many(*m) > 0);
    best.map_or(-1.0, |m| m as f32)
}

/// What a people has names for, nine numbers each: what it is, the two sounds, what each of them means to them, how many say it so, how many
/// have any name for it, and where it is: x and z in metres, or both 0.
#[no_mangle]
pub extern "C" fn names(which: u32, tribe: u32) -> usize {
    with(|d| {
        let rows = |w: &World| {
            let (p, t) = (&w.people, tribe as u8);
            let topics: std::collections::BTreeSet<Topic> = p.bodies.iter().filter(|b| b.tribe == t).flat_map(|b| b.naming.known.iter().map(|k| k.topic)).collect();
            let row = |topic: Topic| {
                let (name, say, any): (Name, usize, usize) = p.name_of(t, topic)?;
                let spot = |(step, who)| p.bodies.iter().filter_map(|b| b.creed.as_ref()).find(|c| c.root == (step, who)).map(|c| c.at);
                let at = match topic {
                    Topic::Spot(step, who) => spot((step, who))?,
                    Topic::Gift(work) => p.gifts.iter().find(|g| g.work == work)?.at,
                    _ => [0.0; 2],
                };
                let parts = name.map(|s| part(p, t, s));
                Some([number(topic) as f32, f32::from(name[0]), f32::from(name[1]), parts[0], parts[1], say as f32, any as f32, at[0], at[1]])
            };
            topics.into_iter().filter_map(row).flatten().collect::<Vec<_>>()
        };
        let all = d.world(which).map_or(vec![], rows);
        d.fill(all)
    })
}

/// The words of a people for what they sense, four numbers each: the sense, the sound most use, how many use it, how many use another.
#[no_mangle]
pub extern "C" fn sense_words(which: u32, tribe: u32) -> usize {
    with(|d| {
        let rows = |w: &World| {
            let all = w.people.sense_words(tribe as u8).into_iter().enumerate();
            all.filter_map(|(s, w)| w.map(|w| [s as f32, f32::from(w.0), w.1 as f32, (w.2 - w.1) as f32]))
                .flatten()
                .collect::<Vec<_>>()
        };
        let all = d.world(which).map_or(vec![], rows);
        d.fill(all)
    })
}

/// The names shouted in the last four seconds, six numbers each: who, the two sounds, how many heard it, understood it, and took it for something else.
#[no_mangle]
pub extern "C" fn shouts(which: u32) -> usize {
    with(|d| {
        let rows = |w: &World| {
            let now = w.people.named.shouts.iter().filter(|s| s.step + 4 * STEPS_PER_SECOND > w.step);
            now.flat_map(|s| [s.who as f32, f32::from(s.name[0]), f32::from(s.name[1]), f32::from(s.heard), f32::from(s.right), f32::from(s.wrong)])
                .collect::<Vec<_>>()
        };
        let all = d.world(which).map_or(vec![], rows);
        d.fill(all)
    })
}

/// Who read two carved words side by side in the last six seconds, five numbers each: who, the two sounds, what they took it for (as in
/// `names`, or -1), and 1 if they go there.
#[no_mangle]
pub extern "C" fn pairs_read(which: u32) -> usize {
    with(|d| {
        let rows = |w: &World| {
            let now = w.people.named.reads.iter().filter(|r| r.step + 6 * STEPS_PER_SECOND > w.step);
            now.flat_map(|r| {
                let took = r.took.map_or(-1.0, |t| number(t) as f32);
                [r.who as f32, f32::from(r.name[0]), f32::from(r.name[1]), took, f32::from(u8::from(r.went))]
            })
            .collect::<Vec<_>>()
        };
        let all = d.world(which).map_or(vec![], rows);
        d.fill(all)
    })
}
