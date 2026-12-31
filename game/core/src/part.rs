//! What every piece of the world has to offer, so pieces can be added, swapped or removed.

use crate::{deed::Deed, digest::Digest, land::Land};

/// What all parts can see. Parts never reach into each other: what two of them need goes here.
pub struct Shared<'a> {
    pub step: u64,
    pub land: &'a mut Land,
}

pub trait Part {
    /// How many steps between two turns of this part. Falling stones need every step; weather may need one a minute.
    fn every(&self) -> u64 {
        1
    }
    /// A god did something. Each part takes the deeds it understands and ignores the rest.
    fn deed(&mut self, _deed: &Deed, _shared: &mut Shared) {}
    /// One turn.
    fn turn(&mut self, shared: &mut Shared);
    /// Add everything that makes this part what it is to the world's fingerprint.
    fn digest(&self, digest: &mut Digest);
}
