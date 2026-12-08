// NONOS Operating System (AGPL-3.0-or-later)

//! The buffers `prove_with` clears on drop: each kind is all zero after
//! `Scrub::scrub`, and a `Wiped` reads through to what it holds.

use stark8::fp::Fp;
use stark8::fp3::Fp3;
use stark8::stark::rows::Lde;
use stark8::stark::wiped::{Scrub, Wiped};

#[test]
fn every_buffer_kind_is_zero_after_scrub() {
    let v = |k: u64| Fp::new(k * 7 + 1);
    let mut cols: Vec<Vec<Fp>> = (0..3).map(|c| (0..64).map(|k| v(c * 64 + k)).collect()).collect();
    let mut lde = Lde { width: 3, cosets: cols.clone() };
    let mut h: Vec<Fp3> = (0..64).map(|k| Fp3::from_base(v(k))).collect();
    let mut chunks = vec![h.clone(), h.clone()];
    cols.scrub();
    lde.scrub();
    h.scrub();
    chunks.scrub();
    assert!(cols.iter().chain(&lde.cosets).flatten().all(|x| *x == Fp::ZERO));
    assert!(h.iter().chain(chunks.iter().flatten()).all(|x| *x == Fp3::ZERO));
}

#[test]
fn a_wiped_buffer_reads_through() {
    let mut w = Wiped(vec![vec![Fp::ONE; 4]; 2]);
    w[1][2] = Fp::new(9);
    assert_eq!((w.len(), w[1][2], w[0][0]), (2, Fp::new(9), Fp::ONE));
}
