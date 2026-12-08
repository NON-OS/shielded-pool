// NONOS Operating System (AGPL-3.0-or-later)

//! The set identity names the random-row margin when it is not 2: format 8
//! keeps the 28 bytes of every proof made before, T1 adds its margin
//! (`t1lab/tests/margin_identity.rs` refuses a proof made at another one).

use stark8::stark::{Params, FORMAT8, T1};

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

#[test]
fn format_8_keeps_its_28_bytes() {
    assert_eq!(
        hex(&FORMAT8.identity()),
        "00000003000000360000001400000014000000140000000300000001"
    );
}

#[test]
fn t1_names_its_margin() {
    let id = T1.identity();
    assert_eq!(id.len(), 32);
    assert_eq!(&id[28..], &7u32.to_be_bytes());
    let old = Params { zk_margin: 2, ..T1 };
    assert_eq!(&id[..28], &old.identity()[..]);
    assert_eq!(old.identity().len(), 28);
}
