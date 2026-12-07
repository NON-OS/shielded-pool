// NONOS Operating System (AGPL-3.0-or-later)

//! The composition: every constraint over its divisor, batched by powers of α,
//! computed on E one coset at a time and split into chunks of degree below n:
//!
//!   H(x) = Σ_c α^c C_c(x) Π_{i exempt} (x - g^i) / (x^n - 1)
//!        + Σ_r α^{C+r} R_r(x) / Z_{S_r}(x)
//!        + Σ_b α^{C+R+b} (t_b(x) - v_b) / (x - g^{r_b}),
//!
//! the exempt rows being the last real row and the random ones. On a coset
//! `σ <ω_n>` the next row of point k is point k + 1 (g = ω_n), and x^n = σ^n
//! for every point, so `x^n - 1` costs one inversion a coset. The chunks and
//! their masks are `zk::masked_chunks`. A trace that breaks a constraint leaves H above the chunks' degree,
//! and the prover refuses it rather than emit a proof that cannot verify.

use super::domain::{Domains, SHIFT};
use crate::air::Air;
use crate::fp::Fp;
use crate::fp3::Fp3;
use super::rows::Lde;
use crate::ntt::{coset_evals, intt};
use alloc::vec;
use alloc::vec::Vec;

/// Inverses of nonzero `xs` with one field inversion.
pub fn batch_inv(xs: &[Fp]) -> Vec<Fp> {
    let mut acc = Vec::with_capacity(xs.len());
    let mut p = Fp::ONE;
    for &x in xs {
        acc.push(p);
        p = p * x;
    }
    let mut inv = p.inv();
    let mut out = vec![Fp::ZERO; xs.len()];
    for i in (0..xs.len()).rev() {
        out[i] = acc[i] * inv;
        inv = inv * xs[i];
    }
    out
}

/// The columns on the coset `sigma <ω_n>`, row by row.
fn coset_rows(cols: &[Vec<Fp>], sigma: Fp, n: usize) -> Vec<Fp> {
    let w = cols.len();
    let mut rows = vec![Fp::ZERO; n * w];
    for (c, col) in cols.iter().enumerate() {
        for (k, v) in coset_evals(col, sigma, n).into_iter().enumerate() {
            rows[k * w + c] = v;
        }
    }
    rows
}

