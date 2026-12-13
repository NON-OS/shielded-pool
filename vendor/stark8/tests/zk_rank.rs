// NONOS Operating System (AGPL-3.0-or-later)

//! The trace masks cover what a proof shows of a column, counted over F_p.
//! A column is shown at q opened points, at the q points after them through
//! the composition, and at z and gz in F_p^3: 2q + 6 base values. The map
//! from the random rows to those values must have rank 2q + 6, at the T1 and
//! T2 sets and at smaller ones, for points drawn off the trace domain.

use stark8::fp::Fp;
use stark8::fp3::Fp3;
use stark8::stark::caps::{T1, T2};
use stark8::stark::zk;

/// A splitmix stream: base points and F_p^3 points, deterministic.
struct Draw(u64);

impl Draw {
    fn fp(&mut self) -> Fp {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        Fp::new((z ^ (z >> 31)) % stark8::fp::P)
    }
    fn fp3(&mut self) -> Fp3 {
        Fp3::new(self.fp(), self.fp(), self.fp())
    }
}

/// L_r(y) over the trace domain of n points, y in F_p^3:
/// g^r (y^n - 1) / (n (y - g^r)).
fn lagrange(y: Fp3, r: usize, n: usize, g: Fp) -> Fp3 {
    let gr = g.pow(r as u64);
    let num = y.pow(n as u64) - Fp3::ONE;
    let den = (y - Fp3::from_base(gr)).scale(Fp::new(n as u64));
    (num * den.inv()).scale(gr)
}

fn rank(mut m: Vec<Vec<Fp>>) -> usize {
    let cols = m.first().map_or(0, Vec::len);
    let mut r = 0;
    for c in 0..cols {
        let Some(p) = (r..m.len()).find(|&i| m[i][c] != Fp::ZERO) else {
            continue;
        };
        m.swap(r, p);
        let inv = m[r][c].inv();
        let pivot: Vec<Fp> = m[r].iter().map(|&v| v * inv).collect();
        for (i, row) in m.iter_mut().enumerate() {
            if i != r && row[c] != Fp::ZERO {
                let f = row[c];
                for (v, &p) in row.iter_mut().zip(&pivot) {
                    *v = *v - f * p;
                }
            }
        }
        m[r] = pivot;
        r += 1;
    }
    r
}

/// The rank of the random rows into the view of one column, and the view.
fn view_rank(log_rows: u32, queries: usize, margin: u32, seed: u64) -> (usize, usize) {
    let (n, g) = (1usize << log_rows, Fp::root_of_unity(log_rows));
    let masked: Vec<usize> = (n - zk::rows(queries, margin)..n).collect();
    let mut d = Draw(seed);
    let mut rows: Vec<Vec<Fp>> = Vec::new();
    for _ in 0..queries {
        // An opened point off H, and the point after it.
        let x = d.fp();
        for y in [x, x * g] {
            rows.push(
                masked
                    .iter()
                    .map(|&r| lagrange(Fp3::from_base(y), r, n, g).c[0])
                    .collect(),
            );
        }
    }
    let z = d.fp3();
    for y in [z, z * Fp3::from_base(g)] {
        let per: Vec<Fp3> = masked.iter().map(|&r| lagrange(y, r, n, g)).collect();
        for k in 0..3 {
            rows.push(per.iter().map(|v| v.c[k]).collect());
        }
    }
    let view = rows.len();
    (rank(rows), view)
}

#[test]
fn the_t1_masks_cover_its_view_over_the_base_field() {
    let (r, view) = view_rank(11, T1.queries, T1.zk_margin, 1);
    assert_eq!(view, 2 * T1.queries + 6);
    assert_eq!(r, view, "T1: rank {r} of {view}");
}

#[test]
fn the_t2_masks_cover_its_view_over_the_base_field() {
    let (r, view) = view_rank(11, T2.queries, T2.zk_margin, 5);
    assert_eq!((r, view), (2 * T2.queries + 6, 2 * T2.queries + 6));
}

#[test]
fn a_smaller_set_with_the_same_margin_is_covered_too() {
    for (log_rows, queries, seed) in [(8, 9, 2), (9, 13, 3), (10, 5, 4)] {
        let (r, view) = view_rank(log_rows, queries, T1.zk_margin, seed);
        assert_eq!(
            r, view,
            "2^{log_rows} rows, {queries} queries: rank {r} of {view}"
        );
    }
}

#[test]
fn the_margin_of_format_8_leaves_four_values_uncovered() {
    let (r, view) = view_rank(11, T1.queries, 2, 1);
    assert_eq!((r, view), (2 * T1.queries + 2, 2 * T1.queries + 6));
}
