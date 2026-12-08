// SPDX-License-Identifier: AGPL-3.0-or-later

//! The outgoing key: how a sender finds its own change and history again from
//! the chain alone. The pool's reference (`contracts/`) fixes these
//! derivations, each HKDF-SHA256:
//!
//! - `ovk = HKDF(ikm nk as its 32-byte word, no salt, info "NONOS shield ovk v1")`;
//! - the two change blindings: `HKDF(ikm ovk, salt nf0 || nf1 || cm0, info
//!   "NONOS shield change v1")`, 48 bytes, each 8-byte big-endian lane reduced
//!   mod p, the first three the r of change output 1 and the last three that of
//!   change output 2;
//! - the seal key of a record: `HKDF(ikm ovk, salt the record's whole 272-byte
//!   header, info "NONOS shield seal v1")`.
//!
//! The header binds every output through cm0, cm1 and cm2, so a seal key repeats
//! only with the same outputs, that is, the same plaintext. Nothing a recipient
//! holds enters these derivations.

use hkdf::Hkdf;
use sha2::Sha256;
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

use crate::field::{be8, to_word, Blind, Limbs, Word, P};
use crate::record::HEADER;

/// The sender's outgoing key, wiped on drop.
#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct OutgoingKey([u8; 32]);

/// HKDF-SHA256 into a buffer wiped on drop: every output here is key material.
fn hkdf<const N: usize>(ikm: &[u8], salt: &[u8], info: &[u8]) -> Option<Zeroizing<[u8; N]>> {
    let salt = if salt.is_empty() { None } else { Some(salt) };
    let mut out = Zeroizing::new([0u8; N]);
    Hkdf::<Sha256>::new(salt, ikm).expand(info, out.as_mut_slice()).ok()?;
    Some(out)
}

impl OutgoingKey {
    /// The outgoing key of the holder of `nk`.
    pub fn from_nk(nk: &Limbs) -> Option<OutgoingKey> {
        let mut word = to_word(nk);
        let key = hkdf::<32>(&word, b"", b"NONOS shield ovk v1").map(|k| OutgoingKey(*k));
        word.zeroize();
        key
    }

    /// The key's bytes, for the vectors that pin it.
    pub fn bytes(&self) -> &[u8; 32] {
        &self.0
    }

    /// The blindings of a transfer's two change outputs.
    pub fn blindings(&self, nf0: &Word, nf1: &Word, cm0: &Word) -> Option<[Blind; 2]> {
        let mut salt = [0u8; 96];
        for (dst, src) in salt.chunks_exact_mut(32).zip([nf0, nf1, cm0]) {
            dst.copy_from_slice(src);
        }
        let okm = hkdf::<48>(&self.0, &salt, b"NONOS shield change v1")?;
        let mut out = [[0u64; 3]; 2];
        for (limb, chunk) in out.iter_mut().flatten().zip(okm.chunks_exact(8)) {
            *limb = u64::from_be_bytes(be8(chunk)).checked_rem(P)?;
        }
        Some(out)
    }

    /// The seal key of a record whose header is final, wiped on drop.
    pub fn seal_key(&self, header: &[u8; HEADER]) -> Option<Zeroizing<[u8; 32]>> {
        hkdf(&self.0, header, b"NONOS shield seal v1")
    }
}
