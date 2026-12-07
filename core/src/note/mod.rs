// SPDX-License-Identifier: AGPL-3.0-or-later

//! Notes: a value in one asset, owned under a one-time owner tag.
//!
//! A note of `value` units of `asset` belongs to the holder of the key `pk` when
//! its commitment is `cm = compress(t, [value, a0, a1, a2 + 2^48])` with the
//! owner tag `t = compress(pk, [r0, r1, r2, 6])` for a three-lane blinding `r`
//! only the holder and the payer know. The tag is fresh for every note, so no
//! two notes of one holder share anything public. A note at leaf `position` is spent by revealing its nullifier
//! `H_NF(nk, cm, position)`, which only the holder of `nk` can compute.

pub mod hash;

use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::field::{Blind, Limbs, Word};

/// An asset: the zero address for ETH, the token contract's address otherwise.
pub type Asset = [u8; 20];

/// ETH, the zero address.
pub const ETH: Asset = [0u8; 20];

/// Whether an asset is a token rather than ETH.
pub fn is_token(asset: &Asset) -> bool {
    asset.iter().any(|&b| b != 0)
}

/// An asset's three limbs, as the statement and the pool's commitment read it:
/// 56, 56 and 48 bits of the address, low first. ETH is all zero.
pub fn asset_limbs(asset: &Asset) -> [u64; 3] {
    let (top, rest) = asset.split_at(6);
    let (mid, low) = rest.split_at(7);
    [be(low), be(mid), be(top)]
}

fn be(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0u64, |acc, &b| acc.wrapping_shl(8) | u64::from(b))
}

/// A note as its holder keeps it. The blinding is secret: it is wiped on drop and
/// never printed.
#[derive(Clone, PartialEq, Eq, Zeroize, ZeroizeOnDrop)]
pub struct Note {
    /// The note's asset.
    pub asset: Asset,
    /// Its value in units of 10^9 base units.
    pub value: u64,
    /// The blinding of the owner tag, three lanes below p.
    pub r: Blind,
}

impl Note {
    /// The note's commitment under the public key `pk`.
    pub fn commitment(&self, pk: &Limbs) -> Word {
        hash::commit(&hash::tag(pk, &self.r), self.value, &self.asset)
    }
}

impl core::fmt::Debug for Note {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Note")
            .field("asset", &self.asset)
            .field("value", &self.value)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limbs_split_an_address_low_first_and_join_back() {
        let mut a = [0u8; 20];
        a[19] = 1;
        a[12] = 2;
        a[0] = 0x80;
        assert_eq!(asset_limbs(&a), [1, 2, 0x80 << 40]);
        assert_eq!(asset_limbs(&[0xff; 20]), [(1 << 56) - 1, (1 << 56) - 1, (1 << 48) - 1]);
        assert!(!is_token(&ETH) && is_token(&a));
    }
}
