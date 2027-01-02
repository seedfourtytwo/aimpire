//! A thin door between the page and the simulator. No rules live here.
//!
//! The page holds a numbered world. Numbers and bytes cross through one shared buffer: a call fills it and
//! returns its length, and `buffer()` says where it is. `page/world.js` is the only code that calls these.
//! World 0 is the one being played, world 1 a replay.

mod beliefs;
mod bonds;
mod folk;
mod gifts;
mod mind;
mod names;
mod omens;
mod rites;
mod speech;
mod stores;
mod story;

use aimpire_core::{
    beasts::{Beast, Remains, KINDS},
    fires::Fire,
    land, save,
    weather::YEAR,
    world::Replay,
    Deed, World,
};
use std::cell::RefCell;

#[derive(Default)]
struct Door {
    played: Option<World>,
    replay: Option<Replay>,
    buffer: Vec<u8>,
}

thread_local!(static DOOR: RefCell<Door> = RefCell::default());

impl Door {
    fn world(&self, which: u32) -> Option<&World> {
        if which == 0 {
            self.played.as_ref()
        } else {
            self.replay.as_ref().map(|r| &r.world)
        }
    }
    fn fill(&mut self, reals: impl IntoIterator<Item = f32>) -> usize {
        self.buffer.clear();
        reals.into_iter().for_each(|r| self.buffer.extend_from_slice(&r.to_le_bytes()));
        self.buffer.len()
    }
}

fn with<T>(f: impl FnOnce(&mut Door) -> T) -> T {
    DOOR.with(|d| f(&mut d.borrow_mut()))
}

