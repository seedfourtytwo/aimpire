//! The ways hands, fire and water can change a thing. One is picked by chance; whether it was a good idea shows when they use it.

use super::{
    thing::{near, spot, Thing, KINDS, N, S},
    Kind, Place,
};
use crate::{
    chance::Chance,
    knock::{bend, strike},
    matter::{
        hands::{fire_heat, heat, mix, pound, soak, Fire},
        Block, Lump,
    },
};

/// Newtons that two arms and a body's weight can lean with.
const STRENGTH: f64 = 600.0;

fn pick<T: Copy>(from: &[T], luck: &mut Chance) -> T {
    from[luck.below(from.len())]
}

type Way = fn(&mut Thing, &[usize], Option<&Thing>, &Place, &mut Chance);

/// Each way, and how often hands try it. To add one, write a function and add a line at the end.
const WAYS: [(u32, Way); 12] = [
    (40, put_on),
    (10, |o, full, _, _, luck| {
        // Knock a piece off.
        let piece = o.piece[pick(full, luck)];
        full.iter().filter(|i| o.piece[**i] == piece).copied().collect::<Vec<_>>().into_iter().for_each(|i| o.set(i, 0, 0));
    }),
    (10, |o, full, _, _, luck| {
        // Break a cell out, if it is soft enough for hands. For the rest see `tool.rs`.
        let i = pick(full, luck);
        if o.at(i).is_none_or(|k| k.hard > super::tool::HANDS) {
            return;
        }
        let piece = o.piece[i];
        o.set(i, 0, 0);
        split(o, piece);
    }),
    (10, |o, full, other, place, luck| match other {
        Some(other) => join(o, other, luck),
        None => put_on(o, full, None, place, luck),
    }),
    (10, |o, full, _, _, _| move_cells(o, full, |x, y| (y, S - 1 - x))),
    (10, |o, full, _, _, _| move_cells(o, full, |x, y| (S - 1 - x, y))),
    (12, in_fire),
    (8, work_in),
    (3, |o, full, _, place, luck| {
        let cells = piece_of(o, pick(full, luck));
        treat(o, &cells, place, 0, |t| (soak(t, 0.3, &place.ways), None));
    }),
    (3, |o, full, _, place, _| treat(o, full, place, 0, |t| (heat(t, Fire::SUN, &place.ways).0, None))),
    (6, struck),
    (2, bent),
];

/// Change it in one way. A thing of too many stuffs is more than hands can manage, and stays as it was.
pub fn change(o: &mut Thing, other: Option<&Thing>, place: &Place, luck: &mut Chance) {
    let was = o.clone();
    any_way(o, other, place, luck);
    o.fall();
    o.tidy();
    if o.kinds.len() > KINDS {
        *o = was;
    }
}

fn any_way(o: &mut Thing, other: Option<&Thing>, place: &Place, luck: &mut Chance) {
    let full: Vec<usize> = (0..N).filter(|i| o.full(*i)).collect();
    if full.is_empty() {
        return put_on(o, &full, other, place, luck);
    }
    let mut left = luck.below(WAYS.iter().map(|w| w.0 as usize).sum());
    for (often, way) in WAYS {
        if left < often as usize {
            return way(o, &full, other, place, luck);
        }
        left -= often as usize;
    }
}

fn piece_of(o: &Thing, i: usize) -> Vec<usize> {
    (0..N).filter(|j| o.full(*j) && o.piece[*j] == o.piece[i]).collect()
}

fn move_cells(o: &mut Thing, full: &[usize], to: fn(usize, usize) -> (usize, usize)) {
    let was: Vec<(usize, u8, u8)> = full.iter().map(|i| (*i, o.stuff[*i], o.piece[*i])).collect();
    full.iter().for_each(|i| o.set(*i, 0, 0));
    for (i, stuff, piece) in was {
        let (x, y) = to(i % S, i / S);
        o.set(spot(x, y), stuff, piece);
    }
}

