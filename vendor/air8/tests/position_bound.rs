// NONOS Operating System (AGPL-3.0-or-later)

//! The position bound of `values::bounds` in the field arithmetic of the AIR,
//! against `lean/Shield/PositionBound.lean`: the gap 8n + 3 - pos, taken in
//! F_p, is below 2^61 exactly when pos < 8n + 4, for n below 2^23 (the insert
//! path) and pos below 2^26 (the position path).

use stark8::Fp;

const RANGE: u64 = 1 << 61;

fn fits(n: u64, pos: u64) -> bool {
    (Fp::new(8 * n + 3) - Fp::new(pos)).value() < RANGE
}

#[test]
fn the_gap_fits_exactly_below_8n_plus_4() {
    let mut s = 0x9e37_79b9_7f4a_7c15u64;
    let mut next = || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        s
    };
    let edges: [u64; 9] = [0, 1, 2, 3, 4, 5, 7, 8, (1 << 23) - 1];
    for &n in &edges {
        for pos in (8 * n).saturating_sub(4)..(8 * n + 12).min(1 << 26) {
            assert_eq!(fits(n, pos), pos < 8 * n + 4, "n {n} pos {pos}");
        }
        assert_eq!(fits(n, (1 << 26) - 1), (1 << 26) - 1 < 8 * n + 4);
    }
    for _ in 0..200_000 {
        let (n, pos) = (next() % (1 << 23), next() % (1 << 26));
        assert_eq!(fits(n, pos), pos < 8 * n + 4, "n {n} pos {pos}");
    }
}
