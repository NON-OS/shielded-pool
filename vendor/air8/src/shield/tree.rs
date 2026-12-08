// NONOS Operating System (AGPL-3.0-or-later)

//! Walking and building the note tree natively: a path's root, and a sparse
//! tree's paths, for the prover's witness and for tests.

use super::hash::{node, Digest};
use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use stark8::Fp;

/// (a, b) when the low bit of `bit` is 0, (b, a) when it is 1, with no
/// branch on it: each lane moves under a mask, so the time and the code
/// path are the same for either order (a position bit is secret).
#[inline(never)]
pub fn cswap(a: &Digest, b: &Digest, bit: u64) -> (Digest, Digest) {
    let mask = core::hint::black_box(0u64.wrapping_sub(bit & 1));
    let (mut l, mut r) = (*a, *b);
    for i in 0..4 {
        let t = (a[i].value() ^ b[i].value()) & mask;
        l[i] = Fp::new(a[i].value() ^ t);
        r[i] = Fp::new(b[i].value() ^ t);
    }
    (l, r)
}

/// `yes` when `bit` is set, else `no`, with no branch on it (`cswap`).
pub fn pick(bit: bool, yes: &Digest, no: &Digest) -> Digest {
    cswap(no, yes, u64::from(bit)).0
}

/// `yes` when `bit` is set, else `no`, under a mask: no branch on it.
pub fn pick_u64(bit: bool, yes: u64, no: u64) -> u64 {
    let mask = core::hint::black_box(0u64.wrapping_sub(u64::from(bit)));
    no ^ ((no ^ yes) & mask)
}

/// A walk from `leaf` at `index` up `siblings`.
pub fn walk(leaf: Digest, index: u64, siblings: &[Digest]) -> Digest {
    siblings.iter().enumerate().fold(leaf, |h, (l, s)| {
        let (a, b) = cswap(&h, s, index >> l);
        node(&a, &b)
    })
}

/// A sparse tree of height `h` over nodes at level `base` of the full tree
/// (0 for leaves), holding `leaves`, the rest empty: the path (siblings,
/// lowest first) of each leaf, and the root.
pub fn sparse(leaves: &[(u64, Digest)], h: usize, base: usize) -> (Vec<Vec<Digest>>, Digest) {
    let z = stark8::poseidon2::zeros(h + base)[base..].to_vec();
    let mut level: BTreeMap<u64, Digest> = leaves.iter().copied().collect();
    let mut paths = alloc::vec![Vec::new(); leaves.len()];
    for (l, zl) in z.iter().enumerate().take(h) {
        for (k, &(pos, _)) in leaves.iter().enumerate() {
            let i = pos >> l;
            paths[k].push(*level.get(&(i ^ 1)).unwrap_or(zl));
        }
        let mut up = BTreeMap::new();
        for &i in level.keys() {
            let (a, b) = (i & !1, i | 1);
            let get = |j| *level.get(&j).unwrap_or(zl);
            up.insert(i >> 1, node(&get(a), &get(b)));
        }
        level = up;
    }
    (paths, *level.get(&0).unwrap_or(&z[h]))
}
