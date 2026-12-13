// NONOS Operating System (AGPL-3.0-or-later)

//! The grind of the wide transcript: the nonce search, eight a permutation,
//! and its one-hash check.

use super::Wide;
use crate::keccak::{permute_many, WAYS};

impl Wide {
    /// The least nonce in `lo..hi` that passes a `bits`-bit grind, eight a
    /// permutation. `s ‖ n ‖ 0x03` is 44 bytes, one block: lanes 0 to 3 the
    /// first 32 bytes of the state, lane 4 its last three and the first
    /// five of the nonce, lane 5 the last three of the nonce, the tag and the padding 0x01.
    pub fn first_pass(&self, lo: u64, hi: u64, bits: u32) -> Option<u64> {
        if bits == 0 {
            return (lo < hi).then_some(lo);
        }
        let s8 = |i: usize| self.state[i];
        let mut base = lo;
        while base < hi {
            let mut s = [[0u64; WAYS]; 25];
            for (i, row) in s.iter_mut().take(4).enumerate() {
                *row =
                    [u64::from_le_bytes(self.state[8 * i..8 * i + 8].try_into().unwrap_or([0; 8]));
                        WAYS];
            }
            let (l4, l5) = s.split_at_mut(5);
            for (j, (a, b)) in l4[4].iter_mut().zip(l5[0].iter_mut()).enumerate() {
                let n = (base + j as u64).to_be_bytes();
                *a = u64::from_le_bytes([s8(32), s8(33), s8(34), n[0], n[1], n[2], n[3], n[4]]);
                *b = u64::from_le_bytes([n[5], n[6], n[7], 3, 1, 0, 0, 0]);
            }
            s[16] = [0x80u64 << 56; WAYS];
            permute_many(&mut s);
            for (j, w) in s[0].iter().enumerate() {
                let n = base + j as u64;
                if n < hi && w.swap_bytes().leading_zeros() >= bits {
                    return Some(n);
                }
            }
            base += WAYS as u64;
        }
        None
    }

    pub fn pow_ok(&self, nonce: u64, bits: u32) -> bool {
        bits == 0 || Self::word(&self.tagged(nonce, 3), 0).leading_zeros() >= bits
    }
}
