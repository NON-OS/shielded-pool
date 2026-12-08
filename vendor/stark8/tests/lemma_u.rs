// NONOS Operating System (AGPL-3.0-or-later)

//! The code side of Lemma U (`lean/Shield/LemmaU/Values.lean`,
//! `lemma_u_values`): with s points and c cubic factors the masks reach
//! every value exactly when the random rows number s + 3c or more. A
//! column shows s = 2q values in F_p (q opened, q through the composition)
//! and T(z), T(gz) in F_p^3, so c = 2; T1 must carry at least 2q + 6 rows.

use stark8::fp::P;
use stark8::stark::domain::SHIFT;
use stark8::stark::{zk, FORMAT8, T1};
use stark8::Fp;

/// s + 3c, the degree of the product of the factors Lemma U counts.
fn lemma_u_degree(queries: usize) -> usize {
    let (s, c) = (2 * queries, 2);
    s + 3 * c
}

#[test]
fn t1_margin_covers_the_lemma_u_degree() {
    let rows = zk::rows(T1.queries, T1.zk_margin);
    assert!(rows >= lemma_u_degree(T1.queries), "{rows} random rows");
    assert_eq!(rows, 2 * 23 + 7);
}

#[test]
fn format_8_margin_is_below_it() {
    // docs/04: format 8 keeps 2q + 2, so its proofs are not zero knowledge.
    assert!(zk::rows(FORMAT8.queries, FORMAT8.zk_margin) < lemma_u_degree(FORMAT8.queries));
}

#[test]
fn the_shift_is_outside_every_power_of_two_subgroup() {
    // 2^32 is the largest power of two dividing p - 1, so s^(2^32) != 1 puts
    // s outside every subgroup of order 2^k: L = s<w_L> never meets H, and
    // Z_(H\R), whose roots lie in H, has no root among the points of L.
    assert_eq!((P - 1) >> 32 & 1, 1);
    assert_ne!(SHIFT.pow(1 << 32), Fp::ONE);
}
