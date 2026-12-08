// SPDX-License-Identifier: AGPL-3.0-or-later

//! The note tree as a wallet rebuilds it from the chain.
//!
//! Poseidon2 over Goldilocks, binary over 4-limb digests, height [`DEPTH`]:
//! `node(l, r)` is the first four lanes of `perm(l || r)` and the empty leaf is
//! `[0, 0, 0, 0]`. Transfer n, n being the pool's count when it settles, inserts
//! the 8-leaf subtree `[q0, q1, q2, q3, cm0, cm1, cm2, 0]` at leaves 8n to
//! 8n + 7: the queued leaves it takes (zero past the last), then its three
//! outputs. `root_n`, the root after n transfers, is what the pool keeps in its
//! ring, and `root_0` is [`empty_root`].
//!
//! [`DEPTH`] and [`SUB_HEIGHT`] are those of the transfer statement the pool
//! verifies (`air8::shield::layout`), so the tree a wallet proves against is
//! the one the proof checks; every bound below follows from them, and
//! `tests/vectors.rs` holds them to `contracts/src/tree.vy`.
//!
//! The wallet keeps the root of every subtree and every interior node above
//! them, [`INSERT_DEPTH`] hashes an insert, and the eight leaves only of the
//! subtrees it holds a note in: a path needs the leaves of its subtree and
//! nothing else below the subtrees.

use std::collections::BTreeMap;

use air8::shield::hash::{node, Digest};
use stark8::poseidon2::zeros;

use crate::field::{digest, from_word, limbs, to_word, Limbs, Word};

/// The height of the tree: that of the transfer statement.
pub const DEPTH: usize = air8::shield::layout::DEPTH;
/// The height of the subtree each transfer inserts: that of the statement.
pub const SUB_HEIGHT: usize = air8::shield::layout::SUB_HEIGHT;
/// Leaves in a subtree.
pub const LEAVES: usize = 1 << SUB_HEIGHT;
/// Levels above the subtrees.
pub const INSERT_DEPTH: usize = DEPTH - SUB_HEIGHT;
/// Subtrees in the tree: every subtree index, and so every transfer count, is
/// below it.
pub const SUBTREES: u64 = 1 << INSERT_DEPTH;

/// The root of the empty tree, `ZEROS[DEPTH]`: the `EMPTY_ROOT` of the pool.
pub fn empty_root() -> Word {
    Tree::default().root()
}

/// The note tree.
#[derive(Clone)]
pub struct Tree {
    /// `zeros[h]`: the empty node at height h.
    zeros: Vec<Digest>,
    /// `levels[l][i]`: node i at height `SUB_HEIGHT + l`; level 0 holds the subtree roots.
    levels: Vec<Vec<Digest>>,
    /// The leaves of the subtrees kept for paths.
    kept: BTreeMap<u64, [Digest; LEAVES]>,
}

impl Default for Tree {
    fn default() -> Tree {
        Tree {
            zeros: zeros(DEPTH),
            levels: vec![Vec::new(); INSERT_DEPTH + 1],
            kept: BTreeMap::new(),
        }
    }
}

impl core::fmt::Debug for Tree {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Tree").field("count", &self.count()).finish_non_exhaustive()
    }
}

fn zero(zeros: &[Digest], h: usize) -> Digest {
    zeros.get(h).copied().unwrap_or_default()
}

/// The level above `level`: each pair's node.
fn up(level: &[Digest]) -> Vec<Digest> {
    level.chunks_exact(2).filter_map(|p| p.first().zip(p.last()).map(|(l, r)| node(l, r))).collect()
}

/// The root of eight leaves.
fn sub_root(leaves: &[Digest; LEAVES]) -> Digest {
    let mut level: Vec<Digest> = leaves.to_vec();
    while level.len() > 1 {
        level = up(&level);
    }
    level.first().copied().unwrap_or_default()
}

/// The key of the one subtree slot written for an insert that is not kept.
const SCRATCH: u64 = u64::MAX;

impl Tree {
    /// Transfers inserted so far: the pool's count.
    pub fn count(&self) -> u64 {
        self.levels.first().map_or(0, |l| u64::try_from(l.len()).unwrap_or(u64::MAX))
    }

    /// The current root.
    pub fn root(&self) -> Word {
        let top = self.levels.get(INSERT_DEPTH).and_then(|l| l.first().copied());
        to_word(&limbs(&top.unwrap_or_else(|| zero(&self.zeros, DEPTH))))
    }

