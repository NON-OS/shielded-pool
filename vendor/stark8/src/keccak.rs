// NONOS Operating System (AGPL-3.0-or-later)

//! Keccak-256 as Ethereum uses it (pad 0x01, rate 136): the hash of every
//! Merkle node, the transcript, and the proof-of-work, so the final layer is
//! checked on chain with the EVM's own opcode.

pub(crate) const RC: [u64; 24] = [
    0x0000000000000001,
    0x0000000000008082,
    0x800000000000808A,
    0x8000000080008000,
    0x000000000000808B,
    0x0000000080000001,
    0x8000000080008081,
    0x8000000000008009,
    0x000000000000008A,
    0x0000000000000088,
    0x0000000080008009,
    0x000000008000000A,
    0x000000008000808B,
    0x800000000000008B,
    0x8000000000008089,
    0x8000000000008003,
    0x8000000000008002,
    0x8000000000000080,
    0x000000000000800A,
    0x800000008000000A,
    0x8000000080008081,
    0x8000000000008080,
    0x0000000080000001,
    0x8000000080008008,
];
/// The rate in bytes.
pub const RATE: usize = 136;

/// keccak-f[1600], one round at a time on 25 locals: θ, then ρ and π into
/// the lanes χ reads, then χ and ι.
pub fn permute(s: &mut [u64; 25]) {
    let [mut a0, mut a1, mut a2, mut a3, mut a4, mut a5, mut a6, mut a7, mut a8, mut a9, mut a10, mut a11, mut a12, mut a13, mut a14, mut a15, mut a16, mut a17, mut a18, mut a19, mut a20, mut a21, mut a22, mut a23, mut a24] = *s;
    for rc in RC {
        let c0 = a0 ^ a5 ^ a10 ^ a15 ^ a20;
        let c1 = a1 ^ a6 ^ a11 ^ a16 ^ a21;
        let c2 = a2 ^ a7 ^ a12 ^ a17 ^ a22;
        let c3 = a3 ^ a8 ^ a13 ^ a18 ^ a23;
        let c4 = a4 ^ a9 ^ a14 ^ a19 ^ a24;
        let d0 = c4 ^ c1.rotate_left(1);
        let d1 = c0 ^ c2.rotate_left(1);
        let d2 = c1 ^ c3.rotate_left(1);
        let d3 = c2 ^ c4.rotate_left(1);
        let d4 = c3 ^ c0.rotate_left(1);
        let b0 = a0 ^ d0;
        let b1 = (a6 ^ d1).rotate_left(44);
        let b2 = (a12 ^ d2).rotate_left(43);
        let b3 = (a18 ^ d3).rotate_left(21);
        let b4 = (a24 ^ d4).rotate_left(14);
        let b5 = (a3 ^ d3).rotate_left(28);
        let b6 = (a9 ^ d4).rotate_left(20);
        let b7 = (a10 ^ d0).rotate_left(3);
        let b8 = (a16 ^ d1).rotate_left(45);
        let b9 = (a22 ^ d2).rotate_left(61);
        let b10 = (a1 ^ d1).rotate_left(1);
        let b11 = (a7 ^ d2).rotate_left(6);
        let b12 = (a13 ^ d3).rotate_left(25);
        let b13 = (a19 ^ d4).rotate_left(8);
        let b14 = (a20 ^ d0).rotate_left(18);
        let b15 = (a4 ^ d4).rotate_left(27);
        let b16 = (a5 ^ d0).rotate_left(36);
        let b17 = (a11 ^ d1).rotate_left(10);
        let b18 = (a17 ^ d2).rotate_left(15);
        let b19 = (a23 ^ d3).rotate_left(56);
        let b20 = (a2 ^ d2).rotate_left(62);
        let b21 = (a8 ^ d3).rotate_left(55);
        let b22 = (a14 ^ d4).rotate_left(39);
        let b23 = (a15 ^ d0).rotate_left(41);
        let b24 = (a21 ^ d1).rotate_left(2);
        a0 = b0 ^ (!b1 & b2);
        a1 = b1 ^ (!b2 & b3);
        a2 = b2 ^ (!b3 & b4);
        a3 = b3 ^ (!b4 & b0);
        a4 = b4 ^ (!b0 & b1);
        a5 = b5 ^ (!b6 & b7);
        a6 = b6 ^ (!b7 & b8);
        a7 = b7 ^ (!b8 & b9);
        a8 = b8 ^ (!b9 & b5);
        a9 = b9 ^ (!b5 & b6);
        a10 = b10 ^ (!b11 & b12);
        a11 = b11 ^ (!b12 & b13);
        a12 = b12 ^ (!b13 & b14);
        a13 = b13 ^ (!b14 & b10);
        a14 = b14 ^ (!b10 & b11);
        a15 = b15 ^ (!b16 & b17);
        a16 = b16 ^ (!b17 & b18);
        a17 = b17 ^ (!b18 & b19);
        a18 = b18 ^ (!b19 & b15);
        a19 = b19 ^ (!b15 & b16);
        a20 = b20 ^ (!b21 & b22);
        a21 = b21 ^ (!b22 & b23);
        a22 = b22 ^ (!b23 & b24);
        a23 = b23 ^ (!b24 & b20);
        a24 = b24 ^ (!b20 & b21);
        a0 ^= rc;
    }
    *s = [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24];
}


