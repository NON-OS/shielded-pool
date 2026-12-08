// SPDX-License-Identifier: AGPL-3.0-or-later

//! A built transfer as NPW1 (`air8::shield::input`), the bytes the browser
//! prover (`np_prove_witness`) and the shield device API (`shield_kit`)
//! take. The roots it names are the ones its public words carry, R_MEM and
//! R_OLD, so a prover refuses it, before any proving, if a path or the key
//! does not rebuild them.

use super::Built;
use crate::field::{from_word, Word};
use air8::shield::check::wipe;
use air8::shield::encode::encode;
use air8::shield::hash::Digest;
use air8::shield::input::Transfer;
use air8::shield::layout::public::{R_MEM, R_OLD};
use stark8::Fp;

/// The four words at `at` of `words` as a digest, if they are there.
fn digest(words: &[u64], at: usize) -> Option<Digest> {
    let w = words.get(at..at.checked_add(4)?)?;
    let mut d = [Fp::ZERO; 4];
    d.iter_mut().zip(w).for_each(|(x, &v)| *x = Fp::new(v));
    Some(d)
}

impl Built {
    /// The transfer as NPW1, naming `spent` (nullifiers the caller knows are
    /// spent; a prover refuses an input among them). The bytes carry the
    /// spending key and every blinding: the caller zeroes them when done.
    /// The copy of the witness made to write them is wiped here.
    pub fn npw(&self, spent: &[Word]) -> Option<Vec<u8>> {
        let mut t = Transfer {
            w: self.witness.clone(),
            root: digest(&self.words, R_MEM)?,
            root_old: digest(&self.words, R_OLD)?,
            spent: spent.iter().map(|w| from_word(w).map(Fp::new)).collect(),
        };
        let bytes = encode(&t);
        wipe(&mut t.w);
        Some(bytes)
    }
}
