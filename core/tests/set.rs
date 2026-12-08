// NONOS Operating System (AGPL-3.0-or-later)

//! The parameter set the pool proves and verifies at is the T1 set of the
//! vendored engine, the random trace rows included: a copy that drifts from
//! it would prove at another margin than the verifiers read.

use shielded_pool_core::transfer::T1;

#[test]
fn the_pool_set_is_the_t1_set_of_stark8() {
    assert_eq!(T1, stark8::stark::T1);
    assert_eq!(T1.zk_margin, 7);
}
