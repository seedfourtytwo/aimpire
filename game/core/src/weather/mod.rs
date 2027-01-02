//! Weather, water, soil, plants, wildfire and what stirs below, on an island of square cells, one day at a time.
//!
//! Nothing here schedules a flood, a drought or a wildfire. Those are names that [`watch`] gives to what heat,
//! water, wind and gravity did, and the land never reads them.
//! - `island.rs`: what the land is made of, and how a fresh one is made.
//! - `nature.rs`: what kind of land it is this time: climate, shape, rock and who lives there.
//! - `fertile.rs`: what stays in the ground of old homes and hearths, and after a god's rain.
//! - `mould.rs`: the god raises and lowers the ground.
//! - `seldom.rs`: hard years, a veil of ash, a sickness of plants, a frozen sea.
//! - `star.rs`: iron that falls from the sky.
//! - `lies.rs`: what someone finds lying about at a spot.
//! - `hours.rs`: day and night.
//! - `acts.rs`: rain, lightning and growth from a god's hand.
//! - `days.rs`: the laws of one day. To add one, write a function and add a line to `DAY`, at the end.

mod acts;
pub mod days;
pub mod fertile;
pub mod hours;
pub mod island;
pub mod lies;
mod mould;
pub mod nature;
pub mod seldom;
pub mod star;
pub mod watch;
pub mod woods;

pub use days::DAY;
pub use island::{Bed, Dials, Island, SIDE, YEAR};
pub use nature::Nature;
pub use watch::{Event, News};

use crate::{
    deed::Deed,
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
    fn deed(&mut self, deed: &Deed, shared: &mut Shared) {
        Self::act(deed, shared);
    }
    fn turn(&mut self, shared: &mut Shared) {
        shared.land.hour = hours::hour(shared.step);
        if shared.step.is_multiple_of(DAY_STEPS) {
            shared.land.pass_day();
            Self::storm(shared.land);
            star::hits(shared.land, false);
        }
    }
    fn digest(&self, _: &mut Digest) {}
}
