// NONOS Operating System (AGPL-3.0-or-later)

//! The prover, in transcript order.

use super::domain::SHIFT;
use super::salt::{Salts, COMP, TRACE};
use super::wiped::Wiped;
use super::{compose, deep, domains_of, draw_z, powers, rows, start, zk, Params, Proof};
use crate::air::Air;
use crate::fp::Fp;
use crate::fp3::Fp3;
use crate::hash::{Challenger, Hash, Keccak};
use crate::ntt::intt;
use alloc::vec::Vec;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProveError {
    /// The trace's shape, or the AIR's, is outside what format 8 admits.
    Shape,
    /// The trace breaks a constraint.
    Unsatisfied,
}

fn eval3(c: &[Fp3], x: Fp3) -> Fp3 {
    c.iter().rev().fold(Fp3::ZERO, |acc, &a| acc * x + a)
}

/// A base column at an Fp3 point, with no lifted copy of it.
fn eval_base(c: &[Fp], x: Fp3) -> Fp3 {
    c.iter().rev().fold(Fp3::ZERO, |acc, &a| acc * x + Fp3::from_base(a))
}

/// Prove that `trace` satisfies `air`. Its last `2q + 2` rows are replaced by
/// randomness drawn from `entropy`; the AIR leaves them unconstrained.
pub fn prove<A: Air>(
    air: &A,
    trace: &[Vec<Fp>],
    p: &Params,
    entropy: &[u8],
) -> Result<Proof, ProveError> {
    prove_with::<Keccak, A>(air, trace, p, entropy)
}

/// `prove` under another commitment and transcript hash.
pub fn prove_with<H: Hash, A: Air>(
    air: &A,
    trace: &[Vec<Fp>],
    p: &Params,
    entropy: &[u8],
) -> Result<Proof, ProveError> {
    let d = domains_of(air, p).ok_or(ProveError::Shape)?;
    if trace.len() != air.width() || trace.iter().any(|c| c.len() != d.n()) {
        return Err(ProveError::Shape);
    }
    let mut rng = Wiped(zk::Rng::new(entropy));
    let salts = Wiped(Salts::new(entropy));
    // Every buffer below that holds trace values is cleared on any return.
    let mut coeffs = Wiped(trace.to_vec());
    zk::randomize_rows(&mut coeffs, d.zk_rows, &mut rng);
    for c in coeffs.iter_mut() {
        intt(c);
    }
    let mut t: H::Challenger = start(air, p);
    let trace_lde = Wiped(rows::extend(&coeffs, &d));
    let trace_tree = rows::commit::<H>(&trace_lde, &d, p.log_arity, &salts, TRACE);
    t.absorb_digest(&trace_tree.root());
    let count = air.constraints() + air.row_constraints().len() + air.boundaries().len();
    let alpha = powers(t.draw_fp3(), count);
    let h = Wiped(compose::quotient(air, &coeffs, &trace_lde, &d, &alpha).ok_or(ProveError::Unsatisfied)?);
    let chunks = Wiped(zk::masked_chunks(&h, d.chunks, d.stride, d.n() - d.stride, &mut rng));
    let mask = Wiped(rng.poly3(d.n()));
    let mut comp = Wiped(compose::as_base_columns(&chunks));
    comp.extend(compose::as_base_columns(core::slice::from_ref(&*mask)));
    let comp_lde = Wiped(rows::extend(&comp, &d));
    let comp_tree = rows::commit::<H>(&comp_lde, &d, p.log_arity, &salts, COMP);
    t.absorb_digest(&comp_tree.root());

    let z = draw_z(&mut t, &d);
    let gz = z.scale(d.g());
    let trace_z: Vec<Fp3> = coeffs.iter().map(|c| eval_base(c, z)).collect();
    let trace_gz: Vec<Fp3> = coeffs.iter().map(|c| eval_base(c, gz)).collect();
    let comp_z: Vec<Fp3> = chunks.iter().map(|c| eval3(c, z)).collect();
    t.absorb_fp3(&trace_z);
    t.absorb_fp3(&trace_gz);
    t.absorb_fp3(&comp_z);
    let deep_nonce = t.grind(p.deep_grind);
    let gammas: Vec<Fp3> = (0..deep::count(air.width(), d.chunks))
        .map(|_| t.draw_fp3())
        .collect();
    let claims = deep::Claims {
        z,
        gz,
        trace_z: &trace_z,
        trace_gz: &trace_gz,
        comp_z: &comp_z,
        gammas: &gammas,
    };
    let layer0 = deep::over_l(&claims, &trace_lde, &comp_lde, &d);
    let (fri, positions) = crate::fri::prove_with::<H>(layer0, SHIFT, &p.fri(&d), &mut t, &salts);
    let trace_rows = positions
        .iter()
        .map(|&i| rows::open(&trace_lde, &trace_tree, i, &salts, TRACE))
        .collect();
    let comp_rows = positions
        .iter()
        .map(|&i| rows::open(&comp_lde, &comp_tree, i, &salts, COMP))
        .collect();
    let proof = Proof {
        trace_root: trace_tree.root(),
        comp_root: comp_tree.root(),
        trace_z,
        trace_gz,
        comp_z,
        deep_nonce,
        fri,
        trace_rows,
        comp_rows,
    };
    // The coefficient check above misses a violation that is one constant on
    // every real row: on E its quotient is a polynomial below the chunks'
    // degree, though not the quotient off E. The verifier's check at z sees
    // it; a proof that would be refused is not returned.
    super::verify::verify_with::<H, A>(air, &proof, p).map_err(|_| ProveError::Unsatisfied)?;
    Ok(proof)
}
