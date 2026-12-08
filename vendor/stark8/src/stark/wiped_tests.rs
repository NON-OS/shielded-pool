// NONOS Operating System (AGPL-3.0-or-later)

//! The seeds of a proof are cleared when their `Wiped` drops.

use super::super::{salt::Salts, zk::Rng};
use super::{Scrub, Wiped};
use core::mem::{offset_of, MaybeUninit};

/// The 32 bytes at offset `at` of the inner value, before and after `w` is
/// dropped in place.
fn after_drop<T: Scrub>(w: Wiped<T>, at: usize) -> ([u8; 32], [u8; 32]) {
    let mut slot = MaybeUninit::new(w);
    let base = slot.as_mut_ptr();
    let field = base.cast::<u8>().wrapping_add(offset_of!(Wiped<T>, 0) + at).cast::<[u8; 32]>();
    // SAFETY: `base` is the only pointer to the live `Wiped<T>` in `slot`,
    // dropped once here; `field` is derived from it, points into storage this
    // frame still owns after the drop, and 32 bytes are readable as bytes
    // whatever the drop left in them (`read_unaligned`, no alignment asked).
    unsafe {
        let before = field.read_unaligned();
        base.drop_in_place();
        (before, field.read_unaligned())
    }
}

#[test]
fn the_zk_stream_and_the_salt_seed_are_cleared_on_drop() {
    for at in [offset_of!(Rng, seed), offset_of!(Rng, block)] {
        let mut rng = Wiped(Rng::new(b"entropy"));
        rng.fp();
        let (live, gone) = after_drop(rng, at);
        assert!(live != [0; 32] && gone == [0; 32], "the zk stream");
    }
    let (live, gone) = after_drop(Wiped(Salts::new(b"entropy")), offset_of!(Salts, seed));
    assert!(live != [0; 32] && gone == [0; 32], "the salt seed");
}