/// States a batch: eight fill an AVX-512 register's lanes, two AVX2
/// registers' or eight scalar passes. `s[i][j]` is lane i of state j.
pub const WAYS: usize = 8;

#[cfg(all(feature = "std", target_arch = "x86_64"))]
#[target_feature(enable = "avx512f")]
unsafe fn rounds_avx512(s: &mut [[u64; WAYS]; 25]) {
    use core::arch::x86_64::*;
    let mut a0: __m512i = _mm512_loadu_si512(s[0].as_ptr().cast());
    let mut a1: __m512i = _mm512_loadu_si512(s[1].as_ptr().cast());
    let mut a2: __m512i = _mm512_loadu_si512(s[2].as_ptr().cast());
    let mut a3: __m512i = _mm512_loadu_si512(s[3].as_ptr().cast());
    let mut a4: __m512i = _mm512_loadu_si512(s[4].as_ptr().cast());
    let mut a5: __m512i = _mm512_loadu_si512(s[5].as_ptr().cast());
    let mut a6: __m512i = _mm512_loadu_si512(s[6].as_ptr().cast());
    let mut a7: __m512i = _mm512_loadu_si512(s[7].as_ptr().cast());
    let mut a8: __m512i = _mm512_loadu_si512(s[8].as_ptr().cast());
    let mut a9: __m512i = _mm512_loadu_si512(s[9].as_ptr().cast());
    let mut a10: __m512i = _mm512_loadu_si512(s[10].as_ptr().cast());
    let mut a11: __m512i = _mm512_loadu_si512(s[11].as_ptr().cast());
    let mut a12: __m512i = _mm512_loadu_si512(s[12].as_ptr().cast());
    let mut a13: __m512i = _mm512_loadu_si512(s[13].as_ptr().cast());
    let mut a14: __m512i = _mm512_loadu_si512(s[14].as_ptr().cast());
    let mut a15: __m512i = _mm512_loadu_si512(s[15].as_ptr().cast());
    let mut a16: __m512i = _mm512_loadu_si512(s[16].as_ptr().cast());
    let mut a17: __m512i = _mm512_loadu_si512(s[17].as_ptr().cast());
    let mut a18: __m512i = _mm512_loadu_si512(s[18].as_ptr().cast());
    let mut a19: __m512i = _mm512_loadu_si512(s[19].as_ptr().cast());
    let mut a20: __m512i = _mm512_loadu_si512(s[20].as_ptr().cast());
    let mut a21: __m512i = _mm512_loadu_si512(s[21].as_ptr().cast());
    let mut a22: __m512i = _mm512_loadu_si512(s[22].as_ptr().cast());
    let mut a23: __m512i = _mm512_loadu_si512(s[23].as_ptr().cast());
    let mut a24: __m512i = _mm512_loadu_si512(s[24].as_ptr().cast());
    for rc in RC {
        let k = _mm512_set1_epi64(rc as i64);
        let c0 = _mm512_ternarylogic_epi64::<0x96>(_mm512_ternarylogic_epi64::<0x96>(a0, a5, a10), a15, a20);
        let c1 = _mm512_ternarylogic_epi64::<0x96>(_mm512_ternarylogic_epi64::<0x96>(a1, a6, a11), a16, a21);
        let c2 = _mm512_ternarylogic_epi64::<0x96>(_mm512_ternarylogic_epi64::<0x96>(a2, a7, a12), a17, a22);
        let c3 = _mm512_ternarylogic_epi64::<0x96>(_mm512_ternarylogic_epi64::<0x96>(a3, a8, a13), a18, a23);
        let c4 = _mm512_ternarylogic_epi64::<0x96>(_mm512_ternarylogic_epi64::<0x96>(a4, a9, a14), a19, a24);
        let d0 = _mm512_xor_si512(c4, _mm512_rol_epi64::<1>(c1));
        let d1 = _mm512_xor_si512(c0, _mm512_rol_epi64::<1>(c2));
        let d2 = _mm512_xor_si512(c1, _mm512_rol_epi64::<1>(c3));
        let d3 = _mm512_xor_si512(c2, _mm512_rol_epi64::<1>(c4));
        let d4 = _mm512_xor_si512(c3, _mm512_rol_epi64::<1>(c0));
        let b0 = _mm512_xor_si512(a0, d0);
        let b1 = _mm512_rol_epi64::<44>(_mm512_xor_si512(a6, d1));
        let b2 = _mm512_rol_epi64::<43>(_mm512_xor_si512(a12, d2));
        let b3 = _mm512_rol_epi64::<21>(_mm512_xor_si512(a18, d3));
        let b4 = _mm512_rol_epi64::<14>(_mm512_xor_si512(a24, d4));
        let b5 = _mm512_rol_epi64::<28>(_mm512_xor_si512(a3, d3));
        let b6 = _mm512_rol_epi64::<20>(_mm512_xor_si512(a9, d4));
        let b7 = _mm512_rol_epi64::<3>(_mm512_xor_si512(a10, d0));
        let b8 = _mm512_rol_epi64::<45>(_mm512_xor_si512(a16, d1));
        let b9 = _mm512_rol_epi64::<61>(_mm512_xor_si512(a22, d2));
        let b10 = _mm512_rol_epi64::<1>(_mm512_xor_si512(a1, d1));
        let b11 = _mm512_rol_epi64::<6>(_mm512_xor_si512(a7, d2));
        let b12 = _mm512_rol_epi64::<25>(_mm512_xor_si512(a13, d3));
        let b13 = _mm512_rol_epi64::<8>(_mm512_xor_si512(a19, d4));
        let b14 = _mm512_rol_epi64::<18>(_mm512_xor_si512(a20, d0));
        let b15 = _mm512_rol_epi64::<27>(_mm512_xor_si512(a4, d4));
        let b16 = _mm512_rol_epi64::<36>(_mm512_xor_si512(a5, d0));
        let b17 = _mm512_rol_epi64::<10>(_mm512_xor_si512(a11, d1));
        let b18 = _mm512_rol_epi64::<15>(_mm512_xor_si512(a17, d2));
        let b19 = _mm512_rol_epi64::<56>(_mm512_xor_si512(a23, d3));
        let b20 = _mm512_rol_epi64::<62>(_mm512_xor_si512(a2, d2));
        let b21 = _mm512_rol_epi64::<55>(_mm512_xor_si512(a8, d3));
        let b22 = _mm512_rol_epi64::<39>(_mm512_xor_si512(a14, d4));
        let b23 = _mm512_rol_epi64::<41>(_mm512_xor_si512(a15, d0));
        let b24 = _mm512_rol_epi64::<2>(_mm512_xor_si512(a21, d1));
        a0 = _mm512_ternarylogic_epi64::<0xD2>(b0, b1, b2);
        a1 = _mm512_ternarylogic_epi64::<0xD2>(b1, b2, b3);
        a2 = _mm512_ternarylogic_epi64::<0xD2>(b2, b3, b4);
        a3 = _mm512_ternarylogic_epi64::<0xD2>(b3, b4, b0);
        a4 = _mm512_ternarylogic_epi64::<0xD2>(b4, b0, b1);
        a5 = _mm512_ternarylogic_epi64::<0xD2>(b5, b6, b7);
        a6 = _mm512_ternarylogic_epi64::<0xD2>(b6, b7, b8);
        a7 = _mm512_ternarylogic_epi64::<0xD2>(b7, b8, b9);
        a8 = _mm512_ternarylogic_epi64::<0xD2>(b8, b9, b5);
        a9 = _mm512_ternarylogic_epi64::<0xD2>(b9, b5, b6);
        a10 = _mm512_ternarylogic_epi64::<0xD2>(b10, b11, b12);
        a11 = _mm512_ternarylogic_epi64::<0xD2>(b11, b12, b13);
        a12 = _mm512_ternarylogic_epi64::<0xD2>(b12, b13, b14);
        a13 = _mm512_ternarylogic_epi64::<0xD2>(b13, b14, b10);
        a14 = _mm512_ternarylogic_epi64::<0xD2>(b14, b10, b11);
        a15 = _mm512_ternarylogic_epi64::<0xD2>(b15, b16, b17);
        a16 = _mm512_ternarylogic_epi64::<0xD2>(b16, b17, b18);
        a17 = _mm512_ternarylogic_epi64::<0xD2>(b17, b18, b19);
        a18 = _mm512_ternarylogic_epi64::<0xD2>(b18, b19, b15);
        a19 = _mm512_ternarylogic_epi64::<0xD2>(b19, b15, b16);
        a20 = _mm512_ternarylogic_epi64::<0xD2>(b20, b21, b22);
        a21 = _mm512_ternarylogic_epi64::<0xD2>(b21, b22, b23);
        a22 = _mm512_ternarylogic_epi64::<0xD2>(b22, b23, b24);
        a23 = _mm512_ternarylogic_epi64::<0xD2>(b23, b24, b20);
        a24 = _mm512_ternarylogic_epi64::<0xD2>(b24, b20, b21);
        a0 = _mm512_xor_si512(a0, k);
    }
    _mm512_storeu_si512(s[0].as_mut_ptr().cast(), a0);
    _mm512_storeu_si512(s[1].as_mut_ptr().cast(), a1);
    _mm512_storeu_si512(s[2].as_mut_ptr().cast(), a2);
    _mm512_storeu_si512(s[3].as_mut_ptr().cast(), a3);
    _mm512_storeu_si512(s[4].as_mut_ptr().cast(), a4);
    _mm512_storeu_si512(s[5].as_mut_ptr().cast(), a5);
    _mm512_storeu_si512(s[6].as_mut_ptr().cast(), a6);
    _mm512_storeu_si512(s[7].as_mut_ptr().cast(), a7);
    _mm512_storeu_si512(s[8].as_mut_ptr().cast(), a8);
    _mm512_storeu_si512(s[9].as_mut_ptr().cast(), a9);
    _mm512_storeu_si512(s[10].as_mut_ptr().cast(), a10);
    _mm512_storeu_si512(s[11].as_mut_ptr().cast(), a11);
    _mm512_storeu_si512(s[12].as_mut_ptr().cast(), a12);
    _mm512_storeu_si512(s[13].as_mut_ptr().cast(), a13);
    _mm512_storeu_si512(s[14].as_mut_ptr().cast(), a14);
    _mm512_storeu_si512(s[15].as_mut_ptr().cast(), a15);
    _mm512_storeu_si512(s[16].as_mut_ptr().cast(), a16);
    _mm512_storeu_si512(s[17].as_mut_ptr().cast(), a17);
    _mm512_storeu_si512(s[18].as_mut_ptr().cast(), a18);
    _mm512_storeu_si512(s[19].as_mut_ptr().cast(), a19);
    _mm512_storeu_si512(s[20].as_mut_ptr().cast(), a20);
    _mm512_storeu_si512(s[21].as_mut_ptr().cast(), a21);
    _mm512_storeu_si512(s[22].as_mut_ptr().cast(), a22);
    _mm512_storeu_si512(s[23].as_mut_ptr().cast(), a23);
    _mm512_storeu_si512(s[24].as_mut_ptr().cast(), a24);
}

