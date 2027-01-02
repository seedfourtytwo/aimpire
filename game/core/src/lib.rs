//! The simulator of Aimpire.
//!
//! Two rules hold everywhere in this crate:
//! 1. **Same start and same deeds, same world.** Down to the last bit, on every machine.
//!    So chance comes only from [`chance`], sines and the like only from [`maths`],
//!    and nothing here reads a clock, a file or the internet, or walks a hash map.
//! 2. **The world changes only through time and [`deed::Deed`]s.** Whatever a god does is
//!    a small recorded message, so it can be saved, replayed and, later, sent to a server.
//!
//! A new piece of the world (weather, matter, minds) is a new [`part::Part`], listed once in `world.rs`.

pub mod beasts;
pub mod chance;
pub mod craft;
pub mod deed;
pub mod digest;
pub mod fires;
pub mod flight;
pub mod knock;
pub mod land;
pub mod marks;
pub mod maths;
pub mod matter;
pub mod meet;
pub mod minds;
mod pack;
pub mod part;
pub mod people;
pub mod save;
pub mod slice;
pub mod things;
pub mod weather;
pub mod world;

pub use deed::Deed;
pub use world::World;

/// Steps in one second of world time. Everything is counted in steps, never in seconds.
pub const STEPS_PER_SECOND: u64 = 60;

/// Goes up whenever the same deeds would lead to a different world than before.
/// A save remembers it, so an old world is never silently replayed under new rules.
pub const RULES: u32 = 50;
