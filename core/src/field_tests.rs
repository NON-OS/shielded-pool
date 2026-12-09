// SPDX-License-Identifier: AGPL-3.0-or-later

//! The word encoding and the randomness of `field.rs`.

use super::*;

#[test]
fn a_word_round_trips_and_orders_its_limbs_high_first() {
    let limbs = [1, 2, 3, P - 1];
    let w = to_word(&limbs);
    assert_eq!(w.get(..8), Some(&(P - 1).to_be_bytes()[..]));
    assert_eq!(from_word(&w), limbs);
    assert!(canonical(&w));
    assert!(!canonical(&to_word(&[P, 0, 0, 0])));
}

#[test]
fn rejection_skips_chunks_at_or_above_p() {
    let mut bytes = u64::MAX.to_be_bytes().to_vec();
    for x in [5u64, 6, 7, 8] {
        bytes.extend_from_slice(&x.to_be_bytes());
    }
    assert_eq!(limbs_from_bytes(&bytes), Some([5, 6, 7, 8]));
    assert_eq!(limbs_from_bytes(bytes.get(..32).unwrap_or_default()), None);
}
