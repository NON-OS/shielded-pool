// NONOS Operating System (AGPL-3.0-or-later)
//! The row-major coset transform against the column-by-column one.

use stark8::ntt::{coset_evals, coset_rows, twiddles};
use stark8::Fp;

#[test]
fn every_column_at_once_is_each_column_alone() {
    let mut x = 9u64;
    let mut next = || {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        Fp::new(x >> 1)
    };
    for log_n in 0..=10 {
        let n = 1usize << log_n;
        for w in [1, 3, 51] {
            let cols: Vec<Vec<Fp>> = (0..w).map(|c| (0..(n - c.min(n - 1) / 2)).map(|_| next()).collect()).collect();
            let s = next();
            let rows = coset_rows(&cols, s, n, &twiddles(n, false));
            for (c, col) in cols.iter().enumerate() {
                let want = coset_evals(col, s, n);
                let got: Vec<Fp> = (0..n).map(|k| rows[k * w + c]).collect();
                assert_eq!(got, want, "n {n} w {w} column {c}");
            }
        }
    }
}