#[no_mangle]
pub extern "C" fn buffer() -> *const u8 {
    with(|d| d.buffer.as_ptr())
}
/// Make room for bytes the page is about to write.
#[no_mangle]
pub extern "C" fn room(length: usize) -> *mut u8 {
    with(|d| {
        d.buffer = vec![0; length];
        d.buffer.as_mut_ptr()
    })
}
/// Set down a shaped thing at a place in millimetres. The page has written its cells into `room`.
#[no_mangle]
pub extern "C" fn give(x: i32, z: i32) {
    with(|d| {
        let cells = std::mem::take(&mut d.buffer);
        if let Some(w) = &mut d.played {
            w.act(Deed::Give { at: [x, 0, z], cells });
        }
    });
}
/// Let somebody dream of a shaped thing, for a doing. The page has written its cells into `room`.
#[no_mangle]
pub extern "C" fn dream(who: u32, doing: u32) {
    with(|d| {
        let cells = std::mem::take(&mut d.buffer);
        if let Some(w) = &mut d.played {
            w.act(Deed::Dream {
                who,
                doing: doing.min(255) as u8,
                cells,
            });
        }
    });
}
/// The number the played land grew from. It tells one land from another.
#[no_mangle]
pub extern "C" fn seed() -> u32 {
    with(|d| d.played.as_ref().map_or(0, |w| w.seed as u32))
}
#[no_mangle]
pub extern "C" fn begin(seed: u32) {
    with(|d| d.played = Some(World::new(u64::from(seed))));
}
#[no_mangle]
pub extern "C" fn pass(steps: u32) {
    with(|d| {
        if let Some(w) = &mut d.played {
            (0..steps).for_each(|_| w.pass());
        }
    });
}
/// `kind`: 0 lift (x is the thing), 1 carry, 2 drop, 3 stone, 4 hold a person (x), 5 hold an animal (x), 6 heal (x), 7 carve into a stone (x) what somebody
/// (y) made, 20 a shower, 21 lightning, 22 a grove, 23 raise and 24 lower the ground, 25 lead a storm. Places are in millimetres.
#[no_mangle]
pub extern "C" fn act(kind: u32, x: i32, y: i32, z: i32) {
    let deed = match kind {
        0 => Deed::Lift { thing: x as u32 },
        1 => Deed::Carry { to: [x, y, z] },
        2 => Deed::Drop,
        3 => Deed::Stone { at: [x, y, z] },
        4 => Deed::HoldPerson { who: x as u32 },
        5 => Deed::HoldBeast { id: x as u32 },
        6 => Deed::Heal { who: x as u32 },
        7 => Deed::Carve { stone: x as u32, who: y as u32 },
        20 => Deed::Rain { at: [x, y, z] },
        21 => Deed::Bolt { at: [x, y, z] },
        22 => Deed::Grow { at: [x, y, z] },
        23 | 24 => Deed::Mould { at: [x, y, z], up: kind == 23 },
        25 => Deed::Lead { at: [x, y, z] },
        26 => Deed::Star { at: [x, y, z] },
        30 => Deed::Darken,
        31 => Deed::Forget { tribe: x as u8, doing: y as u8 },
        32 => Deed::Wake,
        _ => return,
    };
    with(|d| {
        if let Some(w) = &mut d.played {
            w.act(deed);
        }
    });
}
/// The bytes to keep.
#[no_mangle]
pub extern "C" fn save_world() -> usize {
    with(|d| {
        d.buffer = d.played.as_ref().map(save::save).unwrap_or_default();
        d.buffer.len()
    })
}
/// Opens the save the page wrote into the buffer. 1 if it worked. If not, the played world stays as it was.
#[no_mangle]
pub extern "C" fn open_world() -> u32 {
    with(|d| match save::open(&d.buffer) {
        Ok(w) => {
            d.played = Some(w);
            1
        }
        Err(_) => 0,
    })
}
/// Start replaying the played world from its first moment.
#[no_mangle]
pub extern "C" fn replay_begin() {
    with(|d| d.replay = d.played.as_ref().map(|w| Replay::new(w.seed, w.deeds.clone(), w.step)));
}
/// 1 while there is more to come.
#[no_mangle]
pub extern "C" fn replay_pass(steps: u32) -> u32 {
    with(|d| d.replay.as_mut().map_or(0, |r| u32::from((0..steps).all(|_| r.pass()))))
}
#[no_mangle]
pub extern "C" fn step(which: u32) -> f64 {
    with(|d| d.world(which).map_or(0.0, |w| w.step as f64))
}
/// 1 if the hand holds something.
#[no_mangle]
pub extern "C" fn holding() -> u32 {
    with(|d| d.played.as_ref().map_or(0, |w| u32::from(w.things.held().is_some())))
}
#[no_mangle]
pub extern "C" fn deeds(which: u32) -> u32 {
    with(|d| d.world(which).map_or(0, |w| w.deeds.len() as u32))
}
#[no_mangle]
pub extern "C" fn digest(which: u32) -> u64 {
    with(|d| d.world(which).map_or(0, World::digest))
}
#[no_mangle]
pub extern "C" fn things(which: u32) -> u32 {
    with(|d| d.world(which).map_or(0, |w| w.things.all.len() as u32))
}
#[no_mangle]
pub extern "C" fn land_side() -> usize {
    land::SIDE
}
#[no_mangle]
pub extern "C" fn land_heights(which: u32) -> usize {
    with(|d| {
        let h = d.world(which).map(|w| w.land.heights.clone()).unwrap_or_default();
        d.fill(h)
    })
}
/// Metres between two corners.
#[no_mangle]
pub extern "C" fn land_gap() -> f32 {
    land::GAP
}
/// Goes up when the ground changed shape.
#[no_mangle]
pub extern "C" fn land_shaped(which: u32) -> u32 {
    with(|d| d.world(which).map_or(0, |w| w.land.shaped))
}
/// Days since the island rose.
#[no_mangle]
pub extern "C" fn day(which: u32) -> u32 {
    with(|d| d.world(which).map_or(0, |w| w.land.island.day))
}
/// What lies on the ground, twelve lists of one number a cell: standing water in metres as drawn, how damp the soil is from 0 to 1,
/// snow, plants, dead leaves, ash, fire, lava, water running off,
/// how sandy the soil is, the kind of bedrock in the order of `Bed`, and how worn the ground is by feet.
#[no_mangle]
pub extern "C" fn land_cover(which: u32) -> usize {
    with(|d| {
        let all: Vec<f32> = d.world(which).map_or(vec![], |w| {
            let l = &w.land.island;
            let pool = l.pool.iter().map(|v| v * land::TALL);
            let damp = l.damp.iter().zip(&l.soil).map(|(d, s)| d / s.max(0.05));
            let rest = [&l.snow, &l.plant, &l.dead, &l.ash, &l.fire, &l.lava, &l.flow];
            let bed = l.bed.iter().map(|b| *b as u32 as f32);
            pool.chain(damp)
                .chain(rest.into_iter().flatten().copied())
                .chain(l.sandy.iter().copied())
                .chain(bed)
                .chain((0..land::SIDE * land::SIDE).map(|i| w.land.marks.worn_in(i)))
                .collect()
        });
        d.fill(all)
    })
}
/// How worn the ground is by feet, 0 to 1, finer than the cells: one number for every square metre, row by row. Trails show in it.
#[no_mangle]
pub extern "C" fn land_trails(which: u32) -> usize {
    with(|d| {
        let all = d.world(which).map_or(vec![], |w| w.land.marks.worn.clone());
        d.fill(all)
    })
}
/// The heaps that meals left behind, four numbers each: x and z in metres, the kind (0 fishbones, 1 bones, 2 root tops, 3 fruit, 4 husks),
/// and how much was eaten for what is left of it, in units of food.
#[no_mangle]
pub extern "C" fn heaps(which: u32) -> usize {
    with(|d| {
        let all = d
            .world(which)
            .map_or(vec![], |w| w.people.heaps.all.iter().flat_map(|h| [h.at[0], h.at[1], f32::from(h.kind), h.much]).collect());
        d.fill(all)
    })
}
/// How thick the ice is in metres, one number a cell: on pools, and on the sea along the shore. Above 0.1 nobody fishes there.
/// What stays in the ground, cell by cell, one list after the other: goodness, clay baked hard, a god's rain at work;
/// then how tall the trees are, and what share bushes, needle trees, leaf trees and fruit trees have.
#[no_mangle]
pub extern "C" fn land_ground(which: u32) -> usize {
    with(|d| {
        let all = d.world(which).map_or(vec![], |w| {
            let l = &w.land.island;
            let sorts = (0..4).flat_map(|s| l.sorts.iter().map(move |c| c[s]));
            [&l.rich, &l.baked, &l.fresh, &l.tall].into_iter().flatten().copied().chain(sorts).collect()
        });
        d.fill(all)
    })
}
#[no_mangle]
pub extern "C" fn land_ice(which: u32) -> usize {
    with(|d| {
        let all = d.world(which).map_or(vec![], |w| w.land.island.ice.clone());
        d.fill(all)
    })
}
/// Warmth in degrees, cloud from 0 to 1, rain, wind along x and z, the cell lightning struck or -1, how hard the ground shook, days in a year,
/// and the degrees this land's winters tend to have.
#[no_mangle]
pub extern "C" fn sky(which: u32) -> usize {
    with(|d| {
        let all = d.world(which).map(|w| {
            let (s, l) = (&w.land.island.sky, &w.land.island);
            [
                s.heat,
                s.cloud,
                s.rain,
                s.wind[0],
                s.wind[1],
                s.bolt.map_or(-1.0, |b| b as f32),
                l.below.shake,
                YEAR as f32,
                l.nature.winters(),
            ]
        });
        d.fill(all.into_iter().flatten())
    })
}
/// How far today has come, how light it is, and how warm. Each but the last from 0 to 1.
#[no_mangle]
pub extern "C" fn hour(which: u32) -> usize {
    with(|d| {
        let all = d.world(which).map(|w| [w.land.hour, w.land.light(), w.land.heat()]);
        d.fill(all.into_iter().flatten())
    })
}
/// The small fires, seven numbers each: its number, its place along x and z, kilowatts, degrees, how much it smokes, and kilograms left.
/// One in somebody's hand has a number below zero.
#[no_mangle]
pub extern "C" fn fires(which: u32) -> usize {
    with(|d| {
        let one = |f: &Fire| {
            let id = if f.held.is_some() { -(f.id as f32) } else { f.id as f32 };
            [id, f.x, f.z, f.power, f.heat as f32, f.smoke, (f.fuel.mass() + f.bed.mass()) as f32]
        };
        let all: Vec<f32> = d.world(which).map_or(vec![], |w| w.land.fires.all.iter().flat_map(one).collect());
        d.fill(all)
    })
}
/// What the watcher noticed, oldest first: the day, which event (in the order of `Event`) and how big.
#[no_mangle]
pub extern "C" fn news(which: u32) -> usize {
    with(|d| {
        let all: Vec<f32> = d
            .world(which)
            .map_or(vec![], |w| w.land.island.news.iter().flat_map(|n| [n.day as f32, n.what as u32 as f32, n.size]).collect());
        d.fill(all)
    })
}
/// The animals, six numbers each: its number, its kind in the order of `KINDS`, its place along x and z, the way it faces and how grown it is from 0 to 1.
#[no_mangle]
pub extern "C" fn beasts(which: u32) -> usize {
    with(|d| {
        let one = |b: &Beast| [b.id as f32, f32::from(b.kind), b.x, b.z, b.way, b.kg / KINDS[b.kind as usize].kg];
        let all: Vec<f32> = d.world(which).map_or(vec![], |w| w.land.beasts.all.iter().flat_map(one).collect());
        d.fill(all)
    })
}
/// What is left of the dead, four numbers each: its place along x and z, and kilograms of flesh and hide, and of bone.
#[no_mangle]
pub extern "C" fn remains(which: u32) -> usize {
    with(|d| {
        let one = |r: &Remains| [r.x, r.z, r.kg(0) + r.kg(1) + r.kg(2), r.kg(3)];
        let all: Vec<f32> = d.world(which).map_or(vec![], |w| w.land.beasts.remains.iter().flat_map(one).collect());
        d.fill(all)
    })
}
/// Shade, then the corners.
#[no_mangle]
pub extern "C" fn thing_shape(which: u32, thing: u32) -> usize {
    with(|d| {
        let s: Vec<f32> = d
            .world(which)
            .and_then(|w| w.things.all.get(thing as usize))
            .map(|t| std::iter::once(t.shade).chain(t.corners.iter().copied()).collect())
            .unwrap_or_default();
        d.fill(s)
    })
}
/// Where everything is: seven numbers a thing, its place and its turn.
#[no_mangle]
pub extern "C" fn poses(which: u32) -> usize {
    with(|d| {
        let all: Vec<f32> = d.world(which).map_or(vec![], |w| {
            (0..w.things.all.len())
                .flat_map(|i| {
                    let (p, r) = (w.things.body(i).translation(), w.things.body(i).rotation());
                    [p.x, p.y, p.z, r.x, r.y, r.z, r.w]
                })
                .collect()
        });
        d.fill(all)
    })
}
