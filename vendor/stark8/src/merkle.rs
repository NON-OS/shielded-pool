// NONOS Operating System (AGPL-3.0-or-later)

//! A Keccak-256 Merkle tree over 2^d leaf digests.
//!
//! A leaf is the Keccak-256 of its row's bytes, each value a big-endian u64:
//! every committed column's value at one point, so one opening proves a whole
//! row. A node is the Keccak-256 of its children's digests, two or four of
//! them as the parameter set says. The depth is fixed by the parameter set and
//! known to the verifier before it reads a path, so a node and a leaf are never
//! read at the same height. A digest is 35 bytes (`hash::wide` fills them);
//! here Keccak-256 fills 32, the rest zero, and a node reads 32 a child.

use crate::fp::Fp;
use crate::keccak::Keccak;
use alloc::vec::Vec;

pub type Digest = [u8; 35];

/// A 32-byte hash as a digest, its last three bytes zero.
pub fn wide(h: [u8; 32]) -> Digest {
    core::array::from_fn(|i| if i < 32 { h[i] } else { 0 })
}

/// Hash a row of base-field values as the leaf of its point.
pub fn leaf(row: &[Fp]) -> Digest {
    let mut k = Keccak::default();
    row.iter().for_each(|v| k.update(&v.value().to_be_bytes()));
    wide(k.finalize())
}

/// The bytes `leaf` hashes: each value big-endian.
pub fn leaf_bytes(row: &[Fp]) -> Vec<u8> {
    row.iter().flat_map(|v| v.value().to_be_bytes()).collect()
}

/// `leaf` of each row, eight a permutation.
pub fn leaves(rows: &[&[Fp]]) -> Vec<Digest> {
    let bytes: Vec<Vec<u8>> = rows.iter().map(|r| leaf_bytes(r)).collect();
    let refs: Vec<&[u8]> = bytes.iter().map(|b| b.as_slice()).collect();
    crate::keccak::keccak256_many(&refs).into_iter().map(wide).collect()
}

/// `leaf` of each salted row `salts[k] ‖ row(k)`, eight a permutation, each
/// value absorbed straight from the row: a big-endian value is the lane its
/// bytes reversed.
pub fn salted_leaves<'a>(salts: &[[Fp; 2]], width: usize, row: &dyn Fn(usize) -> &'a [Fp]) -> Vec<Digest> {
    crate::keccak::keccak256_lanes_many(salts.len(), width + 2, |m, w| {
        let v = if w < 2 { salts[m][w] } else { row(m)[w - 2] };
        v.value().swap_bytes()
    }).into_iter().map(wide).collect()
}

/// `node` of each run of `w` children, eight a permutation.
pub fn nodes(children: &[Digest], w: usize) -> Vec<Digest> {
    let flat: Vec<u8> = children.iter().flat_map(|c| c[..32].iter().copied()).collect();
    let bytes: Vec<&[u8]> = flat.chunks(32 * w).collect();
    crate::keccak::keccak256_many(&bytes).into_iter().map(wide).collect()
}

/// Hash a group of children into their parent: Keccak-256 of their digests
/// in order. Two children give the binary node.
pub fn node(children: &[Digest]) -> Digest {
    let mut k = Keccak::default();
    children.iter().for_each(|c| k.update(&c[..32]));
    wide(k.finalize())
}

/// The bits each level of a tree over 2^log_n leaves consumes at arity
/// 2^log_arity: log_arity at every level but the top, which takes the rest.
fn level_bits(log_n: u32, log_arity: u32) -> impl Iterator<Item = u32> {
    let a = log_arity.max(1);
    (0..log_n.div_ceil(a)).map(move |l| a.min(log_n - l * a))
}

/// The digests a path holds: each level's other siblings.
pub fn path_len(log_n: u32, log_arity: u32) -> usize {
    level_bits(log_n, log_arity)
        .map(|b| (1usize << b) - 1)
        .sum()
}

