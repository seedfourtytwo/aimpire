//! Day and night. The laws of a day work with its mean; this says how light and how warm it is right now.

use super::{island::Sky, DAY_STEPS};
use crate::maths::sin;

/// Steps between two looks at the sun: two seconds.
pub const MOMENT: u64 = 2 * crate::STEPS_PER_SECOND;
/// Degrees that a clear noon is warmer than the day's mean, and a clear night colder.
const SWING: f32 = 6.0;

/// How far the day has come, 0 to 1. It begins at dawn.
pub fn hour(step: u64) -> f32 {
    (step % DAY_STEPS) as f32 / DAY_STEPS as f32
}

/// How light it is: 1 by day, 0 in the night, which takes a third of the time. Dusk and dawn lie between.
pub fn light(hour: f32) -> f32 {
    ((sin(hour * std::f32::consts::TAU + 0.25) + 0.5) / 0.6).clamp(0.0, 1.0)
}

/// Degrees now. The land warms and cools a little behind the sun, and clouds hold the heat.
pub fn heat(sky: &Sky, hour: f32) -> f32 {
    sky.heat + SWING * (1.0 - 0.6 * sky.cloud) * sin((hour - 0.06) * std::f32::consts::TAU)
}
