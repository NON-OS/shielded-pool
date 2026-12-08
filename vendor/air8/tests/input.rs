// NONOS Operating System (AGPL-3.0-or-later)

//! NPW1 read back, the user transfer proved and verified at T1, and each
//! refusal before proving: a wrong path, a wrong key, a spent note, a
//! position past its bound, unbalanced values, and bytes that are not NPW1.

use air8::shield::air::TransferAir;
use air8::shield::check::{check, Refusal};
use air8::shield::encode::encode;
use air8::shield::input::{blank, parse, parse_into, Transfer};
use air8::shield::trace::trace;
use air8::shield::user::transfer;
use stark8::hash::Keccak25;
use stark8::stark::{prove_with, verify_with, T1};
use stark8::Fp;

fn refused(edit: impl Fn(&mut Transfer)) -> Result<(), Refusal> {
    let mut t = transfer();
    edit(&mut t);
    check(&t)
}

#[test]
fn npw1_reads_back_and_the_user_transfer_checks() {
    let t = transfer();
    let b = encode(&t);
    let back = parse(&b).expect("NPW1");
    assert_eq!(encode(&back), b);
    assert_eq!(back.w.words(), t.w.words());
    assert_eq!(check(&back), Ok(()));
}

#[test]
fn each_bad_witness_is_refused_before_proving() {
    assert_eq!(
        refused(|t| t.w.inputs[0].siblings[4][0] = t.w.inputs[0].siblings[4][0] + Fp::ONE),
        Err(Refusal::Path(0))
    );
    assert_eq!(
        refused(|t| t.w.sk[0] = t.w.sk[0] + Fp::ONE),
        Err(Refusal::Path(0))
    );
    assert_eq!(
        refused(|t| t.root[1] = t.root[1] + Fp::ONE),
        Err(Refusal::Path(0))
    );
    assert_eq!(
        refused(|t| t.root_old[0] = t.root_old[0] + Fp::ONE),
        Err(Refusal::Insert)
    );
    assert_eq!(refused(|t| t.spent.push(t.w.nf(1))), Err(Refusal::Spent(1)));
    assert_eq!(refused(|t| t.w.n = 4), Err(Refusal::Position(0)));
    assert_eq!(refused(|t| t.w.outputs[0].v += 1), Err(Refusal::Values));
    assert_eq!(refused(|t| t.w.fee += 1), Err(Refusal::Values));
}

#[test]
fn bytes_that_are_not_npw1_do_not_parse() {
    let b = encode(&transfer());
    assert!(parse(&b[..b.len() - 1]).is_none(), "short");
    assert!(parse(&[&b[..], &[0u8; 8]].concat()).is_none(), "long");
    let mut m = b.clone();
    m[0] = b'X';
    assert!(parse(&m).is_none(), "magic");
    let mut m = b.clone();
    m[6] = 32;
    assert!(parse(&m).is_none(), "depth");
    let mut m = b.clone();
    m[8..16].copy_from_slice(&u64::MAX.to_le_bytes());
    assert!(parse(&m).is_none(), "a word past p");
    let mut m = b.clone();
    m[8 + 8 * 7..8 + 8 * 8].copy_from_slice(&2u64.to_le_bytes());
    assert!(parse(&m).is_none(), "dummy neither 0 nor 1");
}

#[test]
fn the_user_transfer_proves_and_verifies_at_t1() {
    let t = transfer();
    let air = TransferAir::new(&t.w.words()).expect("words");
    let proof = prove_with::<Keccak25, _>(&air, &trace(&t.w), &T1, b"t1 user").expect("proves");
    assert_eq!(verify_with::<Keccak25, _>(&air, &proof, &T1), Ok(()));
}

/// No secret word is left in the slot a failed parse was given.
fn clean(w: &air8::shield::witness::Witness) -> bool {
    let zero = |d: &[Fp]| d.iter().all(|x| *x == Fp::ZERO);
    zero(&w.sk)
        && w.inputs
            .iter()
            .all(|x| zero(&x.r) && zero(&x.seed) && x.v == 0)
}

#[test]
fn a_parse_that_fails_after_the_key_leaves_no_key_behind() {
    let b = encode(&transfer());
    // From just past the key (8 bytes of head, 4 words of key) to one byte
    // short of the end, cut at every word, and at one byte past each.
    for cut in (8 + 32..b.len()).step_by(8).flat_map(|c| [c, c + 1]) {
        let mut w = blank();
        assert!(parse_into(&b[..cut], &mut w).is_none(), "cut at {cut}");
        assert!(clean(&w), "cut at {cut}: a secret word is left");
    }
    // A word past p near the end: the key and blindings were read first.
    let mut bad = b.clone();
    let at = b.len() - 8 * 5;
    bad[at..at + 8].copy_from_slice(&u64::MAX.to_le_bytes());
    let mut w = blank();
    assert!(parse_into(&bad, &mut w).is_none());
    assert!(clean(&w), "a late failure leaves a secret word");
    let mut w = blank();
    assert!(parse_into(&b, &mut w).is_some() && w.sk == transfer().w.sk);
}
