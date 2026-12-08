// NONOS Operating System (AGPL-3.0-or-later)

//! The note scheme's hashes, natively (docs/02, section 2.2): a tagged
//! Poseidon2 sponge for keys and nullifiers, and the truncated permutation
//! `compress` for the tree node, the owner tag and the commitment.
//!
//! `compress` rests on one assumption, the one the tree already rests on:
//! finding two inputs with the same first four output lanes costs about
//! 2^128. The owner tag and the commitment keep their inputs apart from each
//! other by lane 7: the owner tag's is `T`, the commitment's is
//! `a2 + CM · 2^48` with a2 below 2^48, at least 2^48. A tree node is
//! untagged, and a membership path is exactly `DEPTH` levels, so no node is
//! read as a leaf.
//!
//! `sponge(t, x)` starts from `[0; 8]` with lane 6 = t and lane 7 = |x|,
//! overwrites lanes 0..3 with each chunk of four inputs (the last padded
//! with zeros) and permutes after each; its output is lanes 0..3.

use super::layout::public::ASSET_BITS;
use stark8::poseidon2::{compress, permute, RATE, WIDTH};
use stark8::Fp;

pub type Digest = [Fp; RATE];

pub const CM: u64 = 1;
pub const NF: u64 = 2;
pub const NF_DUMMY: u64 = 3;
pub const NK: u64 = 4;
pub const PK: u64 = 5;
/// The owner tag's sponge tag.
pub const T: u64 = 6;

/// The tagged sponge over `x`.
pub fn sponge(tag: u64, x: &[Fp]) -> Digest {
    let mut s = [Fp::ZERO; WIDTH];
    s[6] = Fp::new(tag);
    s[7] = Fp::new(x.len() as u64);
    for chunk in x.chunks(RATE) {
        for (i, lane) in s.iter_mut().take(RATE).enumerate() {
            *lane = chunk.get(i).copied().unwrap_or(Fp::ZERO);
        }
        s = permute(s);
    }
    core::array::from_fn(|i| s[i])
}

/// A tree node: the untagged truncated permutation of (left ‖ right).
pub fn node(l: &Digest, r: &Digest) -> Digest {
    compress(l, r)
}

pub fn nk(sk: &Digest) -> Digest {
    sponge(NK, sk)
}

pub fn pk(nk: &Digest) -> Digest {
    sponge(PK, nk)
}

/// A spent note's nullifier: its holder's nk, its commitment, its position.
pub fn nf(nk: &Digest, cm: &Digest, pos: u64) -> Digest {
    let mut x = alloc::vec::Vec::with_capacity(9);
    x.extend_from_slice(nk);
    x.extend_from_slice(cm);
    x.push(Fp::new(pos));
    sponge(NF, &x)
}

/// A dummy input's nullifier: nf's shape, the seed in nk's place and zeros
/// for cm and pos, under its own tag.
pub fn nf_dummy(seed: &Digest) -> Digest {
    let mut x = seed.to_vec();
    x.extend_from_slice(&[Fp::ZERO; 5]);
    sponge(NF_DUMMY, &x)
}

/// An asset: three limbs of its address (56, 56, 48 bits, low first), all
/// zero for ETH.
pub type Asset = [Fp; 3];

pub const ETH: Asset = [Fp::ZERO; 3];

/// An owner tag's blinding: three lanes, 192 bits.
pub type Blind = [Fp; 3];

/// A note's owner tag, `compress(pk, [r0, r1, r2, T])`: one permutation,
/// four lanes, so a collision opening one note under two keys costs 2^128.
pub fn tag(pk: &Digest, r: &Blind) -> Digest {
    compress(pk, &[r[0], r[1], r[2], Fp::new(T)])
}

/// Lane 7 of a commitment's input: the asset's top limb under the tag.
pub fn cm_lane7(a2: Fp) -> Fp {
    a2 + Fp::new(CM << ASSET_BITS[2])
}

/// A note's commitment, `compress(t, [v, a0, a1, a2 + CM · 2^48])`: one
/// permutation. With every limb below its width, (v, asset) is read back
/// from the input whole, so no two notes share a commitment's input.
pub fn cm(t: &Digest, v: u64, asset: &Asset) -> Digest {
    compress(t, &[Fp::new(v), asset[0], asset[1], cm_lane7(asset[2])])
}

/// Whether an asset is a token rather than ETH.
pub fn is_token(asset: &Asset) -> bool {
    asset.iter().any(|&a| a != Fp::ZERO)
}
