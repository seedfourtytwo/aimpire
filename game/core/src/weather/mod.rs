//! Weather, water, soil, plants, wildfire and what stirs below, on an island of square cells, one day at a time.
//!
//! Nothing here schedules a flood, a drought or a wildfire. Those are names that [`watch`] gives to what heat,
//! water, wind and gravity did, and the land never reads them.
//! - `island.rs`: what the land is made of, and how a fresh one is made.
//! - `days.rs`: the laws of one day. To add one, write a function and add a line to `DAY`, at the end.

pub mod days;
pub mod island;
pub mod watch;

pub use days::DAY;
pub use island::{Dials, Island, SIDE, YEAR};
pub use watch::{Event, News};

use crate::{
    digest::Digest,
    part::{Part, Shared},
};

/// Steps in one day of the land: four minutes.
pub const DAY_STEPS: u64 = crate::STEPS_PER_SECOND * 240;

impl Part for Island {
    fn every(&self) -> u64 {
        DAY_STEPS
    }
    fn turn(&mut self, _shared: &mut Shared) {
        self.pass_day();
    }
    fn digest(&self, digest: &mut Digest) {
        self.fingerprint(digest);
    }
}
