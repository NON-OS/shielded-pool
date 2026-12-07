// SPDX-License-Identifier: AGPL-3.0-or-later

//! The note scheme's hashes, exactly as the transfer statement proves them: each
//! a tagged Poseidon2 sponge over Goldilocks (width 8, x^7), lane 6 the tag and
//! lane 7 the input length, chunks of four absorbed into lanes 0..3.
//!
//! | hash | tag | inputs |
//! |---|---|---|
//! | `nk = H_NK(sk)` | 4 | the spend key |
//! | `pk = H_PK(nk)` | 5 | the nullifier key |
//! | `t = H_T(pk, r)` | 6 | the public key and the blinding |
//! | `cm = H_CM(t, v, a0, a1, a2)` | 1 | the owner tag, the value, the asset limbs |
//! | `nf = H_NF(nk, cm, position)` | 2 | a spent note |
//! | `H_NF_DUMMY(seed, 0^5)` | 3 | a dummy input |
//!
//! The pool computes `cm` itself for a public payment, with the same sponge.

use air8::shield::hash as statement;
use stark8::Fp;

use super::{asset_limbs, Asset};
use crate::field::{digest, from_word, limbs, to_word, Limbs, Word};

/// The nullifier key of a spend key.
pub fn nk(sk: &Limbs) -> Limbs {
    limbs(&statement::nk(&digest(sk)))
}

/// The public key of a nullifier key: what an address publishes.
pub fn pk(nk: &Limbs) -> Limbs {
    limbs(&statement::pk(&digest(nk)))
}

/// A note's owner tag, `H_T(pk, r)`.
pub fn tag(pk: &Limbs, r: &Limbs) -> Limbs {
    limbs(&statement::tag(&digest(pk), &digest(r)))
}

/// A note's commitment, `H_CM(t, v, asset limbs)`, as the pool stores it.
pub fn commit(t: &Limbs, value: u64, asset: &Asset) -> Word {
    let a = asset_limbs(asset).map(Fp::new);
    to_word(&limbs(&statement::cm(&digest(t), value, &a)))
}

/// The nullifier of the note `cm` at leaf `position`, as the pool stores it.
pub fn nullifier(nk: &Limbs, cm: &Word, position: u64) -> Word {
    to_word(&limbs(&statement::nf(&digest(nk), &digest(&from_word(cm)), position)))
}

/// A dummy input's nullifier, from its random seed.
pub fn dummy_nullifier(seed: &Limbs) -> Word {
    to_word(&limbs(&statement::nf_dummy(&digest(seed))))
}
