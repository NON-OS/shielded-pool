// NONOS Operating System (AGPL-3.0-or-later)

//! A digest of a secret, its sponge cleared after: the output is the first
//! four lanes of the state, so the state of a hashed seed holds the seed.

use super::{permute, permute_many, Keccak, RATE, WAYS};

impl Keccak {
    /// `finalize`, with every lane of the state zeroed before it drops.
    pub fn finalize_clear(mut self) -> [u8; 32] {
        self.state[self.pos / 8] ^= 0x01u64 << (8 * (self.pos % 8));
        self.state[(RATE - 1) / 8] ^= 0x80u64 << (8 * ((RATE - 1) % 8));
        permute(&mut self.state);
        let mut out = [0u8; 32];
        for (i, lane) in self.state[..4].iter().enumerate() {
            out[8 * i..8 * i + 8].copy_from_slice(&lane.to_le_bytes());
        }
        zero(&mut self.state);
        out
    }
}

/// Every word of `d` set to zero by volatile stores, which the compiler keeps.
fn zero<T: Copy + Default>(d: &mut [T]) {
    for x in d.iter_mut() {
        // SAFETY: `x` is a valid, exclusive element of `d`; a volatile
        // store keeps the clear from being dropped as dead.
        unsafe { core::ptr::write_volatile(x, T::default()) };
    }
}

/// One digest, through `finalize_clear` when `CLEAR`.
fn one<const CLEAR: bool>(m: &[u8]) -> [u8; 32] {
    let mut k = Keccak::default();
    k.update(m);
    if CLEAR {
        k.finalize_clear()
    } else {
        k.finalize()
    }
}

/// The body of `keccak256_many`; with `CLEAR` its lanes and padded blocks
/// are zeroed after each group. `CLEAR` is a constant, so the verifier
/// path, false, compiles without the clears.
pub(super) fn many<const CLEAR: bool>(msgs: &[&[u8]]) -> alloc::vec::Vec<[u8; 32]> {
    let mut out = alloc::vec::Vec::with_capacity(msgs.len());
    for group in msgs.chunks(WAYS) {
        let len = group[0].len();
        if group.len() < WAYS || group.iter().any(|m| m.len() != len) {
            out.extend(group.iter().map(|m| one::<CLEAR>(m)));
            continue;
        }
        let mut s = [[0u64; WAYS]; 25];
        let mut off = 0;
        // Whole blocks, then the last partial block with its padding.
        while len - off >= RATE {
            for (j, m) in group.iter().enumerate() {
                for i in 0..RATE / 8 {
                    let w = &m[off + 8 * i..off + 8 * i + 8];
                    s[i][j] ^= u64::from_le_bytes([w[0], w[1], w[2], w[3], w[4], w[5], w[6], w[7]]);
                }
            }
            permute_many(&mut s);
            off += RATE;
        }
        let rest = len - off;
        for (j, m) in group.iter().enumerate() {
            let mut block = [0u8; RATE];
            block[..rest].copy_from_slice(&m[off..]);
            block[rest] ^= 0x01;
            block[RATE - 1] ^= 0x80;
            for i in 0..RATE / 8 {
                let w = &block[8 * i..8 * i + 8];
                s[i][j] ^= u64::from_le_bytes([w[0], w[1], w[2], w[3], w[4], w[5], w[6], w[7]]);
            }
            if CLEAR {
                zero(&mut block);
            }
        }
        permute_many(&mut s);
        for j in 0..WAYS {
            let mut d = [0u8; 32];
            for i in 0..4 {
                d[8 * i..8 * i + 8].copy_from_slice(&s[i][j].to_le_bytes());
            }
            out.push(d);
        }
        if CLEAR {
            s.iter_mut().for_each(|lanes| zero(lanes));
        }
    }
    out
}


#[cfg(test)]
mod tests {
    use super::Keccak;

    #[test]
    fn finalize_clear_gives_the_digest_of_finalize() {
        for len in [0, 1, 32, 135, 136, 137, 300] {
            let data: alloc::vec::Vec<u8> = (0..len).map(|i| i as u8).collect();
            let (mut a, mut b) = (Keccak::default(), Keccak::default());
            a.update(&data);
            b.update(&data);
            assert_eq!(a.finalize(), b.finalize_clear(), "len {len}");
        }
    }

    #[test]
    fn many_clear_gives_the_digests_of_many() {
        for (count, len) in [(1, 45), (8, 45), (17, 45), (8, 0), (16, 136), (9, 300)] {
            let msgs: alloc::vec::Vec<alloc::vec::Vec<u8>> =
                (0..count).map(|m| (0..len).map(|i| (i * 7 + m) as u8).collect()).collect();
            let refs: alloc::vec::Vec<&[u8]> = msgs.iter().map(|m| m.as_slice()).collect();
            let want: alloc::vec::Vec<[u8; 32]> = refs.iter().map(|m| crate::keccak::keccak256(m)).collect();
            assert_eq!(crate::keccak::keccak256_many(&refs), want, "{count} x {len}");
            assert_eq!(crate::keccak::keccak256_many_clear(&refs), want, "{count} x {len}");
        }
    }
}
