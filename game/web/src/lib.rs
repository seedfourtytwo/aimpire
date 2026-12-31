//! A thin door between the page and the simulator. No rules live here.
//!
//! The page holds a numbered world. Numbers and bytes cross through one shared buffer: a call fills it and
//! returns its length, and `buffer()` says where it is. `page/world.js` is the only code that calls these.
//! World 0 is the one being played, world 1 a replay.

use aimpire_core::{land, save, world::Replay, Deed, World};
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
/// `kind`: 0 lift (x is the thing), 1 carry, 2 drop, 3 stone. Places are in millimetres.
#[no_mangle]
pub extern "C" fn act(kind: u32, x: i32, y: i32, z: i32) {
    let deed = match kind {
        0 => Deed::Lift { thing: x as u32 },
        1 => Deed::Carry { to: [x, y, z] },
        2 => Deed::Drop,
        3 => Deed::Stone { at: [x, y, z] },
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
