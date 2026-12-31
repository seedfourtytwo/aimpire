//! A world as bytes, and back. Where those bytes are kept is not this crate's business.
//!
//! A save holds the seed and all deeds (the history) and the exact state (so opening is instant).

use crate::{world::World, RULES};

const MARK: &[u8; 4] = b"AIMP";

#[derive(Debug, PartialEq, Eq)]
pub enum Trouble {
    NotASave,
    /// Made under other rules. It must not be continued as if nothing changed.
    OtherRules(u32),
    Damaged,
}

pub fn save(world: &World) -> Vec<u8> {
    let state = postcard::to_stdvec(world).expect("a world always fits in memory");
    let mut out = Vec::with_capacity(state.len() + 16);
    out.extend_from_slice(MARK);
    out.extend_from_slice(&RULES.to_le_bytes());
    out.extend_from_slice(&world.digest().to_le_bytes());
    out.extend_from_slice(&state);
    out
}

pub fn open(bytes: &[u8]) -> Result<World, Trouble> {
    if bytes.len() < 16 || &bytes[..4] != MARK {
        return Err(Trouble::NotASave);
    }
    let rules = u32::from_le_bytes(bytes[4..8].try_into().expect("four bytes"));
    if rules != RULES {
        return Err(Trouble::OtherRules(rules));
    }
    let digest = u64::from_le_bytes(bytes[8..16].try_into().expect("eight bytes"));
    let world: World = postcard::from_bytes(&bytes[16..]).map_err(|_| Trouble::Damaged)?;
    if world.digest() != digest {
        return Err(Trouble::Damaged);
    }
    Ok(world)
}
