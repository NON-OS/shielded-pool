// NONOS Operating System (AGPL-3.0-or-later)

//! keccak-f[1600] on aarch64, two states per 128-bit register: `WAYS`
//! states are four passes of two. One round body serves both paths, given
//! its four operations: plain NEON builds each rotate from a shift and a
//! shift-and-insert, and FEAT_SHA3 has them as single instructions (EOR3,
//! RAX1, XAR, BCAX). Each lane equals the scalar `permute`, bit for bit.

use core::arch::aarch64::*;

use super::keccak::{RC, WAYS};

/// The round body over 25 registers, for one pass of two states.
macro_rules! rounds {
    ($s:ident, $p:ident, $eor5:ident, $rax:ident, $xr:ident, $chi:ident) => {{
        let at = 2 * $p;
        let mut a: [uint64x2_t; 25] = core::array::from_fn(|i| vld1q_u64($s[i][at..].as_ptr()));
        for rc in RC {
            let c0 = $eor5!(a[0], a[5], a[10], a[15], a[20]);
            let c1 = $eor5!(a[1], a[6], a[11], a[16], a[21]);
            let c2 = $eor5!(a[2], a[7], a[12], a[17], a[22]);
            let c3 = $eor5!(a[3], a[8], a[13], a[18], a[23]);
            let c4 = $eor5!(a[4], a[9], a[14], a[19], a[24]);
            let d0 = $rax!(c4, c1);
            let d1 = $rax!(c0, c2);
            let d2 = $rax!(c1, c3);
            let d3 = $rax!(c2, c4);
            let d4 = $rax!(c3, c0);
            let b0 = veorq_u64(a[0], d0);
            let b1 = $xr!(a[6], d1, 44);
            let b2 = $xr!(a[12], d2, 43);
            let b3 = $xr!(a[18], d3, 21);
            let b4 = $xr!(a[24], d4, 14);
            let b5 = $xr!(a[3], d3, 28);
            let b6 = $xr!(a[9], d4, 20);
            let b7 = $xr!(a[10], d0, 3);
            let b8 = $xr!(a[16], d1, 45);
            let b9 = $xr!(a[22], d2, 61);
            let b10 = $xr!(a[1], d1, 1);
            let b11 = $xr!(a[7], d2, 6);
            let b12 = $xr!(a[13], d3, 25);
            let b13 = $xr!(a[19], d4, 8);
            let b14 = $xr!(a[20], d0, 18);
            let b15 = $xr!(a[4], d4, 27);
            let b16 = $xr!(a[5], d0, 36);
            let b17 = $xr!(a[11], d1, 10);
            let b18 = $xr!(a[17], d2, 15);
            let b19 = $xr!(a[23], d3, 56);
            let b20 = $xr!(a[2], d2, 62);
            let b21 = $xr!(a[8], d3, 55);
            let b22 = $xr!(a[14], d4, 39);
            let b23 = $xr!(a[15], d0, 41);
            let b24 = $xr!(a[21], d1, 2);
            a = [
                $chi!(b0, b1, b2),
                $chi!(b1, b2, b3),
                $chi!(b2, b3, b4),
                $chi!(b3, b4, b0),
                $chi!(b4, b0, b1),
                $chi!(b5, b6, b7),
                $chi!(b6, b7, b8),
                $chi!(b7, b8, b9),
                $chi!(b8, b9, b5),
                $chi!(b9, b5, b6),
                $chi!(b10, b11, b12),
                $chi!(b11, b12, b13),
                $chi!(b12, b13, b14),
                $chi!(b13, b14, b10),
                $chi!(b14, b10, b11),
                $chi!(b15, b16, b17),
                $chi!(b16, b17, b18),
                $chi!(b17, b18, b19),
                $chi!(b18, b19, b15),
                $chi!(b19, b15, b16),
                $chi!(b20, b21, b22),
                $chi!(b21, b22, b23),
                $chi!(b22, b23, b24),
                $chi!(b23, b24, b20),
                $chi!(b24, b20, b21),
            ];
            a[0] = veorq_u64(a[0], vdupq_n_u64(rc));
        }
        for (i, v) in a.iter().enumerate() {
            vst1q_u64($s[i][at..].as_mut_ptr(), *v);
        }
    }};
}

// Plain NEON. A rotate left by r is the word shifted right by 64 - r with
// the word shifted left by r inserted over it (SLI).
macro_rules! rotl {
    ($x:expr, $r:literal) => {{
        let x = $x;
        vsliq_n_u64::<$r>(vshrq_n_u64::<{ 64 - $r }>(x), x)
    }};
}
macro_rules! neon_eor5 {
    ($a:expr, $b:expr, $c:expr, $d:expr, $e:expr) => {
        veorq_u64(veorq_u64(veorq_u64($a, $b), veorq_u64($c, $d)), $e)
    };
}
macro_rules! neon_rax {
    ($a:expr, $b:expr) => {
        veorq_u64($a, rotl!($b, 1))
    };
}
macro_rules! neon_xr {
    ($a:expr, $d:expr, $r:literal) => {
        rotl!(veorq_u64($a, $d), $r)
    };
}
// b0 ^ (!b1 & b2); BIC computes b2 & !b1.
macro_rules! neon_chi {
    ($b0:expr, $b1:expr, $b2:expr) => {
        veorq_u64($b0, vbicq_u64($b2, $b1))
    };
}

// FEAT_SHA3. XAR rotates right, so a rotate left by r is XAR by 64 - r;
// BCAX(x, y, z) is x ^ (y & !z).
macro_rules! sha3_eor5 {
    ($a:expr, $b:expr, $c:expr, $d:expr, $e:expr) => {
        veor3q_u64(veor3q_u64($a, $b, $c), $d, $e)
    };
}
macro_rules! sha3_rax {
    ($a:expr, $b:expr) => {
        vrax1q_u64($a, $b)
    };
}
macro_rules! sha3_xr {
    ($a:expr, $d:expr, $r:literal) => {
        vxarq_u64::<{ 64 - $r }>($a, $d)
    };
}
macro_rules! sha3_chi {
    ($b0:expr, $b1:expr, $b2:expr) => {
        vbcaxq_u64($b0, $b2, $b1)
    };
}

/// `WAYS` states with plain NEON.
///
/// # Safety
/// The processor has NEON.
#[target_feature(enable = "neon")]
pub(crate) unsafe fn rounds_neon(s: &mut [[u64; WAYS]; 25]) {
    for p in 0..WAYS / 2 {
        // SAFETY: NEON is present (the contract of this fn); each load and
        // store covers lanes 2p and 2p + 1 of a row of WAYS.
        unsafe { rounds!(s, p, neon_eor5, neon_rax, neon_xr, neon_chi) }
    }
}

/// `WAYS` states with FEAT_SHA3: three-way XOR, rotate-XOR and bit-clear-XOR.
///
/// # Safety
/// The processor has NEON and FEAT_SHA3.
#[target_feature(enable = "neon,sha3")]
pub(crate) unsafe fn rounds_sha3(s: &mut [[u64; WAYS]; 25]) {
    for p in 0..WAYS / 2 {
        // SAFETY: NEON and SHA3 are present (the contract of this fn); each
        // load and store covers lanes 2p and 2p + 1 of a row of WAYS.
        unsafe { rounds!(s, p, sha3_eor5, sha3_rax, sha3_xr, sha3_chi) }
    }
}
