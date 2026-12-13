// NONOS Operating System (AGPL-3.0-or-later)

//! Keccak35 and its 35-byte transcript: every batched path agrees with W of
//! one message, the grind search with a linear one, and a proof under it
//! proves, crosses the compact wire and verifies, while a changed byte of a
//! digest anywhere refuses.

mod common;

use common::{air, trace, P};
use stark8::hash::wide::{wide, wide_lanes_many, wide_many};
use stark8::hash::{Challenger, Hash, Keccak35};
use stark8::keccak::keccak256;
use stark8::stark::{prove_with, verify_with};
use stark8::transcript_wide::Wide;
use stark8::wire::{decode_compact, encode_compact};
use stark8::Fp;

fn tagged(m: &[u8], t: u8) -> [u8; 32] {
    keccak256(&[m, &[t]].concat())
}

#[test]
fn w_is_two_tagged_keccaks() {
    for len in [0usize, 1, 31, 70, 135, 136, 137, 300] {
        let m: Vec<u8> = (0..len).map(|i| (i * 7 + len) as u8).collect();
        let d = wide(&m);
        assert_eq!(d[..32], tagged(&m, 0), "len {len}");
        assert_eq!(d[32..], tagged(&m, 1)[..3], "len {len}");
    }
}

#[test]
fn batched_lanes_and_messages_agree_with_one_at_a_time() {
    for words in [0usize, 1, 2, 15, 16, 17, 18, 33, 34, 35, 59, 61] {
        for count in [1usize, 7, 8, 9, 17] {
            let lane = |m: usize, w: usize| {
                (m as u64 * 0x9E37_79B9 + w as u64).wrapping_mul(0x2545_F491_4F6C_DD1D)
            };
            let got = wide_lanes_many(count, words, lane);
            let msgs: Vec<Vec<u8>> = (0..count)
                .map(|m| (0..words).flat_map(|w| lane(m, w).to_le_bytes()).collect())
                .collect();
            let refs: Vec<&[u8]> = msgs.iter().map(|m| m.as_slice()).collect();
            let want: Vec<_> = refs.iter().map(|m| wide(m)).collect();
            assert_eq!(got, want, "words {words} count {count}");
            assert_eq!(wide_many(&refs), want);
        }
    }
    let rows: Vec<Vec<Fp>> = (0..11)
        .map(|r| (0..13).map(|c| Fp::new(r * 100 + c)).collect())
        .collect();
    let refs: Vec<&[Fp]> = rows.iter().map(|r| r.as_slice()).collect();
    let one: Vec<_> = refs.iter().map(|r| Keccak35::leaf(r)).collect();
    assert_eq!(Keccak35::leaves(&refs), one);
    let kids: Vec<_> = one.iter().take(8).copied().collect();
    let nodes: Vec<_> = kids.chunks(2).map(Keccak35::node).collect();
    assert_eq!(Keccak35::nodes(&kids, 2), nodes);
}

#[test]
fn the_batched_grind_finds_the_first_nonce_one_hash_finds() {
    for (label, bits) in [(&b"a"[..], 1), (b"b", 4), (b"c", 7), (b"d", 10), (b"e", 0)] {
        let t = Wide::new(label);
        let want = (0u64..).find(|&n| t.pow_ok(n, bits)).unwrap_or(0);
        assert_eq!(t.first_pass(0, 1 << 20, bits), Some(want), "bits {bits}");
        assert_eq!(t.first_pass(want + 1, want + 1, bits), None);
        let after = (want + 1..).find(|&n| t.pow_ok(n, bits)).unwrap_or(0);
        assert_eq!(
            t.first_pass(want + 1, 1 << 22, bits),
            Some(after),
            "from an odd start"
        );
        let mut c = t.clone();
        assert_eq!(c.grind(bits), want);
        let mut v = t.clone();
        assert!(v.check_grind(want, bits));
        assert_eq!(c.state(), v.state());
    }
}

#[test]
fn a_keccak35_proof_proves_crosses_the_wire_and_verifies() {
    let (a, t) = (air(6, true), trace(6, true));
    let proof = prove_with::<Keccak35, _>(&a, &t, &P, b"wide entropy").expect("proves");
    assert_eq!(verify_with::<Keccak35, _>(&a, &proof, &P), Ok(()));
    // A Keccak proof of the same trace is not a Keccak35 one.
    let other = prove_with::<stark8::hash::Keccak, _>(&a, &t, &P, b"wide entropy").expect("proves");
    assert!(verify_with::<Keccak35, _>(&a, &other, &P).is_err());
    let bytes = encode_compact::<Keccak35, _>(&a, &P, &proof).expect("binary trees");
    let back = decode_compact::<Keccak35, _>(&bytes, &a, &P).expect("decodes");
    assert_eq!(back, proof);
    // Every byte of both roots (after the magic and the version), the last
    // three of each 35 included, binds.
    let at = stark8::wire::MAGIC.len() + 1;
    for i in [0usize, 5, 31, 32, 33, 34, 35, 66, 67, 68, 69] {
        let mut bad = bytes.clone();
        bad[at + i] ^= 1;
        let ok = decode_compact::<Keccak35, _>(&bad, &a, &P)
            .is_some_and(|p| verify_with::<Keccak35, _>(&a, &p, &P).is_ok());
        assert!(!ok, "root byte {i}");
    }
}