#[cfg(all(feature = "std", target_arch = "x86_64"))]
#[target_feature(enable = "avx2")]
unsafe fn rounds_avx2(s: &mut [[u64; WAYS]; 25]) {
    use core::arch::x86_64::*;
    for half in [0usize, 4] {
        let mut a0 = _mm256_loadu_si256(s[0][half..].as_ptr().cast());
        let mut a1 = _mm256_loadu_si256(s[1][half..].as_ptr().cast());
        let mut a2 = _mm256_loadu_si256(s[2][half..].as_ptr().cast());
        let mut a3 = _mm256_loadu_si256(s[3][half..].as_ptr().cast());
        let mut a4 = _mm256_loadu_si256(s[4][half..].as_ptr().cast());
        let mut a5 = _mm256_loadu_si256(s[5][half..].as_ptr().cast());
        let mut a6 = _mm256_loadu_si256(s[6][half..].as_ptr().cast());
        let mut a7 = _mm256_loadu_si256(s[7][half..].as_ptr().cast());
        let mut a8 = _mm256_loadu_si256(s[8][half..].as_ptr().cast());
        let mut a9 = _mm256_loadu_si256(s[9][half..].as_ptr().cast());
        let mut a10 = _mm256_loadu_si256(s[10][half..].as_ptr().cast());
        let mut a11 = _mm256_loadu_si256(s[11][half..].as_ptr().cast());
        let mut a12 = _mm256_loadu_si256(s[12][half..].as_ptr().cast());
        let mut a13 = _mm256_loadu_si256(s[13][half..].as_ptr().cast());
        let mut a14 = _mm256_loadu_si256(s[14][half..].as_ptr().cast());
        let mut a15 = _mm256_loadu_si256(s[15][half..].as_ptr().cast());
        let mut a16 = _mm256_loadu_si256(s[16][half..].as_ptr().cast());
        let mut a17 = _mm256_loadu_si256(s[17][half..].as_ptr().cast());
        let mut a18 = _mm256_loadu_si256(s[18][half..].as_ptr().cast());
        let mut a19 = _mm256_loadu_si256(s[19][half..].as_ptr().cast());
        let mut a20 = _mm256_loadu_si256(s[20][half..].as_ptr().cast());
        let mut a21 = _mm256_loadu_si256(s[21][half..].as_ptr().cast());
        let mut a22 = _mm256_loadu_si256(s[22][half..].as_ptr().cast());
        let mut a23 = _mm256_loadu_si256(s[23][half..].as_ptr().cast());
        let mut a24 = _mm256_loadu_si256(s[24][half..].as_ptr().cast());
        for rc in RC {
            let k = _mm256_set1_epi64x(rc as i64);
            let c0 = _mm256_xor_si256(_mm256_xor_si256(_mm256_xor_si256(a0, a5), _mm256_xor_si256(a10, a15)), a20);
            let c1 = _mm256_xor_si256(_mm256_xor_si256(_mm256_xor_si256(a1, a6), _mm256_xor_si256(a11, a16)), a21);
            let c2 = _mm256_xor_si256(_mm256_xor_si256(_mm256_xor_si256(a2, a7), _mm256_xor_si256(a12, a17)), a22);
            let c3 = _mm256_xor_si256(_mm256_xor_si256(_mm256_xor_si256(a3, a8), _mm256_xor_si256(a13, a18)), a23);
            let c4 = _mm256_xor_si256(_mm256_xor_si256(_mm256_xor_si256(a4, a9), _mm256_xor_si256(a14, a19)), a24);
            let d0 = _mm256_xor_si256(c4, _mm256_or_si256(_mm256_slli_epi64::<1>(c1), _mm256_srli_epi64::<63>(c1)));
            let d1 = _mm256_xor_si256(c0, _mm256_or_si256(_mm256_slli_epi64::<1>(c2), _mm256_srli_epi64::<63>(c2)));
            let d2 = _mm256_xor_si256(c1, _mm256_or_si256(_mm256_slli_epi64::<1>(c3), _mm256_srli_epi64::<63>(c3)));
            let d3 = _mm256_xor_si256(c2, _mm256_or_si256(_mm256_slli_epi64::<1>(c4), _mm256_srli_epi64::<63>(c4)));
            let d4 = _mm256_xor_si256(c3, _mm256_or_si256(_mm256_slli_epi64::<1>(c0), _mm256_srli_epi64::<63>(c0)));
            let b0 = _mm256_xor_si256(a0, d0);
            let b1 = _mm256_or_si256(_mm256_slli_epi64::<44>(_mm256_xor_si256(a6, d1)), _mm256_srli_epi64::<20>(_mm256_xor_si256(a6, d1)));
            let b2 = _mm256_or_si256(_mm256_slli_epi64::<43>(_mm256_xor_si256(a12, d2)), _mm256_srli_epi64::<21>(_mm256_xor_si256(a12, d2)));
            let b3 = _mm256_or_si256(_mm256_slli_epi64::<21>(_mm256_xor_si256(a18, d3)), _mm256_srli_epi64::<43>(_mm256_xor_si256(a18, d3)));
            let b4 = _mm256_or_si256(_mm256_slli_epi64::<14>(_mm256_xor_si256(a24, d4)), _mm256_srli_epi64::<50>(_mm256_xor_si256(a24, d4)));
            let b5 = _mm256_or_si256(_mm256_slli_epi64::<28>(_mm256_xor_si256(a3, d3)), _mm256_srli_epi64::<36>(_mm256_xor_si256(a3, d3)));
            let b6 = _mm256_or_si256(_mm256_slli_epi64::<20>(_mm256_xor_si256(a9, d4)), _mm256_srli_epi64::<44>(_mm256_xor_si256(a9, d4)));
            let b7 = _mm256_or_si256(_mm256_slli_epi64::<3>(_mm256_xor_si256(a10, d0)), _mm256_srli_epi64::<61>(_mm256_xor_si256(a10, d0)));
            let b8 = _mm256_or_si256(_mm256_slli_epi64::<45>(_mm256_xor_si256(a16, d1)), _mm256_srli_epi64::<19>(_mm256_xor_si256(a16, d1)));
            let b9 = _mm256_or_si256(_mm256_slli_epi64::<61>(_mm256_xor_si256(a22, d2)), _mm256_srli_epi64::<3>(_mm256_xor_si256(a22, d2)));
            let b10 = _mm256_or_si256(_mm256_slli_epi64::<1>(_mm256_xor_si256(a1, d1)), _mm256_srli_epi64::<63>(_mm256_xor_si256(a1, d1)));
            let b11 = _mm256_or_si256(_mm256_slli_epi64::<6>(_mm256_xor_si256(a7, d2)), _mm256_srli_epi64::<58>(_mm256_xor_si256(a7, d2)));
            let b12 = _mm256_or_si256(_mm256_slli_epi64::<25>(_mm256_xor_si256(a13, d3)), _mm256_srli_epi64::<39>(_mm256_xor_si256(a13, d3)));
            let b13 = _mm256_or_si256(_mm256_slli_epi64::<8>(_mm256_xor_si256(a19, d4)), _mm256_srli_epi64::<56>(_mm256_xor_si256(a19, d4)));
            let b14 = _mm256_or_si256(_mm256_slli_epi64::<18>(_mm256_xor_si256(a20, d0)), _mm256_srli_epi64::<46>(_mm256_xor_si256(a20, d0)));
            let b15 = _mm256_or_si256(_mm256_slli_epi64::<27>(_mm256_xor_si256(a4, d4)), _mm256_srli_epi64::<37>(_mm256_xor_si256(a4, d4)));
            let b16 = _mm256_or_si256(_mm256_slli_epi64::<36>(_mm256_xor_si256(a5, d0)), _mm256_srli_epi64::<28>(_mm256_xor_si256(a5, d0)));
            let b17 = _mm256_or_si256(_mm256_slli_epi64::<10>(_mm256_xor_si256(a11, d1)), _mm256_srli_epi64::<54>(_mm256_xor_si256(a11, d1)));
            let b18 = _mm256_or_si256(_mm256_slli_epi64::<15>(_mm256_xor_si256(a17, d2)), _mm256_srli_epi64::<49>(_mm256_xor_si256(a17, d2)));
            let b19 = _mm256_or_si256(_mm256_slli_epi64::<56>(_mm256_xor_si256(a23, d3)), _mm256_srli_epi64::<8>(_mm256_xor_si256(a23, d3)));
            let b20 = _mm256_or_si256(_mm256_slli_epi64::<62>(_mm256_xor_si256(a2, d2)), _mm256_srli_epi64::<2>(_mm256_xor_si256(a2, d2)));
            let b21 = _mm256_or_si256(_mm256_slli_epi64::<55>(_mm256_xor_si256(a8, d3)), _mm256_srli_epi64::<9>(_mm256_xor_si256(a8, d3)));
            let b22 = _mm256_or_si256(_mm256_slli_epi64::<39>(_mm256_xor_si256(a14, d4)), _mm256_srli_epi64::<25>(_mm256_xor_si256(a14, d4)));
            let b23 = _mm256_or_si256(_mm256_slli_epi64::<41>(_mm256_xor_si256(a15, d0)), _mm256_srli_epi64::<23>(_mm256_xor_si256(a15, d0)));
            let b24 = _mm256_or_si256(_mm256_slli_epi64::<2>(_mm256_xor_si256(a21, d1)), _mm256_srli_epi64::<62>(_mm256_xor_si256(a21, d1)));
            a0 = _mm256_xor_si256(b0, _mm256_andnot_si256(b1, b2));
            a1 = _mm256_xor_si256(b1, _mm256_andnot_si256(b2, b3));
            a2 = _mm256_xor_si256(b2, _mm256_andnot_si256(b3, b4));
            a3 = _mm256_xor_si256(b3, _mm256_andnot_si256(b4, b0));
            a4 = _mm256_xor_si256(b4, _mm256_andnot_si256(b0, b1));
            a5 = _mm256_xor_si256(b5, _mm256_andnot_si256(b6, b7));
            a6 = _mm256_xor_si256(b6, _mm256_andnot_si256(b7, b8));
            a7 = _mm256_xor_si256(b7, _mm256_andnot_si256(b8, b9));
            a8 = _mm256_xor_si256(b8, _mm256_andnot_si256(b9, b5));
            a9 = _mm256_xor_si256(b9, _mm256_andnot_si256(b5, b6));
            a10 = _mm256_xor_si256(b10, _mm256_andnot_si256(b11, b12));
            a11 = _mm256_xor_si256(b11, _mm256_andnot_si256(b12, b13));
            a12 = _mm256_xor_si256(b12, _mm256_andnot_si256(b13, b14));
            a13 = _mm256_xor_si256(b13, _mm256_andnot_si256(b14, b10));
            a14 = _mm256_xor_si256(b14, _mm256_andnot_si256(b10, b11));
            a15 = _mm256_xor_si256(b15, _mm256_andnot_si256(b16, b17));
            a16 = _mm256_xor_si256(b16, _mm256_andnot_si256(b17, b18));
            a17 = _mm256_xor_si256(b17, _mm256_andnot_si256(b18, b19));
            a18 = _mm256_xor_si256(b18, _mm256_andnot_si256(b19, b15));
            a19 = _mm256_xor_si256(b19, _mm256_andnot_si256(b15, b16));
            a20 = _mm256_xor_si256(b20, _mm256_andnot_si256(b21, b22));
            a21 = _mm256_xor_si256(b21, _mm256_andnot_si256(b22, b23));
            a22 = _mm256_xor_si256(b22, _mm256_andnot_si256(b23, b24));
            a23 = _mm256_xor_si256(b23, _mm256_andnot_si256(b24, b20));
            a24 = _mm256_xor_si256(b24, _mm256_andnot_si256(b20, b21));
            a0 = _mm256_xor_si256(a0, k);
        }
        _mm256_storeu_si256(s[0][half..].as_mut_ptr().cast(), a0);
        _mm256_storeu_si256(s[1][half..].as_mut_ptr().cast(), a1);
        _mm256_storeu_si256(s[2][half..].as_mut_ptr().cast(), a2);
        _mm256_storeu_si256(s[3][half..].as_mut_ptr().cast(), a3);
        _mm256_storeu_si256(s[4][half..].as_mut_ptr().cast(), a4);
        _mm256_storeu_si256(s[5][half..].as_mut_ptr().cast(), a5);
        _mm256_storeu_si256(s[6][half..].as_mut_ptr().cast(), a6);
        _mm256_storeu_si256(s[7][half..].as_mut_ptr().cast(), a7);
        _mm256_storeu_si256(s[8][half..].as_mut_ptr().cast(), a8);
        _mm256_storeu_si256(s[9][half..].as_mut_ptr().cast(), a9);
        _mm256_storeu_si256(s[10][half..].as_mut_ptr().cast(), a10);
        _mm256_storeu_si256(s[11][half..].as_mut_ptr().cast(), a11);
        _mm256_storeu_si256(s[12][half..].as_mut_ptr().cast(), a12);
        _mm256_storeu_si256(s[13][half..].as_mut_ptr().cast(), a13);
        _mm256_storeu_si256(s[14][half..].as_mut_ptr().cast(), a14);
        _mm256_storeu_si256(s[15][half..].as_mut_ptr().cast(), a15);
        _mm256_storeu_si256(s[16][half..].as_mut_ptr().cast(), a16);
        _mm256_storeu_si256(s[17][half..].as_mut_ptr().cast(), a17);
        _mm256_storeu_si256(s[18][half..].as_mut_ptr().cast(), a18);
        _mm256_storeu_si256(s[19][half..].as_mut_ptr().cast(), a19);
        _mm256_storeu_si256(s[20][half..].as_mut_ptr().cast(), a20);
        _mm256_storeu_si256(s[21][half..].as_mut_ptr().cast(), a21);
        _mm256_storeu_si256(s[22][half..].as_mut_ptr().cast(), a22);
        _mm256_storeu_si256(s[23][half..].as_mut_ptr().cast(), a23);
        _mm256_storeu_si256(s[24][half..].as_mut_ptr().cast(), a24);
    }
}