/// Do something to the stuff of these cells. What shrinks to less than half leaves gaps; what burns away is gone.
/// `also` is where the stuff that was added came from.
fn treat(o: &mut Thing, cells: &[usize], place: &Place, also: u32, what: impl Fn(&Lump) -> (Lump, Option<Lump>)) {
    let mut pieces: Vec<(u8, u8)> = cells.iter().map(|i| (o.stuff[*i], o.piece[*i])).collect();
    pieces.sort_unstable();
    pieces.dedup();
    let mut done: Vec<(u8, Kind, f32)> = vec![];
    for (stuff, piece) in pieces {
        let own: Vec<usize> = cells.iter().filter(|i| o.stuff[**i] == stuff && o.piece[**i] == piece).copied().collect();
        if !done.iter().any(|d| d.0 == stuff) {
            let was = o.kinds[stuff as usize - 1].clone();
            let (left, ran) = what(&was.lump);
            let (mut kind, litres) = was.became(&ran.unwrap_or(left), &place.ways);
            if kind.look != was.look {
                kind.from |= also;
            }
            done.push((stuff, kind, litres));
        }
        let (_, kind, litres) = done.iter().find(|d| d.0 == stuff).expect("just added");
        let keep = (own.len() as f32 * (litres * 2.0).min(1.0)).round() as usize;
        let number = o.number(kind);
        for (n, i) in own.iter().enumerate() {
            if n < keep {
                o.stuff[*i] = number;
            } else {
                o.set(*i, 0, 0);
            }
        }
        if keep < own.len() {
            split(o, piece);
        }
    }
}

/// Hold it in the fire, stoked with whatever burns here, open or covered over. How hot that gets follows from the fuel.
/// Where no fire burns there is nothing to hold it in.
fn in_fire(o: &mut Thing, full: &[usize], other: Option<&Thing>, place: &Place, luck: &mut Chance) {
    if !place.fire {
        return;
    }
    let own = other.map_or(&[][..], |t| &t.kinds);
    let fuels: Vec<&Kind> = place.around.iter().chain(own).filter(|k| k.burns > 0.12).collect();
    if fuels.is_empty() {
        return;
    }
    let fire = Fire::new(fire_heat(&pick(&fuels, luck).lump, 0.0, 0.0, &place.ways), 5.0);
    let fire = if luck.unit() < 0.5 { fire.shut() } else { fire };
    treat(o, full, place, 0, |t| {
        let (left, ran, _) = heat(t, fire, &place.ways);
        (left, ran)
    });
}

/// Bring it down hard on something that lies around, and keep the largest part.
fn struck(o: &mut Thing, _: &[usize], _: Option<&Thing>, place: &Place, luck: &mut Chance) {
    if place.around.is_empty() {
        return;
    }
    let mut anvil = Thing::default();
    let k = anvil.number(&place.around[luck.below(place.around.len())]);
    (0..3).for_each(|x| anvil.set(spot(x, 0), k, 1));
    let speed = f64::from(luck.between(1.0, 7.0));
    if let Some(left) = strike(o, Some(&anvil), speed, &place.ways).it.into_iter().next() {
        *o = left;
    }
}

/// Hold one end and lean on the other, and keep the largest part.
fn bent(o: &mut Thing, full: &[usize], _: Option<&Thing>, place: &Place, luck: &mut Chance) {
    let (hold, at, up) = (pick(full, luck), pick(full, luck), luck.unit() < 0.5);
    if hold == at {
        return;
    }
    if let Some(left) = bend(o, hold, at, if up { STRENGTH } else { -STRENGTH }, &place.ways).it.into_iter().next() {
        *o = left;
    }
}

/// Crush a piece and work something else into it, a little or as much again.
fn work_in(o: &mut Thing, full: &[usize], other: Option<&Thing>, place: &Place, luck: &mut Chance) {
    let cells = piece_of(o, pick(full, luck));
    let own = other.map_or(&[][..], |t| &t.kinds);
    let stuffs: Vec<&Kind> = place.around.iter().chain(own).collect();
    let stuff = pick(&stuffs, luck);
    let add = stuff.lump.scale(pick(&[0.1, 0.3, 1.0], luck));
    treat(o, &cells, place, stuff.from, |t| {
        let (a, b) = (pound(t, &place.ways), pound(&add, &place.ways));
        // What does not crush cannot be worked.
        if a.bond > 0.3 || b.bond > 0.3 && b.weave < 0.4 {
            return (*t, None);
        }
        let both = mix(&a, &b);
        (both.scale(t.dry() / both.dry()), None)
    });
}

/// How things grow: bent branches, and hollow shells and skulls.
const BENT: [&[(i32, i32)]; 2] = [&[(0, 0), (0, 1), (0, 2), (1, 0)], &[(0, 0), (1, 0), (2, 0), (2, 1)]];
const HOLLOW: &[(i32, i32)] = &[(0, 1), (0, 0), (1, 0), (2, 0), (2, 1)];

fn grown(k: &Kind, luck: &mut Chance) -> Option<&'static [(i32, i32)]> {
    if k.lump[Block::Lime] > 0.3 && k.lump[Block::Life] > 0.0 {
        Some(HOLLOW)
    } else if k.lump.weave > 0.6 && k.pull > 3.0 {
        Some(pick(&BENT, luck))
    } else {
        None
    }
}

