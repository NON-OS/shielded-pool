// NONOS Operating System (AGPL-3.0-or-later)

//! The swap by a position bit with no branch (`tree::cswap`) gives what the
//! branch gave: (a, b) for a clear bit, (b, a) for a set one, only the low
//! bit read; `pick` and `pick_u64` select by a bit; and a walk with the
//! swap equals the branching walk on random paths.

use air8::shield::hash::{node, Digest};
use air8::shield::tree::{cswap, pick, pick_u64, walk};
use stark8::Fp;

/// splitmix64.
fn next(s: &mut u64) -> u64 {
    *s = s.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut z = *s;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

fn digest(s: &mut u64) -> Digest {
    core::array::from_fn(|_| Fp::new(next(s) % stark8::fp::P))
}

fn branching(leaf: Digest, index: u64, siblings: &[Digest]) -> Digest {
    siblings.iter().enumerate().fold(leaf, |h, (l, s)| {
        if index >> l & 1 == 1 {
            node(s, &h)
        } else {
            node(&h, s)
        }
    })
}

#[test]
fn the_swap_takes_both_orders_by_the_low_bit() {
    let mut s = 7;
    for _ in 0..1000 {
        let (a, b, bit) = (digest(&mut s), digest(&mut s), next(&mut s));
        let want = if bit & 1 == 1 { (b, a) } else { (a, b) };
        assert_eq!(cswap(&a, &b, bit), want);
    }
    let top = [Fp::new(stark8::fp::P - 1); 4];
    assert_eq!(cswap(&top, &[Fp::ZERO; 4], 1), ([Fp::ZERO; 4], top));
}

#[test]
fn pick_takes_yes_for_a_set_bit_and_no_for_a_clear_one() {
    let mut s = 3;
    for _ in 0..1000 {
        let (a, b, x, y) = (digest(&mut s), digest(&mut s), next(&mut s), next(&mut s));
        assert_eq!((pick(true, &a, &b), pick(false, &a, &b)), (a, b));
        assert_eq!((pick_u64(true, x, y), pick_u64(false, x, y)), (x, y));
    }
}

#[test]
fn a_walk_without_the_branch_equals_the_branching_walk() {
    let mut s = 26;
    for _ in 0..200 {
        let leaf = digest(&mut s);
        let siblings: Vec<Digest> = (0..26).map(|_| digest(&mut s)).collect();
        let index = next(&mut s) % (1 << 26);
        assert_eq!(
            walk(leaf, index, &siblings),
            branching(leaf, index, &siblings)
        );
    }
}
