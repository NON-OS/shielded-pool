// SPDX-License-Identifier: AGPL-3.0-or-later

//! Keys, addresses and the payment ciphertext: a payment opens for its
//! recipient alone, beside its own commitment alone, and any changed byte is
//! refused.

// A test indexes, unwraps and does plain arithmetic on its own constants.
#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::arithmetic_side_effects,
    clippy::integer_division,
    clippy::modulo_arithmetic
)]

mod common;

use common::{keys, ALICE, BOB};
use shielded_pool_core::keys::{Address, Phrase, ADDRESS_BYTES};
use shielded_pool_core::note::{Note, ETH};
use shielded_pool_core::payment::{find, pay, xwing, Refusal, PAYMENT};
use shielded_pool_core::Error;

const TOKEN: [u8; 20] = [0xa0; 20];

#[test]
fn a_phrase_round_trips_and_a_bad_one_is_refused() {
    let p = Phrase::generate(24).unwrap();
    let again = Phrase::parse(&p.text()).unwrap();
    assert_eq!(*again.text(), *p.text());
    assert_eq!(Phrase::parse(&ALICE.to_uppercase()).unwrap().text().as_str(), ALICE);
    let swapped = ALICE.replace("about", "abandon");
    assert_eq!(Phrase::parse(&swapped).err(), Some(Error::Phrase));
    assert_eq!(Phrase::parse("abandon notaword").err(), Some(Error::Phrase));
    assert_eq!(Phrase::generate(13).err(), Some(Error::Phrase));
}

#[test]
fn keys_are_deterministic_per_seed_and_account() {
    let seed = Phrase::parse(ALICE).unwrap().seed("").unwrap();
    let a0 = shielded_pool_core::keys::Keys::from_seed(&seed, 0).unwrap();
    let a1 = shielded_pool_core::keys::Keys::from_seed(&seed, 1).unwrap();
    assert_eq!(a0.pk(), keys(ALICE).pk());
    assert_ne!(a0.pk(), a1.pk());
    let other = Phrase::parse(ALICE).unwrap().seed("passphrase").unwrap();
    assert_ne!(a0.pk(), shielded_pool_core::keys::Keys::from_seed(&other, 0).unwrap().pk());
}

#[test]
fn an_address_round_trips_and_a_changed_character_is_refused() {
    let a = keys(ALICE).address().unwrap();
    let text = a.text();
    assert!(text.starts_with("nonos1"));
    assert_eq!(a.bytes().len(), ADDRESS_BYTES);
    assert_eq!(Address::parse(&text).unwrap(), a);
    assert_eq!(Address::parse(&format!(" {} ", text.to_uppercase())).unwrap(), a);
    let mut bad = text.into_bytes();
    let i = bad.len() / 2;
    bad[i] = if bad[i] == b'a' { b'b' } else { b'a' };
    assert_eq!(Address::parse(core::str::from_utf8(&bad).unwrap()).err(), Some(Error::Address));
    assert_eq!(a.fingerprint().len(), 10);
}

#[test]
fn a_payment_opens_for_its_recipient_and_no_one_else() {
    let (alice, bob) = (keys(ALICE), keys(BOB));
    let to = alice.address().unwrap();
    let p = pay(&to, &TOKEN, 1_234_567).unwrap();
    assert_eq!(p.payment.len(), PAYMENT);
    let note = find(&p.payment, &alice, &p.cm, &TOKEN).unwrap();
    assert_eq!((note.value, note.asset), (1_234_567, TOKEN));
    assert_eq!(note.commitment(alice.pk()), p.cm);
    assert_eq!(shielded_pool_core::note::hash::tag(alice.pk(), &note.r), p.t);
    // Bob's key: the view tag almost always differs; when it matches, the seal refuses.
    let refused = xwing::open(&p.payment, bob.receive(), &p.cm).err().unwrap();
    assert!(matches!(refused, Refusal::Tag | Refusal::Auth));
    assert!(find(&p.payment, &bob, &p.cm, &TOKEN).is_none());
    // The right key beside another commitment, or another asset.
    let mut cm = p.cm;
    cm[31] ^= 1;
    assert_eq!(xwing::open(&p.payment, alice.receive(), &cm).err(), Some(Refusal::Auth));
    assert!(find(&p.payment, &alice, &p.cm, &ETH).is_none());
    assert_eq!(pay(&to, &ETH, 0).err(), Some(Error::Range));
    assert_eq!(pay(&to, &ETH, 1 << 61).err(), Some(Error::Range));
}

#[test]
fn every_changed_byte_region_is_refused() {
    let alice = keys(ALICE);
    let p = pay(&alice.address().unwrap(), &ETH, 5).unwrap();
    let open = |blob: &[u8]| xwing::open(blob, alice.receive(), &p.cm);
    assert!(open(&p.payment).is_ok());
    for at in [0usize, 1, 2, 600, 1121, 1122, 1169, 1170, 1185] {
        let mut blob = p.payment.clone();
        blob[at] ^= 0x01;
        assert!(open(&blob).is_err(), "byte {at}");
    }
    assert_eq!(open(&p.payment[..PAYMENT - 1]).err(), Some(Refusal::Shape));
    let mut version = p.payment.clone();
    version[0] = 2;
    assert_eq!(open(&version).err(), Some(Refusal::Shape));
}

#[test]
fn a_note_prints_no_blinding() {
    let n = Note { asset: ETH, value: 9, r: [123_456_789, 0, 0, 0] };
    assert!(!format!("{n:?}").contains("123456789"));
    assert_eq!(format!("{:?}", keys(ALICE)), "Keys(redacted)");
}
