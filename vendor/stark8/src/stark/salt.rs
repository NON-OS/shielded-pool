// NONOS Operating System (AGPL-3.0-or-later)

//! Leaf salts, the zero-knowledge argument's cover for Merkle paths.

use crate::fp::{Fp, P};
use crate::keccak::Keccak;
use alloc::vec::Vec;

/// Leaf salts. Every Merkle leaf is H(s0 ‖ s1 ‖ row) with (s0, s1) uniform in
/// F_p², opened with its leaf, so an unopened sibling's digest is a hash of a
/// fresh secret and says nothing of its row (in the random-oracle model, a
/// uniform digest). Salts are a function of the prover's seed, the tree and
/// the index, so nothing stores them.
#[derive(Clone)]
pub struct Salts {
    pub(super) seed: [u8; 32],
}

/// The trees a proof salts: trace, composition, then FRI layer l at 2 + l.
pub const TRACE: u8 = 0;
pub const COMP: u8 = 1;
pub const FRI: u8 = 2;

impl Salts {
    pub fn new(entropy: &[u8]) -> Salts {
        let mut k = Keccak::default();
        k.update(b"NONOS-STARK8-SALT");
        k.update(entropy);
        Salts { seed: k.finalize_clear() }
    }

    /// `salt` of each leaf in `indices`: the first draws hashed eight at a
    /// time (`keccak256_many_clear`); a leaf whose first draw is rejected takes
    /// `salt`'s own path, so each salt is `salt`'s.
    pub fn salts(&self, tree: u8, indices: &[usize]) -> Vec<[Fp; 2]> {
        // Each message holds the seed: cleared on drop.
        let msgs = super::wiped::Wiped(indices
            .iter()
            .map(|&i| {
                let mut m = [0u8; 45];
                m[..32].copy_from_slice(&self.seed);
                m[32] = tree;
                m[33..41].copy_from_slice(&(i as u64).to_be_bytes());
                m
            })
            .collect::<Vec<[u8; 45]>>());
        let refs: Vec<&[u8]> = msgs.iter().map(|m| m.as_slice()).collect();
        crate::keccak::keccak256_many_clear(&refs)
            .iter()
            .zip(indices)
            .map(|(h, &i)| {
                let w = |k: usize| u64::from_be_bytes(h[8 * k..8 * k + 8].try_into().unwrap_or([0xFF; 8]));
                if w(0) < P && w(1) < P {
                    [Fp::new(w(0)), Fp::new(w(1))]
                } else {
                    self.salt(tree, i)
                }
            })
            .collect()
    }

    /// The salt of leaf `index` of tree `tree`, uniform by rejection.
    pub fn salt(&self, tree: u8, index: usize) -> [Fp; 2] {
        let mut out = [Fp::ZERO; 2];
        let (mut got, mut ctr) = (0, 0u32);
        while got < 2 {
            let mut k = Keccak::default();
            k.update(&self.seed);
            k.update(&[tree]);
            k.update(&(index as u64).to_be_bytes());
            k.update(&ctr.to_be_bytes());
            let h = k.finalize_clear();
            for w in h.as_chunks::<8>().0 {
                let v = u64::from_be_bytes(*w);
                if got < 2 && v < P {
                    out[got] = Fp::new(v);
                    got += 1;
                }
            }
            ctr += 1;
        }
        out
    }
}

/// A salted leaf's preimage: the salt, then the row.
pub fn salted(salt: &[Fp; 2], row: &[Fp]) -> Vec<Fp> {
    let mut v = Vec::with_capacity(row.len() + 2);
    v.extend_from_slice(salt);
    v.extend_from_slice(row);
    v
}

#[cfg(test)]
mod tests {
    use super::Salts;

    #[test]
    fn batched_salts_are_the_salts() {
        let s = Salts::new(b"salt test");
        for tree in 0..4u8 {
            let idx: alloc::vec::Vec<usize> = (0..1000).map(|i| i * 7 + tree as usize).collect();
            let want: alloc::vec::Vec<_> = idx.iter().map(|&i| s.salt(tree, i)).collect();
            assert_eq!(s.salts(tree, &idx), want);
        }
    }
}
