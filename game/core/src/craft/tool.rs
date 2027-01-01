//! Working on one thing with another. Whatever somebody has can serve, whatever it was made for: all that counts is whether it ends in something
//! narrow and harder than what it is set to. So one invention can make others possible that hands alone never reach.

use super::thing::{spot, Thing, N, S};
use crate::chance::Chance;

/// Hands, nails and teeth get through stuff up to this hard.
pub const HANDS: f32 = 1.0;
/// An edge bites into what is at most this share as hard as itself.
const BITES: f32 = 0.8;
/// An end wider than this many cells is blunt.
const NARROW: usize = 2;
/// What is heavier than this cannot be guided, in kilograms.
const HEAVY: f32 = 9.0;

/// How hard the stuff may be that this thing can cut. Nothing if it ends blunt, is too heavy to guide, or would come apart in the hand.
pub fn edge(tool: &Thing) -> Option<f32> {
    if tool.cells() == 0 || tool.weight() > HEAVY {
        return None;
    }
    let left = tool.held(tool.handle(), 0.8, false);
    let tip = (0..S).rev().find(|x| (0..S).any(|y| tool.full(spot(*x, y))))?;
    let end: Vec<f32> = (0..S).filter_map(|y| left.at(spot(tip, y))).map(|k| k.hard).collect();
    let hard = end.iter().copied().fold(f32::MAX, f32::min) * BITES;
    (!end.is_empty() && end.len() <= NARROW && hard > HANDS).then_some(hard)
}

/// Cut something out of it, or off it. Only what the edge bites into goes. False if nothing did.
pub fn shape(o: &mut Thing, tool: &Thing, luck: &mut Chance) -> bool {
    let Some(edge) = edge(tool) else { return false };
    let full: Vec<usize> = (0..N).filter(|i| o.full(*i)).collect();
    if full.is_empty() {
        return false;
    }
    let at = full[luck.below(full.len())];
    let (x, y) = (at % S, at / S);
    let gone: Vec<usize> = match luck.below(3) {
        // Hollow it out from above: a pit some cells wide and deep.
        0 => {
            let (wide, deep) = (1 + luck.below(4), 1 + luck.below(4));
            let top = |q: usize| (0..S).rev().find(|y| o.full(spot(q, *y)));
            (x..(x + wide).min(S))
                .flat_map(|q| top(q).into_iter().flat_map(move |t| (t.saturating_sub(deep - 1)..=t).map(move |y| spot(q, y))))
                .collect()
        }
        // Cut off all that lies beyond a line.
        1 => {
            let side = luck.below(4);
            let beyond = |i: &usize| match side {
                0 => i % S > x,
                1 => i % S < x,
                2 => i / S > y,
                _ => i / S < y,
            };
            full.iter().copied().filter(beyond).collect()
        }
        // A notch.
        _ => vec![at],
    };
    let cut: Vec<usize> = gone.into_iter().filter(|i| o.at(*i).is_some_and(|k| k.hard <= edge)).collect();
    if cut.is_empty() || cut.len() == full.len() {
        return false;
    }
    let mut pieces: Vec<u8> = cut.iter().map(|i| o.piece[*i]).collect();
    pieces.sort_unstable();
    pieces.dedup();
    cut.iter().for_each(|i| o.set(*i, 0, 0));
    pieces.into_iter().for_each(|p| super::change::split(o, p));
    o.fall();
    o.tidy();
    true
}
