// NONOS Operating System (AGPL-3.0-or-later)
//! Fp::dot, reduced once, against the sum of reduced products.

use stark8::fp::P;
use stark8::Fp;

fn naive(a: &[Fp], b: &[Fp]) -> Fp {
    a.iter().zip(b).fold(Fp::ZERO, |s, (&x, &y)| s + x * y)
}

#[test]
fn one_reduction_is_the_sum_of_reduced_products() {
    let mut s = 11u64;
    let mut next = || {
        s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        s
    };
    for n in [0usize, 1, 2, 3, 51, 64, 200, 1000] {
        let top: Vec<Fp> = vec![Fp::new(P - 1); n];
        assert_eq!(Fp::dot(&top, &top), naive(&top, &top), "p - 1, n {n}");
        let edge = [0, 1, P - 1, P - 2, 1 << 32, (1 << 32) - 1, 1 << 63];
        let a: Vec<Fp> = (0..n).map(|i| Fp::new(edge[i % 7])).collect();
        let b: Vec<Fp> = (0..n).map(|i| Fp::new(edge[(i * 3 + 1) % 7])).collect();
        assert_eq!(Fp::dot(&a, &b), naive(&a, &b), "edges, n {n}");
        for _ in 0..50 {
            let a: Vec<Fp> = (0..n).map(|_| Fp::new(next())).collect();
            let b: Vec<Fp> = (0..n).map(|_| Fp::new(next())).collect();
            assert_eq!(Fp::dot(&a, &b), naive(&a, &b), "random, n {n}");
        }
    }
}
