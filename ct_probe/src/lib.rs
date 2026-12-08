// SPDX-License-Identifier: AGPL-3.0-or-later

//! The secret paths of the key derivation (`nonos_hd`) and of a payment
//! open (`nonos_seal`), exported with inlining stopped at their edge so
//! `ci/ct_check.py` finds each in the compiled code (x86-64 and wasm32):
//! the scalar check and the sum mod n of a hardened BIP-32 step, the
//! BIP-39 word lookup, and the AEAD open with its tag compare.

#[cfg(target_arch = "wasm32")]
mod wasm;

use nonos_hd::bip32::{add_mod_n, is_valid_scalar};
use nonos_hd::bip39::word_index;

/// Whether `s` is a scalar in range.
#[no_mangle]
#[inline(never)]
pub extern "C" fn ct_is_valid_scalar(s: &[u8; 32]) -> bool {
    is_valid_scalar(s)
}

/// (a + b) mod n into `out`.
#[no_mangle]
#[inline(never)]
pub extern "C" fn ct_add_mod_n(a: &[u8; 32], b: &[u8; 32], out: &mut [u8; 32]) {
    *out = add_mod_n(a, b);
}

/// The index of the word in `w`, or -1.
#[no_mangle]
#[inline(never)]
pub extern "C" fn ct_word_index(w: &[u8; 8], len: usize) -> i32 {
    word_index(w.get(..len).unwrap_or(w)).map_or(-1, i32::from)
}

/// Opens 48 sealed bytes and their tag (`nonos_seal::open`, the AEAD of a
/// payment) into `out`: 0 opened, 1 refused.
#[no_mangle]
#[inline(never)]
pub extern "C" fn ct_open(
    key: &[u8; 32],
    aad: &[u8; 33],
    sealed: &[u8; 64],
    out: &mut [u8; 48],
) -> u32 {
    u32::from(nonos_seal::open(key, &[0u8; 12], aad, sealed, out).is_err())
}
