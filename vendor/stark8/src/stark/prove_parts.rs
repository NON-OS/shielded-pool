// NONOS Operating System (AGPL-3.0-or-later)

//! The refusals of the prover and the evaluations it makes at z and g z.

use super::{Params, Proof};
use crate::air::Air;
use crate::fp::Fp;
use crate::fp3::Fp3;
use crate::hash::Keccak;
use alloc::vec::Vec;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProveError {
    /// The shape of the trace, or of the AIR, is outside what format 8 admits.
    Shape,
    /// The trace breaks a constraint.
    Unsatisfied,
    /// The progress hook asked to stop; every buffer was cleared on return.
    Cancelled,
}

/// The phases of a proof in transcript order. The hook of
/// `prove_with_progress` gets each as it ends, and nothing of the proof.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Trace,
    Compose,
    Commit,
    Deep,
    Fri,
    Queries,
}

pub(super) fn eval3(c: &[Fp3], x: Fp3) -> Fp3 {
    c.iter().rev().fold(Fp3::ZERO, |acc, &a| acc * x + a)
}

/// A base column at an Fp3 point, with no lifted copy of it.
pub(super) fn eval_base(c: &[Fp], x: Fp3) -> Fp3 {
    c.iter()
        .rev()
        .fold(Fp3::ZERO, |acc, &a| acc * x + Fp3::from_base(a))
}

/// Prove that `trace` satisfies `air`. Its last `2q + 2` rows are replaced by
/// randomness drawn from `entropy`; the AIR leaves them unconstrained.
pub fn prove<A: Air>(
    air: &A,
    trace: &[Vec<Fp>],
    p: &Params,
    entropy: &[u8],
) -> Result<Proof, ProveError> {
    super::prove_with::<Keccak, A>(air, trace, p, entropy)
}
