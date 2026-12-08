// NONOS Operating System (AGPL-3.0-or-later)

//! The wipes: a trace filled from the user transfer is all zero after
//! `wipe_trace`, and `wipe` (also `check::wipe`) clears every secret of the
//! witness it is given and leaves its public part.

use air8::shield::trace::trace;
use air8::shield::user::transfer;
use air8::shield::wipe::{wipe, wipe_trace};
use stark8::Fp;

#[test]
fn a_trace_is_all_zero_after_wipe_trace() {
    let t = transfer();
    let mut cols = trace(&t.w);
    assert!(cols.iter().flatten().any(|x| *x != Fp::ZERO));
    wipe_trace(&mut cols);
    assert!(cols.iter().flatten().all(|x| *x == Fp::ZERO));
}

#[test]
fn wipe_clears_every_secret_and_leaves_the_public_part() {
    let before = transfer().w;
    let mut w = transfer().w;
    wipe(&mut w);
    assert_eq!(w.sk, [Fp::ZERO; 4]);
    for x in &w.inputs {
        assert_eq!(
            (x.r, x.seed, x.v, x.pos, x.dummy),
            ([Fp::ZERO; 3], [Fp::ZERO; 4], 0, 0, false)
        );
        assert!(x.siblings.iter().flatten().all(|v| *v == Fp::ZERO));
    }
    assert!(w.outputs.iter().all(|o| o.t == [Fp::ZERO; 4] && o.v == 0));
    let public = |w: &air8::shield::witness::Witness| {
        (
            w.asset,
            w.n,
            w.insert_siblings.clone(),
            w.queue,
            w.bound.clone(),
            w.fee,
            w.tip,
        )
    };
    assert_eq!(public(&w), public(&before));
}