    /// Inserts the next transfer's subtree, keeping its leaves when `keep` is set,
    /// and returns the new root. None when the tree is full.
    pub fn insert(&mut self, leaves: &[Word; LEAVES], keep: bool) -> Option<Word> {
        let n = self.count();
        if n >= SUBTREES {
            return None;
        }
        let leaves = leaves.map(|w| digest(&from_word(&w)));
        let mut h = sub_root(&leaves);
        let mut i = n;
        for l in 0..=INSERT_DEPTH {
            let level = self.levels.get_mut(l)?;
            let at = usize::try_from(i).ok()?;
            match level.get_mut(at) {
                Some(slot) => *slot = h,
                None => level.push(h),
            }
            let left = level.get(at & !1).copied()?;
            let right = level
                .get(at | 1)
                .copied()
                .unwrap_or_else(|| zero(&self.zeros, SUB_HEIGHT.saturating_add(l)));
            h = node(&left, &right);
            i >>= 1;
        }
        // One write a subtree, kept or not: at its index when kept, else at a
        // scratch key no subtree has, chosen under a mask, so the time of an
        // insert does not say whether the wallet keeps it.
        let m = u64::from(keep).wrapping_neg();
        self.kept.insert((n & m) | (SCRATCH & !m), leaves);
        Some(self.root())
    }

    /// The siblings above subtree `g`, lowest first: [`INSERT_DEPTH`] of them.
    fn above(&self, g: u64) -> Vec<Limbs> {
        (0..INSERT_DEPTH)
            .map(|l| {
                let sib = usize::try_from((g >> l) ^ 1).ok();
                let level = self.levels.get(l);
                let got = sib.and_then(|s| level.and_then(|v| v.get(s)).copied());
                limbs(&got.unwrap_or_else(|| zero(&self.zeros, SUB_HEIGHT.saturating_add(l))))
            })
            .collect()
    }

    /// The [`DEPTH`] siblings of the leaf at `position`, lowest first; None for a leaf
    /// whose subtree is not kept.
    pub fn path(&self, position: u64) -> Option<Vec<Limbs>> {
        let g = position >> SUB_HEIGHT;
        let mut level: Vec<Digest> = self.kept.get(&g)?.to_vec();
        let mut j = usize::try_from(position).ok()? & (LEAVES - 1);
        let mut out = Vec::with_capacity(DEPTH);
        while level.len() > 1 {
            out.push(limbs(level.get(j ^ 1)?));
            level = up(&level);
            j >>= 1;
        }
        out.extend(self.above(g));
        Some(out)
    }

    /// The [`INSERT_DEPTH`] siblings above the subtree of the next transfer, as
    /// the insert proves them.
    pub fn insert_siblings(&self) -> Vec<Limbs> {
        self.above(self.count())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use air8::shield::tree::walk;

    fn leaf(i: u64) -> Word {
        to_word(&[i, i + 1, i + 2, i + 3])
    }

    #[test]
    fn every_kept_path_walks_to_the_root_and_inserts_walk_from_the_empty_slot() {
        let mut tree = Tree::default();
        let empty = zeros(SUB_HEIGHT)[SUB_HEIGHT];
        for n in 0..11u64 {
            let leaves: [Word; LEAVES] = core::array::from_fn(|j| leaf(8 * n + j as u64 + 1));
            let sib: Vec<Digest> = tree.insert_siblings().iter().map(digest).collect();
            assert_eq!(to_word(&limbs(&walk(empty, n, &sib))), tree.root());
            let root = tree.insert(&leaves, n % 3 == 0).unwrap();
            assert_eq!(
                to_word(&limbs(&walk(sub_root(&leaves.map(|w| digest(&from_word(&w)))), n, &sib))),
                root
            );
        }
        for pos in 0..88u64 {
            let kept = (pos / 8) % 3 == 0;
            let path = tree.path(pos);
            assert_eq!(path.is_some(), kept);
            if let Some(path) = path {
                let sib: Vec<Digest> = path.iter().map(digest).collect();
                let at = digest(&from_word(&leaf(pos + 1)));
                assert_eq!(to_word(&limbs(&walk(at, pos, &sib))), tree.root());
            }
        }
        assert_eq!(tree.count(), 11);
    }
}
