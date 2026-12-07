// SPDX-License-Identifier: AGPL-3.0-or-later

//! The core against the pool's pinned vectors, byte for byte: the record and
//! its 80 public words, the note hashes, the tree's empty root, the commitment
//! `pay` queues, and the outgoing seal.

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

use common::{address, arr, blind, hex, limbs, num, nums, unhex, vector};
use shielded_pool_core::field::{from_word, to_word};
use shielded_pool_core::keys::OutgoingKey;
use shielded_pool_core::note::hash::{commit, dummy_nullifier, nk, nullifier, pk, tag};
use shielded_pool_core::note::{asset_limbs, ETH};
use shielded_pool_core::payment::seal;
use shielded_pool_core::pool::Pool;
use shielded_pool_core::record::{Record, HEADER};
use shielded_pool_core::tree::{Tree, EMPTY_ROOT};
use shielded_pool_core::words::{word_at, words, Context};

#[test]
fn every_record_case_round_trips_and_gives_the_pools_words() {
    let v = vector("record.json");
    let pool = arr::<20>(v["pool"].as_str().unwrap());
    let cases = v["cases"].as_object().unwrap();
    assert_eq!(cases.len(), 4);
    for (name, c) in cases {
        let raw = unhex(c["record"].as_str().unwrap());
        let rec = Record::decode(&raw).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(rec.encode().unwrap(), raw, "{name}");
        let q: Vec<[u8; 32]> =
            c["queued"].as_array().unwrap().iter().map(|w| arr(w.as_str().unwrap())).collect();
        let ctx = Context {
            pool: Pool { chain_id: num(&c["chain_id"]), address: pool },
            payee: arr(c["payee"].as_str().unwrap()),
            r_old: arr(c["r_old"].as_str().unwrap()),
            r_mem: arr(c["r_mem"].as_str().unwrap()),
            queue: q.try_into().unwrap(),
        };
        assert_eq!(words(&rec, &ctx), nums(&c["public_words"]), "{name}");
    }
}

#[test]
fn a_record_the_pool_refuses_does_not_decode() {
    let v = vector("record.json");
    let raw = unhex(v["cases"]["transfer"]["record"].as_str().unwrap());
    let mut short = raw.clone();
    short.pop();
    assert!(Record::decode(&short).is_err());
    let mut index = raw.clone();
    index[0] = 0x20; // insert index 2^29
    assert!(Record::decode(&index).is_err());
    let mut field = raw.clone();
    field[8..16].copy_from_slice(&u64::MAX.to_be_bytes()); // a limb of R' at or above p
    assert!(Record::decode(&field).is_err());
    let mut value = raw.clone();
    value[200..208].copy_from_slice(&(1u64 << 61).to_be_bytes()); // relay 2^61
    assert!(Record::decode(&value).is_err());
    let mut both = Record::decode(&raw).unwrap();
    both.amount_in = 1;
    both.amount_out = 1;
    assert!(both.encode().is_err());
}

#[test]
fn keys_tags_commitments_and_nullifiers_match_the_statements_vectors() {
    let v = vector("keys.json");
    for c in v["notes"].as_array().unwrap() {
        let k = nk(&limbs(&c["sk"]));
        assert_eq!(k, limbs(&c["nk"]));
        assert_eq!(pk(&k), limbs(&c["pk"]));
        let t = tag(&pk(&k), &blind(&c["r"]));
        assert_eq!(t, limbs(&c["t"]));
        let asset = address(&c["asset"]);
        assert_eq!(asset_limbs(&asset).to_vec(), nums(&c["asset"]));
        let cm = commit(&t, num(&c["v"]), &asset);
        assert_eq!(cm, to_word(&limbs(&c["cm"])));
        assert_eq!(from_word(&nullifier(&k, &cm, num(&c["pos"]))), limbs(&c["nf"]));
    }
    for c in v["dummies"].as_array().unwrap() {
        assert_eq!(from_word(&dummy_nullifier(&limbs(&c["seed"]))), limbs(&c["nf"]));
    }
}

#[test]
fn the_empty_tree_is_the_pools_empty_root() {
    let v = vector("poseidon2.json");
    assert_eq!(to_word(&limbs(&v["empty_root_height_32"])), EMPTY_ROOT);
    assert_eq!(Tree::default().root(), EMPTY_ROOT);
    assert_eq!(
        hex(&EMPTY_ROOT),
        "199a78e0a50830836086c538cf06dc58d2af4010fc7b735abf8a09a5d8c129d0"
    );
}

#[test]
fn the_commitment_is_the_one_pay_queues() {
    for c in vector("pay.json")["cases"].as_array().unwrap() {
        let t = tag(&limbs(&c["pk"]), &blind(&c["r"]));
        assert_eq!(t, limbs(&c["t"]));
        let asset = arr::<20>(c["asset"].as_str().unwrap());
        assert_eq!(hex(&commit(&t, num(&c["units"]), &asset)), c["cm"].as_str().unwrap());
    }
    // The settlement fixture's two payments were made with the real pool's `pay`,
    // and its words 64..72 are the commitments the pool queued for them.
    let fx = vector("settle_t1/settle.json");
    let w = nums(&fx["words"]);
    for (j, p) in fx["pays"].as_array().unwrap().iter().enumerate() {
        let cm = commit(&limbs(&p["t"]), num(&p["units"]), &ETH);
        assert_eq!(Some(cm), word_at(&w, 64 + 4 * j));
    }
}

#[test]
fn the_outgoing_seal_matches_the_pools_reference() {
    let v = vector("seal.json");
    for c in v["cases"].as_array().unwrap() {
        let ovk = OutgoingKey::from_nk(&limbs(&c["nk"])).unwrap();
        assert_eq!(hex(ovk.bytes()), c["ovk"].as_str().unwrap());
        let [nf0, nf1, cm0] = ["nf0", "nf1", "cm0"].map(|k| arr::<32>(c[k].as_str().unwrap()));
        let [r1, r2] = ovk.blindings(&nf0, &nf1, &cm0).unwrap();
        assert_eq!((r1, r2), (blind(&c["rho1"]), blind(&c["rho2"])));
        let header = arr::<HEADER>(c["header"].as_str().unwrap());
        let key = ovk.seal_key(&header).unwrap();
        assert_eq!(hex(&key), c["seal_key"].as_str().unwrap());
        let values: [u64; 3] = nums(&c["values"]).try_into().unwrap();
        let sealed = seal::seal(&key, &values).unwrap();
        assert_eq!(hex(&sealed), c["seal"].as_str().unwrap());
        assert_eq!(seal::open(&key, &sealed), Some(values));
        let mut other = key;
        other[0] ^= 1;
        assert_eq!(seal::open(&other, &sealed), None);
    }
}
