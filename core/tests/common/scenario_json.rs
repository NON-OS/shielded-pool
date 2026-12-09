// SPDX-License-Identifier: AGPL-3.0-or-later

//! The text parts of the pinned settlements (`scenario.rs`): the notes block,
//! hex and address parsing, and the `settle.json` the pool tests read.

use shielded_pool_core::field::Limbs;
use shielded_pool_core::record::Record;
use stark8::keccak::keccak256;

/// The 1,234-byte notes block both fixtures carry: a keccak chain.
pub fn notes() -> Vec<u8> {
    let mut out = Vec::new();
    let mut h = keccak256(b"v4 settle fixture notes");
    while out.len() < 1234 {
        out.extend_from_slice(&h);
        h = keccak256(&h);
    }
    out.truncate(1234);
    out
}

pub fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

pub fn bytes20(s: &str) -> [u8; 20] {
    let v: Vec<u8> =
        (0..40).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect();
    v.try_into().unwrap()
}

pub fn list(xs: &[u64]) -> String {
    xs.iter().map(u64::to_string).collect::<Vec<_>>().join(", ")
}

/// The `settle.json` the pool tests read: the pool, the payee, the count and
/// root index of the record, the payments made with `pay` before it, in queue
/// order, the notes block and the 80 words.
pub fn settle_json(
    pool: &str,
    payee: &str,
    rec: &Record,
    pays: &[(Limbs, u64)],
    w: &[u64],
) -> String {
    let pays = pays.iter().map(|(t, u)| format!("{{\"t\": [{}], \"units\": {u}}}", list(t)));
    format!(
        "{{\n  \"chain_id\": 1,\n  \"pool\": \"{pool}\",\n  \"payee\": \"{payee}\",\n  \
         \"count\": {},\n  \"root_index\": {},\n  \"pays\": [{}],\n  \"notes\": \"{}\",\n  \
         \"words\": [{}]\n}}\n",
        rec.insert_index,
        rec.root_index,
        pays.collect::<Vec<_>>().join(", "),
        hex(&rec.notes),
        list(w)
    )
}
