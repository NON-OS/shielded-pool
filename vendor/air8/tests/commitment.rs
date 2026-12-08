// NONOS Operating System (AGPL-3.0-or-later)
//! The owner tag and the commitment as one compression each: their inputs
//! are kept apart by lane 7, a commitment's input reads back as one value
//! and one asset, the asset's top limb is bounded where it enters lane 7,
//! and a membership path is exactly DEPTH levels from the commitment to R_mem.

use air8::shield::air::TransferAir;
use air8::shield::expr::E;
use air8::shield::fixture::example;
use air8::shield::hash::{cm, cm_lane7, tag, Asset, Digest, CM, T};
use air8::shield::layout::public::{ASSET, ASSET_BITS, R_MEM};
use air8::shield::layout::{output_row, CM_BLOCK, DEPTH, DUMMY, LANE, PATH_BLOCK};
use stark8::poseidon2::compress;
use stark8::Fp;

fn lanes(x: [u64; 4]) -> Digest {
    x.map(Fp::new)
}

/// A commitment input's second half, read back: None unless lane 7 carries
/// the commitment tag over a limb below 2^48 and every other part is in
/// range.
fn parse(h: [Fp; 4]) -> Option<(u64, Asset)> {
    let top = h[3].value().checked_sub(CM << ASSET_BITS[2])?;
    let ok = h[0].value() >> 61 == 0
        && h[1].value() >> ASSET_BITS[0] == 0
        && h[2].value() >> ASSET_BITS[1] == 0
        && top >> ASSET_BITS[2] == 0;
    ok.then(|| (h[0].value(), [h[1], h[2], Fp::new(top)]))
}

#[test]
fn a_commitment_input_differing_only_in_its_tag_bits_commits_differently() {
    let t = lanes([11, 12, 13, 14]);
    let (v, a) = (500u64, [7u64, 8, 9].map(Fp::new));
    let c = cm(&t, v, &a);
    for other_tag in [0u64, 2, 3, 6, 0xFFFF] {
        let lane7 = a[2] + Fp::new(other_tag << ASSET_BITS[2]);
        assert_ne!(
            compress(&t, &[Fp::new(v), a[0], a[1], lane7]),
            c,
            "tag {other_tag}"
        );
    }
    // The owner tag's domain: lane 7 the constant T, never a commitment's.
    let (p, r) = (lanes([1, 2, 3, 4]), [5u64, 6, 7].map(Fp::new));
    let t2 = tag(&p, &r);
    assert_eq!(t2, compress(&p, &[r[0], r[1], r[2], Fp::new(T)]));
    assert_ne!(t2, compress(&p, &[r[0], r[1], r[2], Fp::ZERO]));
    assert!(
        T < CM << ASSET_BITS[2],
        "the owner tag's lane 7 is below every commitment's"
    );
}

#[test]
fn a_commitment_input_reads_back_as_one_value_and_one_asset() {
    let top = [(1u64 << 56) - 1, (1 << 56) - 1, (1 << 48) - 1];
    let mut s = 3u64;
    let mut next = |bits: u32| {
        s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        s >> (64 - bits)
    };
    let mut cases: Vec<(u64, [u64; 3])> =
        vec![(0, [0, 0, 0]), ((1 << 61) - 1, top), (1, [0, 0, 1])];
    for _ in 0..10_000 {
        cases.push((next(61), [next(56), next(56), next(48)]));
    }
    for (v, a) in cases {
        let a = a.map(Fp::new);
        let h = [Fp::new(v), a[0], a[1], cm_lane7(a[2])];
        assert_eq!(parse(h), Some((v, a)), "v {v}");
    }
    // Lane 7 out of the commitment's range parses as nothing: below the tag,
    // or a limb at 2^48 or past it.
    assert_eq!(parse([Fp::ZERO, Fp::ZERO, Fp::ZERO, Fp::new(T)]), None);
    assert_eq!(
        parse([Fp::ZERO, Fp::ZERO, Fp::ZERO, Fp::new((CM + 1) << 48)]),
        None
    );
}

