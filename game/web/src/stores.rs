//! Food that is put by, for the page.

use crate::with;

/// Every place where food is put by, seven numbers each: its number, x and z in metres, how much food is there, how many days ago it was put
/// there on average, the work it was made as, and who made it.
#[no_mangle]
pub extern "C" fn stores(which: u32) -> usize {
    with(|d| {
        let row = |s: &aimpire_core::people::stores::Store| [s.id as f32, s.at[0], s.at[1], s.food, s.age, s.work as f32, s.maker as f32];
        let all: Vec<f32> = d.world(which).map_or(vec![], |w| w.people.stores.all.iter().flat_map(row).collect());
        d.fill(all)
    })
}

/// The thing that keeps the food there.
#[no_mangle]
pub extern "C" fn keeps(which: u32, id: u32) -> usize {
    with(|d| {
        let all = d
            .world(which)
            .and_then(|w| w.people.stores.all.iter().find(|s| s.id == id))
            .map_or(vec![], |s| crate::folk::picture(&s.thing));
        d.fill(all)
    })
}
