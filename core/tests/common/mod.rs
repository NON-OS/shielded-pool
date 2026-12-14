// SPDX-License-Identifier: AGPL-3.0-or-later

//! Shared helpers: the pinned vectors in `spec/vectors`, hex, and a wallet that
//! reads a fixed seed phrase.

#![allow(dead_code)]

use serde_json::Value;
use shielded_pool_core::keys::{Keys, Phrase};

/// A JSON vector file of `spec/vectors`.
pub fn vector(name: &str) -> Value {
    let path = format!("{}/../spec/vectors/{name}", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    serde_json::from_str(&text).unwrap()
}

/// A binary vector file of `spec/vectors`.
pub fn bytes(name: &str) -> Vec<u8> {
    std::fs::read(format!("{}/../spec/vectors/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

pub fn unhex(s: &str) -> Vec<u8> {
    let s = s.trim_start_matches("0x");
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
}

pub fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

pub fn arr<const N: usize>(s: &str) -> [u8; N] {
    unhex(s).try_into().unwrap()
}

/// A JSON number or decimal string as a u64.
pub fn num(v: &Value) -> u64 {
    v.as_u64().unwrap_or_else(|| v.as_str().unwrap().parse().unwrap())
}

pub fn nums(v: &Value) -> Vec<u64> {
    v.as_array().unwrap().iter().map(num).collect()
}

pub fn limbs(v: &Value) -> [u64; 4] {
    nums(v).try_into().unwrap()
}

/// A three-lane blinding.
pub fn blind(v: &Value) -> [u64; 3] {
    nums(v).try_into().unwrap()
}

/// The 20-byte address of three asset limbs (56, 56 and 48 bits, low first).
pub fn address(v: &Value) -> [u8; 20] {
    let [a0, a1, a2]: [u64; 3] = nums(v).try_into().unwrap();
    let a = u128::from(a0) | u128::from(a1) << 56;
    let mut out = [0u8; 20];
    out[..6].copy_from_slice(&a2.to_be_bytes()[2..]);
    out[6..].copy_from_slice(&a.to_be_bytes()[2..]);
    out
}

/// The keys of account 0 of a phrase.
pub fn keys(phrase: &str) -> Keys {
    let seed = Phrase::parse(phrase).unwrap().seed("").unwrap();
    Keys::from_seed(&seed, 0).unwrap()
}

pub const ALICE: &str = "abandon abandon abandon abandon abandon abandon abandon abandon abandon \
                         abandon abandon about";
pub const BOB: &str = "legal winner thank year wave sausage worth useful legal winner thank yellow";
pub const CAROL: &str = "zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo wrong";

/// The gas the withdrawal fixture was proved for: its payee binds these fields.
pub fn gas() -> shielded_pool_core::account::Gas {
    shielded_pool_core::account::Gas::withdrawal(8_000_000_000, 8_000_000_000)
}
