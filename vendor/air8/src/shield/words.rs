// NONOS Operating System (AGPL-3.0-or-later)

//! The word reader of NPW1 (`input`): little-endian u64 words, each below p.

use super::hash::Digest;
use alloc::vec::Vec;
use stark8::Fp;

pub(crate) struct Words<'a>(pub(crate) &'a [u8]);

impl Words<'_> {
    /// The next word, if one is left and it is below p.
    pub(crate) fn u(&mut self) -> Option<u64> {
        let (h, t) = self.0.split_first_chunk::<8>()?;
        self.0 = t;
        Some(u64::from_le_bytes(*h)).filter(|&x| x < stark8::fp::P)
    }

    /// The next word as a count or an index, if it fits a `usize` on this
    /// target: on wasm32 a cast would keep its low 32 bits, so 2^32 + k would
    /// read as k there and be refused on a 64-bit host.
    pub(crate) fn n(&mut self) -> Option<usize> {
        usize::try_from(self.u()?).ok()
    }

    /// The next N words into `a`, in place, so no copy of them is left
    /// elsewhere; false at the first word missing or not below p.
    pub(crate) fn read<const N: usize>(&mut self, a: &mut [Fp; N]) -> bool {
        for x in a.iter_mut() {
            match self.u() {
                Some(v) => *x = Fp::new(v),
                None => return false,
            }
        }
        true
    }

    pub(crate) fn digests(&mut self, n: usize) -> Option<Vec<Digest>> {
        (0..n)
            .map(|_| {
                let mut d = [Fp::ZERO; 4];
                self.read(&mut d).then_some(d)
            })
            .collect()
    }
}