/// `permute` on `WAYS` states at once: AVX-512 or AVX2 on x86_64, FEAT_SHA3 or NEON on aarch64
/// (checked at run time, `simd::level`), portable code otherwise; SIMD128 in a wasm32 build with it.
#[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
pub fn permute_many(s: &mut [[u64; WAYS]; 25]) {
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    {
        let level = crate::simd::level();
        if level == 2 {
            // SAFETY: level 2 means the processor has AVX-512F.
            return unsafe { rounds_avx512(s) };
        }
        if level == 1 {
            // SAFETY: level 1 or above means the processor has AVX2.
            return unsafe { rounds_avx2(s) };
        }
    }
    #[cfg(all(feature = "std", target_arch = "aarch64"))]
    {
        let level = crate::simd::level();
        if level == 2 {
            // SAFETY: level 2 on aarch64 means the processor has FEAT_SHA3,
            // and NEON with it.
            return unsafe { crate::keccak_neon::rounds_sha3(s) };
        }
        if level == 1 {
            // SAFETY: level 1 or above on aarch64 means the processor has NEON.
            return unsafe { crate::keccak_neon::rounds_neon(s) };
        }
    }
    for j in 0..WAYS {
        let mut one: [u64; 25] = core::array::from_fn(|i| s[i][j]);
        permute(&mut one);
        (0..25).for_each(|i| s[i][j] = one[i]);
    }
}
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
pub use crate::keccak_wasm::rounds_simd128 as permute_many;

