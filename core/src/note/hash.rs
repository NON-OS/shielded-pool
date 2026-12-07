// SPDX-License-Identifier: AGPL-3.0-or-later

//! The hashes of the note scheme, exactly as the transfer statement proves them,
//! over Poseidon2 on Goldilocks (width 8, x^7). Keys and nullifiers are a tagged
//! sponge: lane 6 the tag, lane 7 the input length, chunks of four absorbed into
//! lanes 0..3. The owner tag and the commitment are one compression each,
//! `compress(l, r)`, the first four lanes of one permutation of `l || r`.
//!
//! | hash | definition |
//! |---|---|
//! | `nk = H_NK(sk)` | sponge, tag 4: the spend key |
//! | `pk = H_PK(nk)` | sponge, tag 5: the nullifier key |
//! | `t` | `compress(pk, [r0, r1, r2, 6])`: the public key and the three-lane blinding |
//! | `cm` | `compress(t, [v, a0, a1, a2 + 2^48])`: the owner tag, the value, the asset limbs |
//! | `nf = H_NF(nk, cm, position)` | sponge, tag 2: a spent note |
//! | `H_NF_DUMMY(seed, 0^5)` | sponge, tag 3: a dummy input |
//!
//! Lane 7 keeps the owner tag and the commitment apart: 6 for a tag, at least
//! 2^48 for a commitment. The pool computes `cm` itself for a public payment,
//! with the same compression.

use air8::shield::hash as statement;
use stark8::Fp;

use super::{asset_limbs, Asset};
use crate::field::{digest, from_word, limbs, to_word, Blind, Limbs, Word};

/// The nullifier key of a spend key.
pub fn nk(sk: &Limbs) -> Limbs {
    limbs(&statement::nk(&digest(sk)))
}

/// The public key of a nullifier key: what an address publishes.
pub fn pk(nk: &Limbs) -> Limbs {
    limbs(&statement::pk(&digest(nk)))
}

/// The owner tag of a note, `compress(pk, [r0, r1, r2, 6])`.
pub fn tag(pk: &Limbs, r: &Blind) -> Limbs {
    limbs(&statement::tag(&digest(pk), &r.map(Fp::new)))
}

/// The commitment of a note, `compress(t, [v, a0, a1, a2 + 2^48])`, as the pool
/// stores it.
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
