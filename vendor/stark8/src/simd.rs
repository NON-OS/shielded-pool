// NONOS Operating System (AGPL-3.0-or-later)

//! A transform's butterfly across a whole row, eight Goldilocks elements an
//! AVX-512 instruction when the processor has it (checked at run time), one
//! at a time otherwise. Each lane computes exactly what `Fp`'s `*`, `+` and
//! `-` compute, canonical form included, so the rows are the same either way.

use crate::fp::Fp;

/// `x ← x + y t`, `y ← x - y t` for every pair of the two rows.
pub fn butterfly(x: &mut [Fp], y: &mut [Fp], t: Fp) {
    debug_assert_eq!(x.len(), y.len());
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    {
        extern crate std;
        if x.len() >= 8 && std::is_x86_feature_detected!("avx512f") {
            // SAFETY: the processor has AVX-512F.
            unsafe { avx512::butterfly(x, y, t) };
            return;
        }
    }
    scalar(x, y, t)
}

fn scalar(x: &mut [Fp], y: &mut [Fp], t: Fp) {
    for (a, b) in x.iter_mut().zip(y.iter_mut()) {
        let u = *b * t;
        *b = *a - u;
        *a = *a + u;
    }
}

#[cfg(all(feature = "std", target_arch = "x86_64"))]
mod avx512 {
    use super::scalar;
    use crate::fp::{Fp, P};
    use core::arch::x86_64::*;

    const EPS: u64 = 0xFFFF_FFFF;

    /// Fp::new: subtract p once from a value at or above it.
    #[inline(always)]
    unsafe fn canon(x: __m512i) -> __m512i {
        let p = _mm512_set1_epi64(P as i64);
        let ge = _mm512_cmpge_epu64_mask(x, p);
        _mm512_mask_sub_epi64(x, ge, x, p)
    }

    /// The product of canonical a and b, as `Fp::reduce128` reduces it.
    #[inline(always)]
    unsafe fn mul(a: __m512i, b: __m512i) -> __m512i {
        let ah = _mm512_srli_epi64::<32>(a);
        let bh = _mm512_srli_epi64::<32>(b);
        let ll = _mm512_mul_epu32(a, b);
        let lh = _mm512_mul_epu32(a, bh);
        let hl = _mm512_mul_epu32(ah, b);
        let hh = _mm512_mul_epu32(ah, bh);
        let mid = _mm512_add_epi64(lh, hl);
        let mid_c = _mm512_cmplt_epu64_mask(mid, lh);
        let lo = _mm512_add_epi64(ll, _mm512_slli_epi64::<32>(mid));
        let lo_c = _mm512_cmplt_epu64_mask(lo, ll);
        let mut hi = _mm512_add_epi64(hh, _mm512_srli_epi64::<32>(mid));
        hi = _mm512_mask_add_epi64(hi, mid_c, hi, _mm512_set1_epi64(1 << 32));
        hi = _mm512_mask_add_epi64(hi, lo_c, hi, _mm512_set1_epi64(1));
        // x = lo + 2^64 (hl + 2^32 hh) ≡ lo - hh + hl · EPS.
        let eps = _mm512_set1_epi64(EPS as i64);
        let hhi = _mm512_srli_epi64::<32>(hi);
        let hlo = _mm512_and_si512(hi, eps);
        let borrow = _mm512_cmplt_epu64_mask(lo, hhi);
        let mut t = _mm512_sub_epi64(lo, hhi);
        t = _mm512_mask_sub_epi64(t, borrow, t, eps);
        let he = _mm512_sub_epi64(_mm512_slli_epi64::<32>(hlo), hlo);
        let r = _mm512_add_epi64(t, he);
        let carry = _mm512_cmplt_epu64_mask(r, t);
        canon(_mm512_mask_add_epi64(r, carry, r, eps))
    }

    #[inline(always)]
    unsafe fn add(a: __m512i, b: __m512i) -> __m512i {
        let eps = _mm512_set1_epi64(EPS as i64);
        let s = _mm512_add_epi64(a, b);
        let c = _mm512_cmplt_epu64_mask(s, a);
        let s2 = _mm512_mask_add_epi64(s, c, s, eps);
        let c2 = c & _mm512_cmplt_epu64_mask(s2, s);
        canon(_mm512_mask_add_epi64(s2, c2, s2, eps))
    }

    #[inline(always)]
    unsafe fn sub(a: __m512i, b: __m512i) -> __m512i {
        let d = _mm512_sub_epi64(a, b);
        let br = _mm512_cmplt_epu64_mask(a, b);
        _mm512_mask_add_epi64(d, br, d, _mm512_set1_epi64(P as i64))
    }

    #[target_feature(enable = "avx512f")]
    pub unsafe fn butterfly(x: &mut [Fp], y: &mut [Fp], t: Fp) {
        let n = x.len() / 8 * 8;
        let tv = _mm512_set1_epi64(t.value() as i64);
        let (xp, yp) = (x.as_mut_ptr().cast::<u64>(), y.as_mut_ptr().cast::<u64>());
        let mut i = 0;
        while i < n {
            let a = _mm512_loadu_si512(xp.add(i).cast());
            let b = _mm512_loadu_si512(yp.add(i).cast());
            let u = mul(b, tv);
            _mm512_storeu_si512(yp.add(i).cast(), sub(a, u));
            _mm512_storeu_si512(xp.add(i).cast(), add(a, u));
            i += 8;
        }
        scalar(&mut x[n..], &mut y[n..], t);
    }
}

#[cfg(all(test, feature = "std"))]
mod tests {
    use super::*;
    use alloc::vec::Vec;

    #[test]
    fn the_row_butterfly_is_the_scalar_one() {
        let mut s = 5u64;
        let mut next = |edge: bool| {
            s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            if edge {
                [0, 1, 2, crate::fp::P - 1, crate::fp::P - 2, 0xFFFF_FFFF, 1 << 32, (1 << 32) + 1][(s >> 61) as usize]
            } else {
                s % crate::fp::P
            }
        };
        for round in 0..4000 {
            let w = 1 + round % 53;
            let edge = round % 3 == 0;
            let x: Vec<Fp> = (0..w).map(|_| Fp::new(next(edge))).collect();
            let y: Vec<Fp> = (0..w).map(|_| Fp::new(next(edge))).collect();
            let t = Fp::new(next(edge));
            let (mut x1, mut y1) = (x.clone(), y.clone());
            let (mut x2, mut y2) = (x, y);
            butterfly(&mut x1, &mut y1, t);
            scalar(&mut x2, &mut y2, t);
            assert_eq!((x1, y1), (x2, y2), "width {w}");
        }
    }
}
