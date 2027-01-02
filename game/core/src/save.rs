//! A world as bytes, and back. Where those bytes are kept is not this crate's business.
//!
//! A save holds the seed and all deeds (the history) and the exact state (so opening is instant).

use crate::{digest::Digest, pack, world::World, RULES};

const MARK: &[u8; 4] = b"AIMP";
/// No land comes near this many bytes, and nothing that claims to is opened.
const MOST: usize = 1 << 28;

#[derive(Debug, PartialEq, Eq)]
pub enum Trouble {
    NotASave,
    /// Made under other rules. It must not be continued as if nothing changed.
    OtherRules(u32),
    Damaged,
}

pub fn save(world: &World) -> Vec<u8> {
    let state = pack::pack(&postcard::to_stdvec(world).expect("a world always fits in memory"));
    let mut out = Vec::with_capacity(state.len() + 16);
    out.extend_from_slice(MARK);
    out.extend_from_slice(&RULES.to_le_bytes());
    out.extend_from_slice(&sum(&state).to_le_bytes());
    out.extend_from_slice(&state);
    out
}

/// A sum over every byte, not only over what the fingerprint covers: one changed bit in the history
/// or deep inside the physics would otherwise go unnoticed until much later.
fn sum(bytes: &[u8]) -> u64 {
    let mut digest = Digest::new();
    digest.bytes(bytes);
    digest.end()
}

pub fn open(bytes: &[u8]) -> Result<World, Trouble> {
    if bytes.len() < 16 || &bytes[..4] != MARK {
        return Err(Trouble::NotASave);
    }
    let rules = u32::from_le_bytes(bytes[4..8].try_into().expect("four bytes"));
    if rules != RULES {
        return Err(Trouble::OtherRules(rules));
    }
    if sum(&bytes[16..]).to_le_bytes() != bytes[8..16] {
        return Err(Trouble::Damaged);
    }
    let state = pack::unpack(&bytes[16..], MOST).ok_or(Trouble::Damaged)?;
    postcard::from_bytes(&state).map_err(|_| Trouble::Damaged)
}
