//! Weather, water, soil, plants, wildfire and what stirs below, on an island of square cells, one day at a time.
//!
//! Nothing here schedules a flood, a drought or a wildfire. Those are names that [`watch`] gives to what heat,
//! water, wind and gravity did, and the land never reads them.
//! - `island.rs`: what the land is made of, and how a fresh one is made.
//! - `lies.rs`: what someone finds lying about at a spot.
//! - `hours.rs`: day and night.
//! - `days.rs`: the laws of one day. To add one, write a function and add a line to `DAY`, at the end.

pub mod days;
pub mod hours;
pub mod island;
pub mod lies;
pub mod watch;

pub use days::DAY;
pub use island::{Bed, Dials, Island, SIDE, YEAR};
pub use watch::{Event, News};

use crate::{
    digest::Digest,
    part::{Part, Shared},
};

/// Steps in one day of the land: four minutes.
pub const DAY_STEPS: u64 = crate::STEPS_PER_SECOND * 240;

/// Lets the days pass. The island itself is in `Shared`, because everything else stands on it.
pub struct Weather;

impl Part for Weather {
    fn every(&self) -> u64 {
        hours::MOMENT
    }
    fn turn(&mut self, shared: &mut Shared) {
        shared.land.hour = hours::hour(shared.step);
        if shared.step.is_multiple_of(DAY_STEPS) {
            shared.land.pass_day();
        }
    }
    fn digest(&self, _: &mut Digest) {}
}