/// Every level from the leaves (level 0) to the root.
pub struct Tree {
    levels: Vec<Vec<Digest>>,
    log_n: u32,
    log_arity: u32,
}

impl Tree {
    /// Build from the leaf digests, 2^d of them, grouping 2^log_arity
    /// children a node (the top level takes what is left).
    pub fn new(leaves: Vec<Digest>, log_arity: u32) -> Tree {
        Tree::new_with(leaves, log_arity, nodes)
    }

    /// `new` with another hash's nodes: `nodes(children, w)` is the parent of
    /// each run of w children.
    pub fn new_with(
        leaves: Vec<Digest>,
        log_arity: u32,
        nodes: fn(&[Digest], usize) -> Vec<Digest>,
    ) -> Tree {
        assert!(leaves.len().is_power_of_two(), "a tree has 2^d leaves");
        let log_n = leaves.len().trailing_zeros();
        let mut levels = alloc::vec![leaves];
        for b in level_bits(log_n, log_arity) {
            // A level's parents in blocks of 4096, the blocks in parallel
            // (`crate::par`); the digests are the same in any order.
            let prev = &levels[levels.len() - 1];
            let (w, m) = (1usize << b, prev.len() >> b);
            let up: Vec<Digest> = crate::par::map(m.div_ceil(4096), |i| {
                nodes(&prev[i * 4096 * w..((i + 1) * 4096).min(m) * w], w)
            })
            .into_iter()
            .flatten()
            .collect();
            levels.push(up);
        }
        Tree {
            levels,
            log_n,
            log_arity: log_arity.max(1),
        }
    }

    pub fn root(&self) -> Digest {
        self.levels[self.levels.len() - 1][0]
    }

    /// The digests of level `l`, the leaves at 0.
    pub fn level(&self, l: usize) -> &[Digest] {
        &self.levels[l]
    }

    pub fn log_n(&self) -> u32 {
        self.log_n
    }

    pub fn log_arity(&self) -> u32 {
        self.log_arity
    }

    /// Each level's other siblings from leaf `i` up, in group order.
    pub fn path(&self, mut i: usize) -> Vec<Digest> {
        let mut p = Vec::with_capacity(path_len(self.log_n, self.log_arity));
        for (level, b) in self
            .levels
            .iter()
            .zip(level_bits(self.log_n, self.log_arity))
        {
            let start = (i >> b) << b;
            p.extend(
                (start..start + (1 << b))
                    .filter(|&j| j != i)
                    .map(|j| level[j]),
            );
            i >>= b;
        }
        p
    }
}

/// Whether `leaf` sits at index `i` of a tree over 2^log_n leaves under
/// `root`, by `path`. A path of the wrong length, or an index beyond the
/// tree, is refused.
pub fn verify(
    root: &Digest,
    i: usize,
    leaf: Digest,
    path: &[Digest],
    log_n: u32,
    log_arity: u32,
) -> bool {
    verify_with(root, i, leaf, path, log_n, log_arity, node)
}

/// `verify` with another hash's node.
pub fn verify_with(
    root: &Digest,
    mut i: usize,
    leaf: Digest,
    path: &[Digest],
    log_n: u32,
    log_arity: u32,
    node: fn(&[Digest]) -> Digest,
) -> bool {
    if log_n >= usize::BITS || i >> log_n != 0 || path.len() != path_len(log_n, log_arity) {
        return false;
    }
    let (mut h, mut rest) = (leaf, path);
    for b in level_bits(log_n, log_arity) {
        let g = 1usize << b;
        let (sib, tail) = rest.split_at(g - 1);
        let own = i & (g - 1);
        let mut group = Vec::with_capacity(g);
        group.extend_from_slice(&sib[..own]);
        group.push(h);
        group.extend_from_slice(&sib[own..]);
        h = node(&group);
        (rest, i) = (tail, i >> b);
    }
    h == *root
}
