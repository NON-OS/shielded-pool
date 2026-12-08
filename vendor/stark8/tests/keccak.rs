// NONOS Operating System (AGPL-3.0-or-later)
//! Keccak-256 against the Ethereum vectors and the format 7 engine's, at every
//! length across two rate boundaries.

use stark8::keccak::keccak256;

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

#[test]
fn known_answers() {
    assert_eq!(
        hex(&keccak256(b"")),
        "c5d2460186f7233c927e7db2dcc703c0e500b653ca82273b7bfad8045d85a470"
    );
    assert_eq!(
        hex(&keccak256(b"abc")),
        "4e03657aea45a94fc7d47ba826c8d667c0d1e6e33a64a036ec44f58fa12d6c45"
    );
}

#[test]
fn agrees_with_the_reference_at_every_length() {
    let data: Vec<u8> = (0..400u32).map(|i| (i * 31 + 7) as u8).collect();
    for n in 0..=data.len() {
        assert_eq!(
            keccak256(&data[..n]),
            nonos_stark::hash::keccak256(&data[..n]),
            "length {n}"
        );
    }
}

#[test]
fn eight_at_a_time_hashes_as_one_at_a_time() {
    for len in (0..300).chain([408, 432, 544, 680]) {
        let msgs: Vec<Vec<u8>> = (0..19u8)
            .map(|j| (0..len).map(|i| (i as u8).wrapping_mul(31) ^ j).collect())
            .collect();
        let refs: Vec<&[u8]> = msgs.iter().map(|m| m.as_slice()).collect();
        let want: Vec<[u8; 32]> = refs.iter().map(|m| stark8::keccak::keccak256(m)).collect();
        assert_eq!(stark8::keccak::keccak256_many(&refs), want, "length {len}");
    }
    let mixed: Vec<&[u8]> = vec![b"a", b"bb", b"a", b"a", b"a", b"a", b"a", b"a"];
    let want: Vec<[u8; 32]> = mixed.iter().map(|m| stark8::keccak::keccak256(m)).collect();
    assert_eq!(stark8::keccak::keccak256_many(&mixed), want, "unequal lengths");
}

#[test]
fn salted_rows_absorbed_as_lanes_are_the_salted_leaves() {
    use stark8::hash::{Hash, Keccak, Keccak25};
    use stark8::stark::salt::salted;
    use stark8::Fp;
    let mut x = 5u64;
    let mut next = || {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        Fp::new(x >> 1)
    };
    for width in [1usize, 15, 16, 17, 27, 51, 120] {
        for count in [1usize, 7, 8, 9, 23] {
            let salts: Vec<[Fp; 2]> = (0..count).map(|_| [next(), next()]).collect();
            let rows: Vec<Vec<Fp>> = (0..count).map(|_| (0..width).map(|_| next()).collect()).collect();
            let row = |k: usize| rows[k].as_slice();
            let want: Vec<_> = (0..count).map(|k| Keccak::leaf(&salted(&salts[k], &rows[k]))).collect();
            assert_eq!(Keccak::salted_leaves(&salts, width, &row), want, "width {width}, {count} rows");
            let want25: Vec<_> = (0..count).map(|k| Keccak25::leaf(&salted(&salts[k], &rows[k]))).collect();
            assert_eq!(Keccak25::salted_leaves(&salts, width, &row), want25);
        }
    }
}