/// H's coefficients, `chunks · stride` of them, or None if the trace does not
/// satisfy the AIR (H then has a coefficient beyond them).
pub fn quotient<A: Air>(
    air: &A,
    trace: &[Vec<Fp>],
    lde: &Lde,
    d: &Domains,
    alpha: &[Fp3],
) -> Option<Vec<Fp3>> {
    let (n, e) = (d.n(), 1usize << d.log_eval_blowup);
    let w_e = Fp::root_of_unity(d.log_rows + d.log_eval_blowup);
    let per = super::periodic::coeffs(&air.periodic());
    let bounds = air.boundaries();
    let rows: Vec<Fp> = bounds.iter().map(|b| d.g().pow(b.row as u64)).collect();
    let nc = air.constraints();
    let (sets, rc) = (air.row_sets(), air.row_constraints());
    let nb = nc + rc.len();
    let g = d.g();
    let set_roots: Vec<Vec<Fp>> = sets.iter().map(|s| super::rowsets::roots(s, g)).collect();
    // Each coset on its own, in parallel (`crate::par`).
    let cosets = crate::par::map(e, |j| {
        let sigma = SHIFT * w_e.pow(j as u64);
        let mut out = vec![Fp::ZERO; nc];
        let mut rout = vec![Fp::ZERO; rc.len()];
        // E's coset j is L's coset j 2^(b - e) when E lies in L.
        let own;
        let ev: &[Fp] = if d.log_eval_blowup <= d.log_blowup {
            &lde.cosets[j << (d.log_blowup - d.log_eval_blowup)]
        } else {
            own = coset_rows(trace, sigma, n);
            &own
        };
        let w = trace.len();
        let per_c = super::periodic::on_coset(&per, sigma, n);
        let mut pv = vec![Fp::ZERO; per.len()];
        let zinv = d.transition_parts(sigma).0.inv();
        let mut xs = Vec::with_capacity(n);
        let mut x = sigma;
        for _ in 0..n {
            xs.push(x);
            x = x * g;
        }
        let binv: Vec<Vec<Fp>> = rows
            .iter()
            .map(|&r| batch_inv(&xs.iter().map(|&x| x - r).collect::<Vec<_>>()))
            .collect();
        let sinv: Vec<Vec<Fp>> = set_roots
            .iter()
            .map(|r| {
                batch_inv(
                    &xs.iter()
                        .map(|&x| super::rowsets::vanishing_at(r, x))
                        .collect::<Vec<_>>(),
                )
            })
            .collect();
        let (mut cur, mut nxt) = (vec![Fp::ZERO; trace.len()], vec![Fp::ZERO; trace.len()]);
        let mut per_set = vec![Fp3::ZERO; sets.len()];
        let mut hj = Vec::with_capacity(n);
        for k in 0..n {
            cur.copy_from_slice(&ev[k * w..(k + 1) * w]);
            let k1 = (k + 1) % n;
            nxt.copy_from_slice(&ev[k1 * w..(k1 + 1) * w]);
            for (v, col) in pv.iter_mut().zip(&per_c) {
                *v = col[k % col.len()];
            }
            air.eval(&cur, &nxt, &pv, &mut out);
            let t = d.transition_parts(xs[k]).1 * zinv;
            // Σ α_c (v_c t) = t Σ α_c v_c, and the row rules by set:
            // Σ_r α_r v_r / Z_{S_r} = Σ_S (Σ_{r in S} α_r v_r) / Z_S.
            let mut tsum = Fp3::ZERO;
            for (c, &v) in out.iter().enumerate() {
                tsum = tsum + alpha[c].scale(v);
            }
            let mut acc = tsum.scale(t);
            if !rc.is_empty() {
                air.eval_rows(&cur, &nxt, &pv, &mut rout);
                per_set.iter_mut().for_each(|x| *x = Fp3::ZERO);
                for (r, (&v, &set)) in rout.iter().zip(&rc).enumerate() {
                    per_set[set] = per_set[set] + alpha[nc + r].scale(v);
                }
                for (set, sum) in per_set.iter().enumerate() {
                    acc = acc + sum.scale(sinv[set][k]);
                }
            }
            for (bi, b) in bounds.iter().enumerate() {
                acc = acc + alpha[nb + bi].scale((cur[b.column] - b.value) * binv[bi][k]);
            }
            hj.push(acc);
        }
        hj
    });
    let mut h = vec![Fp3::ZERO; n * e];
    for (j, vals) in cosets.into_iter().enumerate() {
        for (k, v) in vals.into_iter().enumerate() {
            h[j + e * k] = v;
        }
    }
    let mut parts: [Vec<Fp>; 3] = core::array::from_fn(|c| h.iter().map(|v| v.c[c]).collect());
    for p in parts.iter_mut() {
        intt(p);
    }
    let (s_inv, mut s_pow) = (SHIFT.inv(), Fp::ONE);
    let coeffs: Vec<Fp3> = (0..n * e)
        .map(|i| {
            let v = Fp3::new(parts[0][i], parts[1][i], parts[2][i]).scale(s_pow);
            s_pow = s_pow * s_inv;
            v
        })
        .collect();
    let len = d.chunks * d.stride;
    if coeffs.iter().skip(len).any(|&c| c != Fp3::ZERO) {
        return None;
    }
    Some(
        coeffs
            .into_iter()
            .chain(core::iter::repeat(Fp3::ZERO))
            .take(len)
            .collect(),
    )
}

/// The chunks as 3·chunks base-field columns, chunk j coordinate c at 3j + c.
pub fn as_base_columns(chunks: &[Vec<Fp3>]) -> Vec<Vec<Fp>> {
    chunks
        .iter()
        .flat_map(|h| (0..3).map(move |c| h.iter().map(|v| v.c[c]).collect()))
        .collect()
}
