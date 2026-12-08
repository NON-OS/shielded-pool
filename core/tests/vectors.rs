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
use shielded_pool_core::record::{Record, HEADER, INDEX_LIMIT};
use shielded_pool_core::tree::{empty_root, Tree, DEPTH, INSERT_DEPTH, SUBTREES, SUB_HEIGHT};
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
    index[..4].copy_from_slice(&INDEX_LIMIT.to_be_bytes()); // the insert index at its bound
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

/// A `name: constant(uint256) = <decimal>` of `contracts/src/tree.vy`.
fn tree_vy(name: &str) -> u64 {
    let path = format!("{}/../contracts/src/tree.vy", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let head = format!("{name}: constant(uint256) = ");
    let line = text.lines().find_map(|l| l.strip_prefix(head.as_str())).unwrap();
    line.parse().unwrap()
}

#[test]
fn the_empty_tree_is_the_empty_root_of_the_pool_at_its_depth() {
    let v = vector("poseidon2.json");
    let zeros = v["zeros"].as_array().unwrap();
    assert_eq!(to_word(&limbs(&zeros[DEPTH])), empty_root());
    assert_eq!(Tree::default().root(), empty_root());
    // The pool reads its empty root from the same table, at the same depth.
    let pool_empty = format!("0x{},  # {DEPTH}", hex(&empty_root()));
    let path = format!("{}/../contracts/src/tree.vy", env!("CARGO_MANIFEST_DIR"));
    assert!(std::fs::read_to_string(path).unwrap().contains(&pool_empty));
}

#[test]
fn the_depth_is_one_constant_for_the_proof_the_wallet_and_the_pool() {
    assert_eq!((tree_vy("DEPTH"), tree_vy("SUB_HEIGHT")), (DEPTH as u64, SUB_HEIGHT as u64));
    assert_eq!(SUBTREES, 1 << INSERT_DEPTH);
    assert_eq!(u64::from(INDEX_LIMIT), SUBTREES);
    assert!(tree_vy("ZERO_TOP") >= DEPTH as u64);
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
        assert_eq!(hex(key.as_slice()), c["seal_key"].as_str().unwrap());
        let values: [u64; 3] = nums(&c["values"]).try_into().unwrap();
        let sealed = seal::seal(&key, &values).unwrap();
        assert_eq!(hex(&sealed), c["seal"].as_str().unwrap());
        assert_eq!(seal::open(&key, &sealed), Some(values));
        let mut other = key;
        other[0] ^= 1;
        assert_eq!(seal::open(&other, &sealed), None);
    }
}
