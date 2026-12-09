// NONOS Operating System (AGPL-3.0-or-later)

//! The row butterfly of every path equals the scalar one.

extern crate std;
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
        let (mut x3, mut y3) = (x2.clone(), y2.clone());
        butterfly(&mut x1, &mut y1, t);
        scalar(&mut x2, &mut y2, t);
        assert_eq!((&x1, &y1), (&x2, &y2), "width {w}");
        #[cfg(target_arch = "x86_64")]
        if std::is_x86_feature_detected!("avx2") {
            // SAFETY: the processor has AVX2.
            unsafe { avx2::butterfly(&mut x3, &mut y3, t) };
            assert_eq!((x3, y3), (x2, y2), "AVX2, width {w}");
        }
    }
}