/// An absorbing Keccak-256 sponge.
#[derive(Clone, Default)]
pub struct Keccak {
    state: [u64; 25],
    pos: usize,
}

impl Keccak {
    pub fn update(&mut self, mut data: &[u8]) {
        // Whole lanes while the sponge is lane-aligned, then byte by byte.
        while self.pos % 8 == 0 && data.len() >= 8 {
            let (lane, rest) = data.split_at(8);
            let mut w = [0u8; 8];
            w.copy_from_slice(lane);
            self.state[self.pos / 8] ^= u64::from_le_bytes(w);
            self.pos += 8;
            if self.pos == RATE {
                permute(&mut self.state);
                self.pos = 0;
            }
            data = rest;
        }
        for &b in data {
            self.state[self.pos / 8] ^= (b as u64) << (8 * (self.pos % 8));
            self.pos += 1;
            if self.pos == RATE {
                permute(&mut self.state);
                self.pos = 0;
            }
        }
    }

    pub fn finalize(mut self) -> [u8; 32] {
        self.state[self.pos / 8] ^= 0x01u64 << (8 * (self.pos % 8));
        self.state[(RATE - 1) / 8] ^= 0x80u64 << (8 * ((RATE - 1) % 8));
        permute(&mut self.state);
        let mut out = [0u8; 32];
        for (i, lane) in self.state[..4].iter().enumerate() {
            out[8 * i..8 * i + 8].copy_from_slice(&lane.to_le_bytes());
        }
        out
    }
}

