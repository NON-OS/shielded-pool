// NONOS Operating System (AGPL-3.0-or-later)

//! A digest of a secret, its sponge cleared after: the output is the first
//! four lanes of the state, so the state of a hashed seed holds the seed.

use super::{permute, Keccak, RATE};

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
        for lane in self.state.iter_mut() {
            // SAFETY: `lane` is a valid, exclusive u64 of this state; a
            // volatile store keeps the clear from being dropped as dead.
            unsafe { core::ptr::write_volatile(lane, 0) };
        }
        out
    }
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
}
