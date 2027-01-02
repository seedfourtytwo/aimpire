//! Makes bytes shorter by writing what was there before as "the same as so far back", and back again.
//!
//! A land repeats itself over great distances: many people remember the same try, and every work spells out the stuffs
//! it is made of. Common packers only look a few ten thousand bytes back, so this one looks at everything so far.
//! Each step is: how many new bytes, those bytes, how many bytes to repeat, and from how far back.

/// Fewer alike bytes than this are not worth a step of their own.
const SHORTEST: usize = 6;
/// Places remembered by what stands there, as a power of two.
const PLACES: u32 = 17;

fn place(bytes: &[u8], at: usize) -> usize {
    let word = u32::from_le_bytes(bytes[at..at + 4].try_into().expect("four bytes"));
    let more = u32::from(bytes[at + 4]) | u32::from(bytes[at + 5]) << 8;
    (word.wrapping_mul(0x9E37_79B1) ^ more.wrapping_mul(0x85EB_CA77)).wrapping_mul(0xC2B2_AE3D) as usize >> (32 - PLACES)
}

fn number(out: &mut Vec<u8>, mut n: usize) {
    while n >= 128 {
        out.push(n as u8 | 128);
        n >>= 7;
    }
    out.push(n as u8);
}

pub fn pack(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len() / 3);
    number(&mut out, bytes.len());
    let mut seen = vec![u32::MAX; 1 << PLACES];
    let (mut at, mut told) = (0, 0);
    while at + SHORTEST <= bytes.len() {
        let before = std::mem::replace(&mut seen[place(bytes, at)], at as u32) as usize;
        let alike = if before < at {
            bytes[before..].iter().zip(&bytes[at..]).take_while(|(a, b)| a == b).count()
        } else {
            0
        };
        if alike < SHORTEST {
            at += 1;
            continue;
        }
        number(&mut out, at - told);
        out.extend_from_slice(&bytes[told..at]);
        number(&mut out, alike);
        number(&mut out, at - before);
        // Remember some places inside the repeat as well, or the next one like it is found only at its beginning.
        for i in (at + 1..(at + alike).min(bytes.len() - SHORTEST)).step_by(3) {
            seen[place(bytes, i)] = i as u32;
        }
        at += alike;
        told = at;
    }
    number(&mut out, bytes.len() - told);
    out.extend_from_slice(&bytes[told..]);
    out
}

/// Nothing if the bytes make no sense. Never asks for more room than `most`.
pub fn unpack(bytes: &[u8], most: usize) -> Option<Vec<u8>> {
    let mut rest = bytes;
    let number = |rest: &mut &[u8]| -> Option<usize> {
        let mut n = 0usize;
        for shift in (0..35).step_by(7) {
            let (first, others) = rest.split_first()?;
            *rest = others;
            n |= ((first & 127) as u64).checked_shl(shift).and_then(|x| usize::try_from(x).ok())?;
            if first & 128 == 0 {
                return Some(n);
            }
        }
        None
    };
    let long = number(&mut rest).filter(|l| *l <= most)?;
    let mut out = Vec::with_capacity(long);
    loop {
        let new = number(&mut rest)?;
        if new > rest.len() || new > long - out.len() {
            return None;
        }
        let (fresh, others) = rest.split_at(new);
        out.extend_from_slice(fresh);
        rest = others;
        if out.len() == long {
            return rest.is_empty().then_some(out);
        }
        let (alike, back) = (number(&mut rest)?, number(&mut rest)?);
        if back == 0 || back > out.len() || alike == 0 || alike > long - out.len() {
            return None;
        }
        // A repeat may run into itself, so what was just written can be needed again.
        let from = out.len() - back;
        if alike <= back {
            out.extend_from_within(from..from + alike);
        } else {
            (from..from + alike).for_each(|i| out.push(out[i]));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn back(bytes: &[u8]) -> usize {
        let packed = pack(bytes);
        assert!(unpack(&packed, bytes.len()).as_deref() == Some(bytes), "{} bytes came back changed", bytes.len());
        packed.len()
    }

    #[test]
    fn what_goes_in_comes_out() {
        let mut luck = crate::chance::Chance::new(1, "pack", 0);
        for long in [0, 1, 5, 6, 7, 20, 127, 128, 5000] {
            back(&vec![7; long]);
            back(&(0..long).map(|_| luck.below(256) as u8).collect::<Vec<_>>());
            back(&(0..long).map(|_| luck.below(2) as u8).collect::<Vec<_>>());
        }
        let once: Vec<u8> = (0..90_000).map(|_| luck.below(256) as u8).collect();
        assert!(back(&[&once[..], &once[..]].concat()) < 91_000, "a repeat from far back was not found");
    }

    #[test]
    fn nonsense_is_refused() {
        let good = pack(&[1, 2, 3, 4, 5, 6, 7, 8, 1, 2, 3, 4, 5, 6, 7, 8]);
        assert!((0..good.len()).all(|n| unpack(&good[..n], 100).is_none()));
        assert!(unpack(&good, 15).is_none(), "more room than allowed");
        let mut luck = crate::chance::Chance::new(2, "pack", 0);
        for _ in 0..20_000 {
            let bytes: Vec<u8> = (0..luck.below(30)).map(|_| luck.below(256) as u8).collect();
            let _ = unpack(&bytes, 1000);
        }
    }
}