/// Add a piece of something that lies around, touching what is there.
fn put_on(o: &mut Thing, full: &[usize], _: Option<&Thing>, place: &Place, luck: &mut Chance) {
    if place.around.is_empty() {
        return;
    }
    let k = &place.around[luck.below(place.around.len())];
    let number = o.number(k);
    let fits = |o: &Thing, cells: &[(i32, i32)]| {
        cells
            .iter()
            .all(|(x, y)| (0..S as i32).contains(x) && (0..S as i32).contains(y) && !o.full(spot(*x as usize, *y as usize)))
    };
    let set = |o: &mut Thing, cells: &[(i32, i32)]| {
        let piece = o.unused_piece();
        cells.iter().for_each(|(x, y)| o.set(spot(*x as usize, *y as usize), number, piece));
    };
    if let Some(shape) = (luck.unit() < 0.25).then(|| grown(k, luck)).flatten() {
        let mirrored = luck.unit() < 0.5;
        for _ in 0..12 {
            let (dx, dy) = (luck.below(10) as i32, luck.below(9) as i32);
            let cells: Vec<_> = shape.iter().map(|(x, y)| (dx + if mirrored { 2 - x } else { *x }, dy + y)).collect();
            if fits(o, &cells) && (full.is_empty() || cells.iter().any(|(x, y)| near(spot(*x as usize, *y as usize)).any(|j| o.full(j)))) {
                return set(o, &cells);
            }
        }
    }
    // Fibre grows long; stones and lumps come short.
    let long = if k.lump.weave > 0.6 { 2 + luck.below(4) } else { 1 + luck.below(2) } as i32;
    let upright = luck.unit() < 0.5;
    let fat = i32::from(k.lump.weave < 0.2 && long == 2 && luck.unit() < 0.3);
    for _ in 0..12 {
        let (x, y) = if full.is_empty() {
            (3 + luck.below(3) as i32, 2 + luck.below(3) as i32)
        } else {
            let i = pick(full, luck);
            let (dx, dy) = pick(&[(1, 0), (-1, 0), (0, 1), (0, -1)], luck);
            let back = luck.below(long as usize) as i32;
            let (x, y) = ((i % S) as i32 + dx, (i / S) as i32 + dy);
            if upright {
                (x, y - back)
            } else {
                (x - back, y)
            }
        };
        let cells: Vec<_> = (0..long).flat_map(|q| (0..=fat).map(move |f| if upright { (x + f, y + q) } else { (x + q, y + f) })).collect();
        if fits(o, &cells) {
            return set(o, &cells);
        }
    }
}

/// A piece broken in the middle becomes two pieces. Otherwise its halves would hold each other up through thin air.
pub(super) fn split(o: &mut Thing, piece: u8) {
    let mut left: Vec<usize> = (0..N).filter(|i| o.full(*i) && o.piece[*i] == piece).collect();
    let mut name = piece;
    while let Some(start) = left.pop() {
        let mut open = vec![start];
        while let Some(i) = open.pop() {
            o.piece[i] = name;
            for j in near(i) {
                if let Some(k) = left.iter().position(|l| *l == j) {
                    open.push(left.swap_remove(k));
                }
            }
        }
        name = o.unused_piece();
    }
}

fn join(o: &mut Thing, other: &Thing, luck: &mut Chance) {
    let stuffs: Vec<u8> = other.kinds.iter().map(|k| o.number(k)).collect();
    for _ in 0..12 {
        let (dx, dy) = (luck.below(13) as i32 - 6, luck.below(13) as i32 - 6);
        let cells: Vec<(usize, i32, i32)> = (0..N).filter(|i| other.full(*i)).map(|i| (i, (i % S) as i32 + dx, (i / S) as i32 + dy)).collect();
        let inside = |v: i32| (0..S as i32).contains(&v);
        if !cells.iter().all(|(_, x, y)| inside(*x) && inside(*y) && !o.full(spot(*x as usize, *y as usize))) {
            continue;
        }
        let to = |x: i32, y: i32| spot(x as usize, y as usize);
        if !cells.iter().any(|(_, x, y)| near(to(*x, *y)).any(|j| o.full(j))) {
            continue;
        }
        let mut names = [0u8; 256];
        let mut top = o.piece.iter().copied().max().unwrap_or(0);
        for (i, x, y) in cells {
            let name = &mut names[other.piece[i] as usize];
            if *name == 0 {
                top = top.saturating_add(1);
                *name = top;
            }
            o.set(to(x, y), stuffs[other.stuff[i] as usize - 1], *name);
        }
        return;
    }
}
