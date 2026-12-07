// SPDX-License-Identifier: AGPL-3.0-or-later

//! Goldilocks words as the pool stores them, and fresh randomness.
//!
//! A digest (a root, nullifier, commitment, key or owner tag) is four field
//! elements, its limbs, low first. The pool stores it as one 32-byte word,
//! `BE64(l3) || BE64(l2) || BE64(l1) || BE64(l0)`, and accepts it only when every
//! limb is below p, so no digest has two encodings.

use air8::shield::hash::Digest;
use stark8::Fp;

use crate::Error;

/// The Goldilocks prime, p = 2^64 - 2^32 + 1.
pub const P: u64 = stark8::fp::P;

/// A digest's four limbs, low first, each below p.
pub type Limbs = [u64; 4];

/// The blinding of an owner tag: three lanes, each below p (192 bits).
pub type Blind = [u64; 3];

/// A 32-byte word as the pool stores it.
pub type Word = [u8; 32];

/// The word of four limbs.
pub fn to_word(limbs: &Limbs) -> Word {
    let mut out = [0u8; 32];
    for (chunk, limb) in out.chunks_exact_mut(8).zip(limbs.iter().rev()) {
        chunk.copy_from_slice(&limb.to_be_bytes());
    }
    out
}

/// The four limbs of a word, low first.
pub fn from_word(word: &Word) -> Limbs {
    let mut out = [0u64; 4];
    for (limb, chunk) in out.iter_mut().rev().zip(word.chunks_exact(8)) {
        *limb = u64::from_be_bytes(be8(chunk));
    }
    out
}

/// Whether every limb is below p.
pub fn canonical_limbs(limbs: &[u64]) -> bool {
    limbs.iter().all(|&l| l < P)
}

/// Whether a word is canonical: every limb below p.
pub fn canonical(word: &Word) -> bool {
    canonical_limbs(&from_word(word))
}

/// Eight bytes of a chunk, zero filled when it is shorter.
pub(crate) fn be8(chunk: &[u8]) -> [u8; 8] {
    let mut b = [0u8; 8];
    for (dst, src) in b.iter_mut().zip(chunk) {
        *dst = *src;
    }
    b
}

/// The prover's digest of canonical limbs.
pub(crate) fn digest(limbs: &Limbs) -> Digest {
    limbs.map(Fp::new)
}

/// The limbs of a prover digest.
pub(crate) fn limbs(d: &Digest) -> Limbs {
    d.map(Fp::value)
}

/// `N` bytes from the platform's random source.
pub fn random_bytes<const N: usize>() -> Result<[u8; N], Error> {
    let mut out = [0u8; N];
    getrandom::getrandom(&mut out).map_err(|_| Error::Entropy)?;
    Ok(out)
}

/// Four uniform field elements, by rejection: a draw at or above p is drawn again.
pub fn random_limbs() -> Result<Limbs, Error> {
    random_lanes()
}

/// A fresh blinding: three uniform field elements, by rejection.
pub fn random_blind() -> Result<Blind, Error> {
    random_lanes()
}

/// `N` uniform field elements, by rejection: a draw at or above p is drawn again.
fn random_lanes<const N: usize>() -> Result<[u64; N], Error> {
    let mut out = [0u64; N];
    for limb in out.iter_mut() {
        *limb = loop {
            let x = u64::from_be_bytes(random_bytes::<8>()?);
            if x < P {
                break x;
            }
        };
    }
    Ok(out)
}

/// Four field elements from a byte string, by rejection over its 8-byte big-endian
/// chunks; None if fewer than four chunks are below p.
pub(crate) fn limbs_from_bytes(bytes: &[u8]) -> Option<Limbs> {
    let mut kept = bytes.chunks_exact(8).map(|c| u64::from_be_bytes(be8(c))).filter(|&x| x < P);
    Some([kept.next()?, kept.next()?, kept.next()?, kept.next()?])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_round_trips_and_orders_its_limbs_high_first() {
        let limbs = [1, 2, 3, P - 1];
        let w = to_word(&limbs);
        assert_eq!(w.get(..8), Some(&(P - 1).to_be_bytes()[..]));
        assert_eq!(from_word(&w), limbs);
        assert!(canonical(&w));
        assert!(!canonical(&to_word(&[P, 0, 0, 0])));
    }

    #[test]
    fn rejection_skips_chunks_at_or_above_p() {
        let mut bytes = u64::MAX.to_be_bytes().to_vec();
        for x in [5u64, 6, 7, 8] {
            bytes.extend_from_slice(&x.to_be_bytes());
        }
        assert_eq!(limbs_from_bytes(&bytes), Some([5, 6, 7, 8]));
        assert_eq!(limbs_from_bytes(bytes.get(..32).unwrap_or_default()), None);
    }
}
