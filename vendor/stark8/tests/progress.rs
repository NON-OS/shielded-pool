// NONOS Operating System (AGPL-3.0-or-later)

//! The progress hook of the prover: the phases in transcript order, the
//! same proof bytes with or without it, and a stop at any phase refused
//! with `Cancelled`.

mod common;

use common::{air, trace, P};
use stark8::hash::Keccak;
use stark8::stark::{prove_with, prove_with_progress, Phase, ProveError};

const ALL: [Phase; 6] = [Phase::Trace, Phase::Compose, Phase::Commit, Phase::Deep, Phase::Fri, Phase::Queries];

#[test]
fn the_phases_come_in_order_and_change_no_byte() {
    let (a, t) = (air(6, true), trace(6, true));
    let mut seen = Vec::new();
    let with = prove_with_progress::<Keccak, _>(&a, &t, &P, b"hook", &mut |ph| {
        seen.push(ph);
        true
    });
    assert_eq!(seen, ALL);
    assert_eq!(with, prove_with::<Keccak, _>(&a, &t, &P, b"hook"));
}

#[test]
fn a_stop_at_any_phase_is_cancelled() {
    let (a, t) = (air(6, true), trace(6, true));
    for stop in ALL {
        let mut seen = 0;
        let r = prove_with_progress::<Keccak, _>(&a, &t, &P, b"hook", &mut |ph| {
            seen += 1;
            ph != stop
        });
        assert_eq!(r, Err(ProveError::Cancelled), "{stop:?}");
        assert_eq!(ALL[seen - 1], stop);
    }
}
