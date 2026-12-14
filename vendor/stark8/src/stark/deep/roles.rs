// NONOS Operating System (AGPL-3.0-or-later)

//! The DEEP coefficients by role (`super`): how many are drawn, which is
//! which, and a trace row summed against one set of them.

use crate::fp::Fp;
use crate::fp3::Fp3;
use alloc::vec::Vec;

/// How many coefficients DEEP draws: γ for each column, γ'' for each
/// chunk, δ, then γ' for each column when the set pairs them.
pub fn count(width: usize, chunks: usize, pairs: bool) -> usize {
    width + chunks + 1 + if pairs { width } else { 0 }
}

/// The coefficients by role: γ, γ'', δ and γ' (γ itself unless drawn).
pub(super) fn roles(g: &[Fp3], w: usize, chunks: usize) -> (&[Fp3], &[Fp3], Fp3, &[Fp3]) {
    let (g1, rest) = g.split_at(w.min(g.len()));
    let (g3, rest) = rest.split_at(chunks.min(rest.len()));
    let (delta, g2) = rest.split_first().map_or((Fp3::ZERO, &[][..]), |(d, r)| (*d, r));
    (g1, g3, delta, if g2.is_empty() { g1 } else { g2 })
}

/// A trace row summed against coefficients split by coordinate.
pub(super) fn sum(g: &[Vec<Fp>; 3], t: &[Fp]) -> Fp3 {
    Fp3::new(Fp::dot(&g[0], t), Fp::dot(&g[1], t), Fp::dot(&g[2], t))
}

