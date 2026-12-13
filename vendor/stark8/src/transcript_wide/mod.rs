// NONOS Operating System (AGPL-3.0-or-later)

//! The Fiat-Shamir transcript of Keccak35 proofs: a 35-byte chain.
//!
//! The state is a W digest (`hash::wide`), so two transcripts agree only
//! after a 280-bit collision. Absorbing sets `s ← W(s ‖ data)`. A draw is
//! `K(s ‖ counter ‖ 0x02)` and absorbs nothing; a grind of g bits is a nonce
//! n with `K(s ‖ n ‖ 0x03)` starting with g zero bits, checked with one hash
//! and absorbed. The last byte of every Keccak input names its use, so the
//! uses are independent oracles. Integers are big-endian, as an EVM reads
//! them; draws are exact, by rejection, as in `transcript.rs`.

use crate::fp::{Fp, P};
use crate::fp3::Fp3;
use crate::hash::wide::wide;
use crate::hash::Challenger;
use crate::keccak::keccak256;
use crate::merkle::Digest;
use alloc::vec::Vec;

mod grind;

#[derive(Clone)]
pub struct Wide {
    state: Digest,
    counter: u64,
}

impl Wide {
    pub fn state(&self) -> Digest {
        self.state
    }

    pub(crate) fn tagged(&self, n: u64, tag: u8) -> [u8; 32] {
        let mut m = Vec::with_capacity(44);
        m.extend_from_slice(&self.state);
        m.extend_from_slice(&n.to_be_bytes());
        m.push(tag);
        keccak256(&m)
    }

    fn squeeze(&mut self) -> [u8; 32] {
        let out = self.tagged(self.counter, 2);
        self.counter += 1;
        out
    }

    pub(crate) fn word(b: &[u8; 32], i: usize) -> u64 {
        u64::from_be_bytes(b[8 * i..8 * i + 8].try_into().unwrap_or([0xFF; 8]))
    }
}

impl Challenger for Wide {
    fn new(label: &[u8]) -> Self {
        let mut w = Wide {
            state: [0; 35],
            counter: 0,
        };
        w.absorb(label);
        w
    }
    fn absorb(&mut self, data: &[u8]) {
        let m: Vec<u8> = self.state.iter().chain(data).copied().collect();
        self.state = wide(&m);
        self.counter = 0;
    }
    fn absorb_digest(&mut self, d: &Digest) {
        self.absorb(d)
    }
    fn absorb_fp(&mut self, xs: &[Fp]) {
        self.absorb(&crate::merkle::leaf_bytes(xs))
    }
    fn absorb_fp3(&mut self, xs: &[Fp3]) {
        let b: Vec<u8> = xs
            .iter()
            .flat_map(|x| x.c)
            .flat_map(|c| c.value().to_be_bytes())
            .collect();
        self.absorb(&b)
    }
    fn draw_fp(&mut self) -> Fp {
        loop {
            let b = self.squeeze();
            if let Some(v) = (0..4).map(|i| Self::word(&b, i)).find(|&v| v < P) {
                return Fp::new(v);
            }
        }
    }
    fn draw_fp3(&mut self) -> Fp3 {
        loop {
            let b = self.squeeze();
            if (0..3).all(|i| Self::word(&b, i) < P) {
                let c = |i| Fp::new(Self::word(&b, i));
                return Fp3::new(c(0), c(1), c(2));
            }
        }
    }
    fn draw_index(&mut self, bits: u32) -> usize {
        let w = Self::word(&self.squeeze(), 0);
        usize::try_from(w & ((1u64 << bits.min(63)) - 1)).unwrap_or(usize::MAX)
    }
    fn grind(&mut self, bits: u32) -> u64 {
        #[cfg(feature = "std")]
        let nonce = crate::grind::smallest(|lo, hi| self.first_pass(lo, hi, bits));
        #[cfg(not(feature = "std"))]
        let nonce = (0u64..)
            .step_by(1 << 14)
            .find_map(|lo| self.first_pass(lo, lo + (1 << 14), bits))
            .unwrap_or(0);
        self.absorb(&nonce.to_be_bytes());
        nonce
    }
    fn check_grind(&mut self, nonce: u64, bits: u32) -> bool {
        let ok = bits <= 64 && self.pow_ok(nonce, bits);
        self.absorb(&nonce.to_be_bytes());
        ok
    }
}