/// Keccak-256 of each message, eight equal-length messages a permutation
/// (`permute_many`); a last group short of eight, or of unequal lengths,
/// one at a time.
pub fn keccak256_many(msgs: &[&[u8]]) -> alloc::vec::Vec<[u8; 32]> {
    let mut out = alloc::vec::Vec::with_capacity(msgs.len());
    for group in msgs.chunks(WAYS) {
        let len = group[0].len();
        if group.len() < WAYS || group.iter().any(|m| m.len() != len) {
            out.extend(group.iter().map(|m| keccak256(m)));
            continue;
        }
        let mut s = [[0u64; WAYS]; 25];
        let mut off = 0;
        // Whole blocks, then the last partial block with its padding.
        while len - off >= RATE {
            for (j, m) in group.iter().enumerate() {
                for i in 0..RATE / 8 {
                    let w = &m[off + 8 * i..off + 8 * i + 8];
                    s[i][j] ^= u64::from_le_bytes([w[0], w[1], w[2], w[3], w[4], w[5], w[6], w[7]]);
                }
            }
            permute_many(&mut s);
            off += RATE;
        }
        let rest = len - off;
        for (j, m) in group.iter().enumerate() {
            let mut block = [0u8; RATE];
            block[..rest].copy_from_slice(&m[off..]);
            block[rest] ^= 0x01;
            block[RATE - 1] ^= 0x80;
            for i in 0..RATE / 8 {
                let w = &block[8 * i..8 * i + 8];
                s[i][j] ^= u64::from_le_bytes([w[0], w[1], w[2], w[3], w[4], w[5], w[6], w[7]]);
            }
        }
        permute_many(&mut s);
        for j in 0..WAYS {
            let mut d = [0u8; 32];
            for i in 0..4 {
                d[8 * i..8 * i + 8].copy_from_slice(&s[i][j].to_le_bytes());
            }
            out.push(d);
        }
    }
    out
}

