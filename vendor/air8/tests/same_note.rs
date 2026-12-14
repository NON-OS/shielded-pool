// NONOS Operating System (AGPL-3.0-or-later)

//! A transfer whose two nullifiers are equal spends one note as both inputs:
//! the statement is refused before any proof is checked, natively as on chain
//! (the pool refuses nf0 = nf1 too).

use air8::shield::air::TransferAir;
use air8::shield::fixture::example;
use air8::shield::layout::public;

#[test]
fn equal_nullifiers_are_refused() {
    let words = example().words();
    assert!(TransferAir::new(&words).is_some());
    let mut same = words.clone();
    let (a, b) = (public::NF[0], public::NF[1]);
    for i in 0..4 {
        same[b + i] = same[a + i];
    }
    assert!(TransferAir::new(&same).is_none());
    // One limb apart is two nullifiers.
    same[b + 3] = (same[b + 3] + 1) % stark8::fp::P;
    assert!(TransferAir::new(&same).is_some());
}
