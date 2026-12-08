// NONOS Operating System (AGPL-3.0-or-later)

//! keccak-f[1600] on wasm32 with SIMD128, two states per 128-bit register:
//! `WAYS` states are four passes of two. wasm has no run-time feature check;
//! this is compiled in only when the module is built with `simd128`. A
//! rotation is two shifts and an OR. The round is the scalar `permute`
//! written on 25 registers; each lane equals it, bit for bit.

use core::arch::wasm32::*;

use super::keccak::{RC, WAYS};

#[inline(always)]
fn rol<const L: u32, const R: u32>(x: v128) -> v128 {
    v128_or(i64x2_shl(x, L), u64x2_shr(x, R))
}

#[inline(always)]
fn x5(a: v128, b: v128, c: v128, d: v128, e: v128) -> v128 {
    v128_xor(v128_xor(v128_xor(a, b), v128_xor(c, d)), e)
}

/// chi: b0 ^ (!b1 & b2); v128_andnot(x, y) is x & !y.
#[inline(always)]
fn chi(b0: v128, b1: v128, b2: v128) -> v128 {
    v128_xor(b0, v128_andnot(b2, b1))
}

/// `WAYS` states, two at a time.
pub fn rounds_simd128(s: &mut [[u64; WAYS]; 25]) {
    for p in 0..WAYS / 2 {
        let a: [v128; 25] = core::array::from_fn(|i| u64x2(s[i][2 * p], s[i][2 * p + 1]));
        let [mut a0, mut a1, mut a2, mut a3, mut a4, mut a5, mut a6, mut a7, mut a8, mut a9, mut a10, mut a11, mut a12, mut a13, mut a14, mut a15, mut a16, mut a17, mut a18, mut a19, mut a20, mut a21, mut a22, mut a23, mut a24] =
            a;
        for rc in RC {
            let c0 = x5(a0, a5, a10, a15, a20);
            let c1 = x5(a1, a6, a11, a16, a21);
            let c2 = x5(a2, a7, a12, a17, a22);
            let c3 = x5(a3, a8, a13, a18, a23);
            let c4 = x5(a4, a9, a14, a19, a24);
            let d0 = v128_xor(c4, rol::<1, 63>(c1));
            let d1 = v128_xor(c0, rol::<1, 63>(c2));
            let d2 = v128_xor(c1, rol::<1, 63>(c3));
            let d3 = v128_xor(c2, rol::<1, 63>(c4));
            let d4 = v128_xor(c3, rol::<1, 63>(c0));
            let b0 = v128_xor(a0, d0);
            let b1 = rol::<44, 20>(v128_xor(a6, d1));
            let b2 = rol::<43, 21>(v128_xor(a12, d2));
            let b3 = rol::<21, 43>(v128_xor(a18, d3));
            let b4 = rol::<14, 50>(v128_xor(a24, d4));
            let b5 = rol::<28, 36>(v128_xor(a3, d3));
            let b6 = rol::<20, 44>(v128_xor(a9, d4));
            let b7 = rol::<3, 61>(v128_xor(a10, d0));
            let b8 = rol::<45, 19>(v128_xor(a16, d1));
            let b9 = rol::<61, 3>(v128_xor(a22, d2));
            let b10 = rol::<1, 63>(v128_xor(a1, d1));
            let b11 = rol::<6, 58>(v128_xor(a7, d2));
            let b12 = rol::<25, 39>(v128_xor(a13, d3));
            let b13 = rol::<8, 56>(v128_xor(a19, d4));
            let b14 = rol::<18, 46>(v128_xor(a20, d0));
            let b15 = rol::<27, 37>(v128_xor(a4, d4));
            let b16 = rol::<36, 28>(v128_xor(a5, d0));
            let b17 = rol::<10, 54>(v128_xor(a11, d1));
            let b18 = rol::<15, 49>(v128_xor(a17, d2));
            let b19 = rol::<56, 8>(v128_xor(a23, d3));
            let b20 = rol::<62, 2>(v128_xor(a2, d2));
            let b21 = rol::<55, 9>(v128_xor(a8, d3));
            let b22 = rol::<39, 25>(v128_xor(a14, d4));
            let b23 = rol::<41, 23>(v128_xor(a15, d0));
            let b24 = rol::<2, 62>(v128_xor(a21, d1));
            a0 = chi(b0, b1, b2);
            a1 = chi(b1, b2, b3);
            a2 = chi(b2, b3, b4);
            a3 = chi(b3, b4, b0);
            a4 = chi(b4, b0, b1);
            a5 = chi(b5, b6, b7);
            a6 = chi(b6, b7, b8);
            a7 = chi(b7, b8, b9);
            a8 = chi(b8, b9, b5);
            a9 = chi(b9, b5, b6);
            a10 = chi(b10, b11, b12);
            a11 = chi(b11, b12, b13);
            a12 = chi(b12, b13, b14);
            a13 = chi(b13, b14, b10);
            a14 = chi(b14, b10, b11);
            a15 = chi(b15, b16, b17);
            a16 = chi(b16, b17, b18);
            a17 = chi(b17, b18, b19);
            a18 = chi(b18, b19, b15);
            a19 = chi(b19, b15, b16);
            a20 = chi(b20, b21, b22);
            a21 = chi(b21, b22, b23);
            a22 = chi(b22, b23, b24);
            a23 = chi(b23, b24, b20);
            a24 = chi(b24, b20, b21);
            a0 = v128_xor(a0, u64x2_splat(rc));
        }
        for (i, v) in [
            a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18,
            a19, a20, a21, a22, a23, a24,
        ]
        .iter()
        .enumerate()
        {
            s[i][2 * p] = u64x2_extract_lane::<0>(*v);
            s[i][2 * p + 1] = u64x2_extract_lane::<1>(*v);
        }
    }
}
