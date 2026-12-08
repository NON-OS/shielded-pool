// NONOS Operating System (AGPL-3.0-or-later)

//! NPW1 carries the bound words a wallet sets, up to one per public word.

use air8::shield::check::check;
use air8::shield::encode::encode;
use air8::shield::input::parse;
use air8::shield::user::transfer;

#[test]
fn a_wallet_bound_list_of_24_words_reads_back() {
    // The wallet binds the words 0 to 10 and 51 to 63 (shielded-pool
    // core/src/transfer/build.rs): 24 of them, past the first limit of 8.
    let mut t = transfer();
    let w = t.w.words();
    t.w.bound = (0..11).chain(51..64).map(|i| (i, w[i])).collect();
    let back = parse(&encode(&t)).expect("NPW1 with 24 bound words");
    assert_eq!(back.w.bound, t.w.bound);
    assert_eq!(check(&back), Ok(()));
    let mut over = t;
    over.w.bound = (0..81).map(|i| (i % 80, 0)).collect();
    assert!(parse(&encode(&over)).is_none(), "81 bound words");
}