#[test]
fn the_top_limb_is_bounded_where_it_enters_lane_7() {
    let mut words = example().words();
    words[ASSET + 2] = 1 << 48;
    assert!(
        TransferAir::new(&words).is_none(),
        "a limb at 2^48 is refused"
    );
    words[ASSET + 2] = (1 << 48) - 1;
    assert!(TransferAir::new(&words).is_some());
    // The lane-7 rule's constant is the limb under the tag, at most 2^49 - 1.
    let want = E::c(Fp::new(words[ASSET + 2])).plus(E::c(Fp::new(CM << 48)));
    let rules = air8::shield::rules(&words);
    let lane7 = |lane: usize| {
        rules.rules.iter().any(|(e, rows)| {
            rows.contains(&(output_row(CM_BLOCK - 1)))
                && *e == E::Next(LANE[lane] + 7).minus(want.clone())
        })
    };
    assert!(
        lane7(0),
        "input 0's commitment reads the bounded limb on lane 7"
    );
}

#[test]
fn every_membership_path_is_depth_levels_from_the_commitment_to_r_mem() {
    assert_eq!(DEPTH, 26);
    assert_eq!(
        PATH_BLOCK,
        CM_BLOCK + 1,
        "the path starts at the commitment's output"
    );
    let words = example().words();
    let rules = air8::shield::rules(&words);
    for lane in 0..2 {
        // output_is(lane, last, R_mem, scaled by 1 - dummy), lane by lane.
        let rows: Vec<&Vec<usize>> = (0..4)
            .filter_map(|i| {
                let want = E::c(Fp::ONE)
                    .minus(E::Cur(DUMMY[lane]))
                    .times(E::Cur(LANE[lane] + i).minus(E::c(Fp::new(words[R_MEM + i]))));
                rules.rules.iter().find(|(e, _)| *e == want).map(|(_, r)| r)
            })
            .collect();
        assert_eq!(rows.len(), 4, "lane {lane} checks all four lanes of R_mem");
        for r in rows {
            assert_eq!(
                r,
                &vec![output_row(PATH_BLOCK + DEPTH - 1)],
                "lane {lane}: R_mem at the last level only"
            );
        }
    }
}

#[test]
fn the_compiled_rules_evaluate_as_the_rules() {
    use air8::shield::expr::Program;
    use air8::shield::layout::COLUMNS;
    use stark8::Fp3;
    let words = example().words();
    let (exprs, _, _) = air8::shield::instantiate(&words);
    let prog = Program::new(&exprs);
    assert!(
        prog.len() < exprs.len() * 8,
        "shared subexpressions are merged"
    );
    let mut s = 17u64;
    let mut next = || {
        s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        Fp::new(s >> 1)
    };
    for _ in 0..50 {
        let cur: Vec<Fp> = (0..COLUMNS).map(|_| next()).collect();
        let nxt: Vec<Fp> = (0..COLUMNS).map(|_| next()).collect();
        let mut got = vec![Fp::ZERO; exprs.len()];
        prog.eval(&cur, &nxt, &mut got);
        let want: Vec<Fp> = exprs.iter().map(|e| e.eval(&cur, &nxt)).collect();
        assert_eq!(got, want);
        let mut lift =
            |v: &[Fp]| -> Vec<Fp3> { v.iter().map(|&x| Fp3::new(x, next(), next())).collect() };
        let (c3, n3) = (lift(&cur), lift(&nxt));
        let mut got3 = vec![Fp3::ZERO; exprs.len()];
        prog.eval(&c3, &n3, &mut got3);
        let want3: Vec<Fp3> = exprs.iter().map(|e| e.eval(&c3, &n3)).collect();
        assert_eq!(got3, want3);
    }
}

/// One tree depth everywhere: the circuit, the Python reference and the
/// pinned shape every verifier and the pool read.
#[test]
fn the_depth_is_one_number_everywhere() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/..");
    let py = std::fs::read_to_string(format!("{root}/ref/transfer_layout.py")).expect("ref layout");
    let line = py
        .lines()
        .find(|l| l.starts_with("NK_BLOCK, PK_BLOCK, T_BLOCK, CM_BLOCK, PATH_BLOCK, DEPTH"))
        .expect("the depth line");
    let ref_depth: usize = line
        .rsplit(',')
        .next()
        .expect("a value")
        .trim()
        .parse()
        .expect("a number");
    assert_eq!(ref_depth, DEPTH, "ref/transfer_layout.py");
    let shape = std::fs::read_to_string(format!("{root}/spec/t1/shape.txt")).expect("shape");
    let pinned: usize = shape
        .lines()
        .find_map(|l| l.strip_prefix("depth "))
        .expect("a depth line")
        .parse()
        .expect("a number");
    assert_eq!(pinned, DEPTH, "spec/t1/shape.txt");
    assert_eq!(
        air8::shield::layout::INSERT_DEPTH,
        DEPTH - air8::shield::layout::SUB_HEIGHT
    );
}