/// Keccak-256 of `count` messages of `words` 8-byte words each, word w of
/// message m given as the lane it is absorbed as (`lane(m, w)`, its bytes
/// little-endian), eight messages a permutation; a last group short of eight
/// one at a time. No message is laid out in memory.
pub fn keccak256_lanes_many(
    count: usize,
    words: usize,
    lane: impl Fn(usize, usize) -> u64,
) -> alloc::vec::Vec<[u8; 32]> {
    const R: usize = RATE / 8;
    let mut out = alloc::vec::Vec::with_capacity(count);
    let full = count / WAYS * WAYS;
    for base in (0..full).step_by(WAYS) {
        let mut s = [[0u64; WAYS]; 25];
        let mut w = 0;
        while words - w >= R {
            for (i, row) in s.iter_mut().take(R).enumerate() {
                for (j, x) in row.iter_mut().enumerate() {
                    *x ^= lane(base + j, w + i);
                }
            }
            permute_many(&mut s);
            w += R;
        }
        let rest = words - w;
        for (i, row) in s.iter_mut().take(rest).enumerate() {
            for (j, x) in row.iter_mut().enumerate() {
                *x ^= lane(base + j, w + i);
            }
        }
        s[rest] = core::array::from_fn(|j| s[rest][j] ^ 0x01);
        s[R - 1] = core::array::from_fn(|j| s[R - 1][j] ^ (0x80u64 << 56));
        permute_many(&mut s);
        for j in 0..WAYS {
            let mut d = [0u8; 32];
            for i in 0..4 {
                d[8 * i..8 * i + 8].copy_from_slice(&s[i][j].to_le_bytes());
            }
            out.push(d);
        }
    }
    for m in full..count {
        let bytes: alloc::vec::Vec<u8> = (0..words).flat_map(|w| lane(m, w).to_le_bytes()).collect();
        out.push(keccak256(&bytes));
    }
    out
}

