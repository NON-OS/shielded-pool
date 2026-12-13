// NONOS Operating System (AGPL-3.0-or-later)

//! Keccak35: a 35-byte digest from two Keccak-256 calls, for commitments that
//! must bind past 128 bits.
//!
//! `W(x) = K(x ‖ 0x00) ‖ K(x ‖ 0x01)[..3]`. The two calls read inputs that
//! differ in their last byte, so they are two independent random oracles and
//! W is one with a 280-bit output: a collision costs about 2^140 calls. A
//! leaf is W of its salted row, each value a big-endian u64; a node is W of
//! the 35 bytes of each child in order. On the EVM a W is one `keccak256`, one
//! `mstore8` of the tag and a second `keccak256` over the same memory.

use super::Hash;
use crate::fp::Fp;
use crate::keccak::keccak256_many;
use crate::merkle::Digest;
use alloc::vec::Vec;

mod lanes;
pub use lanes::wide_lanes_many;

pub struct Keccak35;

/// The digest of the two halves.
pub fn join(lo: &[u8; 32], hi: &[u8; 32]) -> Digest {
    let mut d = [0u8; 35];
    d[..32].copy_from_slice(lo);
    d[32..].copy_from_slice(&hi[..3]);
    d
}

/// W of each message, eight a permutation.
pub fn wide_many(msgs: &[&[u8]]) -> Vec<Digest> {
    let tagged = |t: u8| -> Vec<Vec<u8>> {
        msgs.iter()
            .map(|m| m.iter().copied().chain([t]).collect())
            .collect()
    };
    let (a, b) = (tagged(0), tagged(1));
    let ra: Vec<&[u8]> = a.iter().map(|m| m.as_slice()).collect();
    let rb: Vec<&[u8]> = b.iter().map(|m| m.as_slice()).collect();
    let (lo, hi) = (keccak256_many(&ra), keccak256_many(&rb));
    lo.iter().zip(&hi).map(|(l, h)| join(l, h)).collect()
}

/// W of one message.
pub fn wide(m: &[u8]) -> Digest {
    wide_many(&[m])[0]
}

impl Hash for Keccak35 {
    type Challenger = crate::transcript_wide::Wide;
    const DIGEST_BYTES: usize = 35;
    fn leaf(row: &[Fp]) -> Digest {
        wide(&crate::merkle::leaf_bytes(row))
    }
    fn node(children: &[Digest]) -> Digest {
        wide(children.as_flattened())
    }
    fn leaves(rows: &[&[Fp]]) -> Vec<Digest> {
        let w = rows.first().map_or(0, |r| r.len());
        if rows.iter().any(|r| r.len() != w) {
            return rows.iter().map(|r| Self::leaf(r)).collect();
        }
        wide_lanes_many(rows.len(), w, |m, i| rows[m][i].value().swap_bytes())
    }
    fn salted_leaves<'a>(
        salts: &[[Fp; 2]],
        width: usize,
        row: &dyn Fn(usize) -> &'a [Fp],
    ) -> Vec<Digest> {
        wide_lanes_many(salts.len(), width + 2, |m, w| {
            let v = if w < 2 { salts[m][w] } else { row(m)[w - 2] };
            v.value().swap_bytes()
        })
    }
    fn nodes(children: &[Digest], w: usize) -> Vec<Digest> {
        let msgs: Vec<&[u8]> = children.chunks(w).map(|g| g.as_flattened()).collect();
        wide_many(&msgs)
    }
}
