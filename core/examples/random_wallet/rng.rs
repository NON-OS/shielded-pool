// SPDX-License-Identifier: AGPL-3.0-or-later

//! The random source of `random_wallet`: shapes, values and keys from a seed.

use shielded_pool_core::keys::Keys;
use zeroize::Zeroizing;

/// splitmix64, so a seed gives the same shapes and values everywhere.
pub struct Rng(pub u64);

impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// A value in 1..=n (n at least 1).
    pub fn upto(&mut self, n: u64) -> u64 {
        let wide = u128::from(self.next()).wrapping_mul(u128::from(n.max(1)));
        u64::try_from(wide >> 64).unwrap_or(0).saturating_add(1)
    }

    pub fn keys(&mut self) -> Result<Keys, String> {
        let sk = Zeroizing::new([0; 4].map(|_: u64| self.next() >> 1));
        let seed = Zeroizing::new([0u8; 32].map(|_| self.next().to_le_bytes()[0]));
        Keys::from_parts(sk, &seed).map_err(|e| format!("{e:?}"))
    }
}
