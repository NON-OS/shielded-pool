// SPDX-License-Identifier: AGPL-3.0-or-later

//! The outgoing seal: the last 48 bytes of a record's notes block, the three
//! output values under the sender's seal key (`crate::keys::OutgoingKey`), so
//! the sender finds its change and its history from the chain alone.
//!
//! `ChaCha20-Poly1305(seal key, nonce 0^12, v0 || v1 || v2 || 0^8)`, each value
//! 8 bytes big-endian, then the 16-byte tag. A seal key is used for one
//! plaintext only, so the nonce is zero.

use nonos_seal::{open as aead_open, seal as aead_seal, NONCE_LEN};
use zeroize::Zeroize;

use crate::field::be8;

/// Bytes in an outgoing seal.
pub const SEAL: usize = 48;
const BODY: usize = 32;
const NONCE: [u8; NONCE_LEN] = [0u8; NONCE_LEN];

/// The seal of a transfer's three output values.
pub fn seal(key: &[u8; 32], values: &[u64; 3]) -> Option<[u8; SEAL]> {
    let mut body = [0u8; BODY];
    for (dst, v) in body.chunks_exact_mut(8).zip(values) {
        dst.copy_from_slice(&v.to_be_bytes());
    }
    let mut out = [0u8; SEAL];
    let wrote = aead_seal(key, &NONCE, b"", &body, &mut out);
    body.zeroize();
    (wrote == Ok(SEAL)).then_some(out)
}

/// The three output values, or None when the seal is not under this key.
pub fn open(key: &[u8; 32], sealed: &[u8]) -> Option<[u64; 3]> {
    let mut body = [0u8; BODY];
    if sealed.len() != SEAL || aead_open(key, &NONCE, b"", sealed, &mut body) != Ok(BODY) {
        return None;
    }
    let (values, pad) = body.split_at(24);
    let padded = pad.iter().all(|&b| b == 0);
    let mut out = [0u64; 3];
    for (v, chunk) in out.iter_mut().zip(values.chunks_exact(8)) {
        *v = u64::from_be_bytes(be8(chunk));
    }
    body.zeroize();
    padded.then_some(out)
}
