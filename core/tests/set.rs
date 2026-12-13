// NONOS Operating System (AGPL-3.0-or-later)

//! The parameter set the pool proves and verifies at is the T2 set of the
//! vendored engine, the random trace rows included: a copy that drifts from
//! it would prove at another margin than the verifiers read.

use shielded_pool_core::transfer::T2;

#[test]
fn the_pool_set_is_the_t2_set_of_stark8() {
    assert_eq!(T2, stark8::stark::T2);
    assert_eq!(T2.zk_margin, 7);
}
