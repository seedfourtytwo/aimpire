//! Speech, for the page: who calls what, what the sounds have come to mean, and what the god carved.

use crate::with;
use aimpire_core::{craft::doings::DOINGS, deed::Deed, people::speech::Heard, World, STEPS_PER_SECOND};

/// The calls of the last four seconds, oldest first, five numbers each: who, the sound, how many heard it, how many of them took it to
/// mean what the caller meant, and how many took it for something else. `words.js` spells a sound.
#[no_mangle]
pub extern "C" fn calls(which: u32) -> usize {
    with(|d| {
        let recent = |w: &World| {
            let now = w.people.speech.calls.iter().filter(|c| c.step + 4 * STEPS_PER_SECOND > w.step);
            now.flat_map(|c| [c.who as f32, f32::from(c.sound), f32::from(c.heard), f32::from(c.right), f32::from(c.wrong)])
                .collect::<Vec<_>>()
        };
        let all = d.world(which).map_or(vec![], recent);
        d.fill(all)
    })
}

/// The words of a tribe, four numbers for each doing somebody has a word for: the doing, the sound most of them use for it, how many use it,
/// and how many use another one.
#[no_mangle]
pub extern "C" fn words(which: u32, tribe: u32) -> usize {
    with(|d| {
        let row = |w: &World, doing: usize| {
            let own = w.people.bodies.iter().filter(|b| u32::from(b.tribe) == tribe);
            let all: Vec<u16> = own.filter_map(|b| Some(b.tongue.word_for(doing)?.0)).collect();
            let count = |s: u16| all.iter().filter(|o| **o == s).count();
            let most = all.iter().copied().max_by_key(|s| (count(*s), *s))?;
            Some([doing as f32, f32::from(most), count(most) as f32, (all.len() - count(most)) as f32])
        };
        let all: Vec<f32> = d.world(which).map_or(vec![], |w| (0..DOINGS).filter_map(|doing| row(w, doing)).flatten().collect());
        d.fill(all)
    })
}

/// What one person makes of the sound in their mind, or nothing: the sound, who called it (one more, 0 for a carving), what they take it
/// to mean (-1 if they have no idea) and how sure they are, 0 to 1.
#[no_mangle]
pub extern "C" fn hears(which: u32, who: u32) -> usize {
    with(|d| {
        let all = d.world(which).and_then(|w| {
            let b = w.people.body(who)?;
            let Heard { from, sound, .. } = b.heard.as_ref()?;
            let (doing, sure) = b.tongue.understand(*sound).map_or((-1.0, 0.0), |(d, s)| (d as f32, s));
            Some([f32::from(*sound), from.map_or(0.0, |p| p as f32 + 1.0), doing, sure])
        });
        d.fill(all.into_iter().flatten())
    })
}

/// The words the god carved, three numbers each: x and z in metres, and the sound.
#[no_mangle]
pub extern "C" fn carved_words(which: u32) -> usize {
    with(|d| {
        let all: Vec<f32> = d
            .world(which)
            .map_or(vec![], |w| w.people.speech.carvings.iter().flat_map(|c| [c.at[0], c.at[1], f32::from(c.sound)]).collect());
        d.fill(all)
    })
}

/// Who read a carved word in the last six seconds, oldest first, four numbers each: who, the sound, what they took it to mean (-1 if they had
/// no idea), and 1 if they are off to do it.
#[no_mangle]
pub extern "C" fn readings(which: u32) -> usize {
    with(|d| {
        let recent = |w: &World| {
            let now = w.people.speech.readings.iter().filter(|r| r.step + 6 * STEPS_PER_SECOND > w.step);
            now.flat_map(|r| [r.who as f32, f32::from(r.sound), r.took.map_or(-1.0, |t| t as f32), f32::from(u8::from(r.went))])
                .collect::<Vec<_>>()
        };
        let all = d.world(which).map_or(vec![], recent);
        d.fill(all)
    })
}

/// Carve a sound into the land at x and z in metres.
#[no_mangle]
pub extern "C" fn carve_word(x: f32, z: f32, sound: u32) {
    with(|d| {
        if let (Some(w), Ok(sound)) = (&mut d.played, u16::try_from(sound)) {
            w.act(Deed::Word {
                x: (x * 1000.0).round() as i32,
                z: (z * 1000.0).round() as i32,
                sound,
            });
        }
    });
}