/// Keccak-256 of `data`.
pub fn keccak256(data: &[u8]) -> [u8; 32] {
    let mut k = Keccak::default();
    k.update(data);
    k.finalize()
}

#[cfg(all(test, feature = "std"))]
mod tests {
    extern crate std;
    use super::*;

    fn states(seed: u64) -> [[u64; WAYS]; 25] {
        let mut x = seed;
        core::array::from_fn(|_| {
            core::array::from_fn(|_| {
                x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                x
            })
        })
    }

    fn one_by_one(mut s: [[u64; WAYS]; 25]) -> [[u64; WAYS]; 25] {
        for j in 0..WAYS {
            let mut one: [u64; 25] = core::array::from_fn(|i| s[i][j]);
            permute(&mut one);
            for (i, v) in one.iter().enumerate() {
                s[i][j] = *v;
            }
        }
        s
    }

    #[test]
    fn every_path_permutes_as_the_scalar_one() {
        for seed in 0..64 {
            let want = one_by_one(states(seed));
            let mut got = states(seed);
            permute_many(&mut got);
            assert_eq!(got, want, "permute_many");
            #[cfg(target_arch = "x86_64")]
            {
                if std::is_x86_feature_detected!("avx512f") {
                    let mut got = states(seed);
                    // SAFETY: the processor has AVX-512F.
                    unsafe { rounds_avx512(&mut got) };
                    assert_eq!(got, want, "AVX-512");
                }
                if std::is_x86_feature_detected!("avx2") {
                    let mut got = states(seed);
                    // SAFETY: the processor has AVX2.
                    unsafe { rounds_avx2(&mut got) };
                    assert_eq!(got, want, "AVX2");
                }
            }
            #[cfg(target_arch = "aarch64")]
            {
                if std::arch::is_aarch64_feature_detected!("sha3") {
                    let mut got = states(seed);
                    // SAFETY: the processor has FEAT_SHA3.
                    unsafe { crate::keccak_neon::rounds_sha3(&mut got) };
                    assert_eq!(got, want, "SHA3");
                }
                if std::arch::is_aarch64_feature_detected!("neon") {
                    let mut got = states(seed);
                    // SAFETY: the processor has NEON.
                    unsafe { crate::keccak_neon::rounds_neon(&mut got) };
                    assert_eq!(got, want, "NEON");
                }
            }
        }
    }
}
