//! The dark sun, for the page.

use crate::with;
use aimpire_core::people::omens;

/// What a people took it to be about, as one number: a doing of theirs, or 16 and up for another people.
pub fn cause(of: omens::Cause) -> u32 {
    match of {
        omens::Cause::Ours(doing) => doing.into(),
        omens::Cause::Them(people) => 16 + u32::from(people),
    }
}

/// Six numbers: the share of people who were born here and have strong feelings about the god, the share it takes, the days until it can be done again, and how dark the
/// sun is right now, from 0 to 1, 1 if it could be done this moment, and 1 if it was earned.
#[no_mangle]
pub extern "C" fn omen(which: u32) -> usize {
    with(|d| {
        let all = d.world(which).map_or(vec![], |w| {
            let (strong, left) = w.people.awe(w.step);
            let gone = w.people.omen.since.map_or(f32::MAX, |s| (w.step - s) as f32 / omens::DARK as f32);
            // A quick dusk, a while of dark, and a slow dawn.
            let dark = (gone * 8.0).min((1.0 - gone) * 4.0).clamp(0.0, 1.0);
            vec![
                strong,
                omens::ENOUGH,
                left,
                dark,
                f32::from(u8::from(w.people.can_darken(w.step, &w.land))),
                f32::from(u8::from(w.people.omen.earned && !w.people.bodies.is_empty())),
            ]
        });
        d.fill(all)
    })
}

/// 1 while everybody stands and looks up.
#[no_mangle]
pub extern "C" fn gazing(which: u32) -> u32 {
    with(|d| d.world(which).is_some_and(|w| w.people.gazes(w.step)).into())
}
