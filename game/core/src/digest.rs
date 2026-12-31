//! A fingerprint of a world. Two worlds with the same fingerprint are the same world.

/// FNV-1a, 64 bits. Good for noticing differences; not meant to stop a cheater.
pub struct Digest(u64);

impl Default for Digest {
    fn default() -> Self {
        Self::new()
    }
}

impl Digest {
    pub fn new() -> Self {
        Self(0xCBF2_9CE4_8422_2325)
    }
    pub fn bytes(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.0 = (self.0 ^ u64::from(*b)).wrapping_mul(0x0000_0100_0000_01B3);
        }
    }
    pub fn number(&mut self, n: u64) {
        self.bytes(&n.to_le_bytes());
    }
    /// The exact bits, so a difference in the very last digit shows.
    pub fn real(&mut self, x: f32) {
        self.bytes(&x.to_bits().to_le_bytes());
    }
    pub fn end(self) -> u64 {
        self.0
    }
}
