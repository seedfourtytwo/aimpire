//! Matter: what things are made of, how they feel, and what heat, water and air do to them.
//!
//! Everything is a mix of twelve building blocks. Nothing here knows a recipe or the name of a substance:
//! [`feel`] works out what a person would notice from the mix, and each law in [`laws`] changes the mix a little.
//! - A new block: one entry in `blocks.rs`. A new law: one entry in `laws::LAWS`.
//! - The JavaScript this came from, with its page to play with, is `prototypes/world-lab/`.

pub mod blocks;
pub mod feel;
pub mod hands;
pub mod laws;
pub mod lump;
pub mod nature;

pub use blocks::{Block, Ways};
pub use feel::{feel, Feel};
pub use laws::{pass, Air, Change, Sign, Signs};
pub use lump::Lump;
