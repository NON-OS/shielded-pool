// SPDX-License-Identifier: AGPL-3.0-or-later

//! The ERC-4337 operation of the pinned real withdrawal (`withdraw_t2`), field by
//! field as `validateUserOp` of the pool checks it, with the gas its relay covers
//! (4,400,000 validation, 100,000 call and 3,300,000 pre-verification
//! gas at 8 gwei); the verifier calldata the pool forwards; the ABI encodings
//! of the calls; and the bundler requests.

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

use common::{arr, bytes, gas, hex, keys, nums, unhex, vector, ALICE};
use shielded_pool_core::account::abi::{pay_call, selector, settle_call, signature, verify_call};
use shielded_pool_core::account::{nonce, withdrawal, Bundler, Gas, ENTRY_POINT};
use shielded_pool_core::note::ETH;
use shielded_pool_core::payment::pay;
use shielded_pool_core::record::Record;
use shielded_pool_core::transfer::Proved;
use shielded_pool_core::words::{address_at, word_at};
use shielded_pool_core::Error;
use stark8::keccak::keccak256;

const POOL: &str = "5e1d00000000000000000000000000000000c0de";

/// The fixture's record from its words, as the pool's own tests build it.
fn fixture(dir: &str, payee: [u8; 20]) -> Proved {
    let fx = vector(&format!("{dir}/settle.json"));
    let w = nums(&fx["words"]);
    let rec = Record {
        insert_index: w[23] as u32,
        root_index: fx["root_index"].as_u64().unwrap() as u32,
        new_root: word_at(&w, 19).unwrap(),
        nf: [word_at(&w, 24).unwrap(), word_at(&w, 28).unwrap()],
        cm: [32, 36, 40].map(|i| word_at(&w, i).unwrap()),
        relay: w[44],
        tip: w[45],
        asset: ETH,
        amount_in: w[46],
        amount_out: w[47],
        counterparty: address_at(&w, 51).unwrap(),
        notes: unhex(fx["notes"].as_str().unwrap()),
    };
    let record = rec.encode().unwrap();
    Proved { record, proof: bytes(&format!("{dir}/proof.bin")), idx: vec![], payee, words: w }
}

fn word(x: u128) -> String {
    format!("{x:064x}")
}

#[test]
fn the_real_withdrawals_operation_is_what_the_pool_validates() {
    assert_eq!(hex(&ENTRY_POINT), "0000000071727de22e5e9d8baf0edac6f37da032");
    let gas = gas();
    let proved = fixture("withdraw_t2", gas.payee());
    assert_eq!(gas.max_cost(), Some(7_800_000 * 8_000_000_000));
    assert!(gas.relay().unwrap() <= 63_000_000);
    let op = withdrawal(&arr(POOL), &proved, gas).unwrap();
    let rec = Record::decode(&proved.record).unwrap();

    // nonce = (low 192 bits of keccak256(nf0 || nf1)) << 64, at sequence 0.
    let h = keccak256(&[rec.nf[0], rec.nf[1]].concat());
    assert_eq!(&op.nonce[..24], &h[8..]);
    assert_eq!(&op.nonce[24..], &[0u8; 8]);
    assert_eq!(nonce(&rec.nf[0], &rec.nf[1]), op.nonce);

    // callData = claim(counterparty, asset).
    assert_eq!(hex(&selector("transfer(address,uint256)")), "a9059cbb");
    let claim = format!(
        "{}{}{}",
        hex(&selector("claim(address,address)")),
        "0".repeat(24) + &"be".repeat(20),
        "0".repeat(64)
    );
    assert_eq!(hex(&op.call_data), claim);
    assert_eq!(op.call_data.len(), 68);

    // signature = abi.encode(record, call, idx), call = verify(proof, words),
    // idx the queue indices inserted: the record at 96, the call at 1664, idx
    // after the padded call.
    let call = proved.call();
    let (rl, cl) = (proved.record.len(), call.len());
    let at = 1696 + cl.next_multiple_of(32);
    let call_max = 4 + 32 + 2560 + 32 + 100_000usize.next_multiple_of(32);
    let signature_max = 96 + 32 + 1536 + 32 + call_max.next_multiple_of(32) + 32 + 32 * 4;
    for idx in [vec![], vec![7u64], vec![3, 0, 9, 1]] {
        let s = signature(&proved.record, &call, &idx);
        let head = format!("{}{}{}", word(96), word(96 + 32 + 1536), word(at as u128));
        assert_eq!(hex(&s[..96]), head);
        assert_eq!(hex(&s[96..128]), word(rl as u128));
        assert_eq!(&s[128..128 + rl], proved.record.as_slice());
        assert_eq!(&s[128 + rl..128 + 1536], &[0u8; 30]);
        assert_eq!(hex(&s[1664..1696]), word(cl as u128));
        assert_eq!(&s[1696..1696 + cl], call.as_slice());
        assert_eq!(hex(&s[at..at + 32]), word(idx.len() as u128));
        let items: String = idx.iter().map(|&i| word(u128::from(i))).collect();
        assert_eq!(hex(&s[at + 32..]), items);
        assert!(s.len() <= signature_max, "within the SIGNATURE_MAX of the pool");
    }
    assert_eq!(op.signature, signature(&proved.record, &call, &[]));

    // Gas words: verification << 128 | call, and priority << 128 | max fee.
    let pair = |hi: u128, lo: u128| format!("{hi:032x}{lo:032x}");
    assert_eq!(hex(&op.account_gas_limits()), pair(4_400_000, 100_000));
    assert_eq!(hex(&op.gas_fees()), pair(8_000_000_000, 8_000_000_000));
}

#[test]
fn an_operation_the_pool_would_refuse_is_never_built() {
    let proved = fixture("withdraw_t2", gas().payee());
    let dear = Gas::withdrawal(9_000_000_000, 1);
    assert_eq!(withdrawal(&arr(POOL), &proved, dear).err(), Some(Error::Shape));
    let bound = Proved { payee: dear.payee(), ..proved.clone() };
    assert_eq!(withdrawal(&arr(POOL), &bound, dear).err(), Some(Error::Relay));
    // A tip has no place in an operation: the bundler is paid through the priority fee (NKA-2026-172).
    let mut tipped = Record::decode(&proved.record).unwrap();
    tipped.tip = 1;
    let tipped = Proved { record: tipped.encode().unwrap(), ..proved.clone() };
    assert_eq!(withdrawal(&arr(POOL), &tipped, Gas::withdrawal(1, 1)).err(), Some(Error::Shape));
    let other_payee = Proved { payee: [0x71; 20], ..proved };
    let other = withdrawal(&arr(POOL), &other_payee, Gas::withdrawal(1, 1));
    assert_eq!(other.err(), Some(Error::Shape));
    let transfer = fixture("settle_t2", gas().payee());
    assert_eq!(withdrawal(&arr(POOL), &transfer, Gas::withdrawal(1, 1)).err(), Some(Error::Shape));
}

#[test]
fn bundler_requests_go_only_to_the_users_url() {
    assert_eq!(Bundler::new("").err(), Some(Error::Bundler));
    assert_eq!(Bundler::new("ftp://bundler.example").err(), Some(Error::Bundler));
    assert_eq!(Bundler::new("https://").err(), Some(Error::Bundler));
    // Cleartext only to this machine: a bundler elsewhere sees the address
    // and timing of the user, so http is refused but on loopback.
    for url in [
        "http://bundler.example/rpc",
        "http://10.0.0.1:4337",
        "http://[2001:db8::1]:4337",
        "http://localhost.example",
        "http://127.0.0.1.example/rpc",
        "http://[::2]/",
    ] {
        assert_eq!(Bundler::new(url).err(), Some(Error::Bundler), "{url}");
    }
    for url in [
        "http://localhost:4337/rpc",
        "http://127.0.0.1:3000",
        "http://127.9.9.9/rpc",
        "http://[::1]:4337/rpc",
        "http://LOCALHOST",
    ] {
        assert!(Bundler::new(url).is_ok(), "{url}");
    }
    let bundler = Bundler::new(" https://bundler.example/rpc ").unwrap();
    let proved = fixture("withdraw_t2", gas().payee());
    let op = withdrawal(&arr(POOL), &proved, gas()).unwrap();
    for (req, method) in [
        (bundler.send(&op, 7), "eth_sendUserOperation"),
        (bundler.estimate(&op, 8), "eth_estimateUserOperationGas"),
    ] {
        assert_eq!(req.url, "https://bundler.example/rpc");
        let body: serde_json::Value = serde_json::from_str(&req.body).unwrap();
        assert_eq!(body["method"], method);
        assert_eq!(body["params"][1], "0x0000000071727de22e5e9d8baf0edac6f37da032");
        let o = &body["params"][0];
        assert_eq!(o["sender"], format!("0x{POOL}"));
        assert_eq!(
            o["nonce"].as_str().unwrap(),
            format!("0x{}", hex(&op.nonce).trim_start_matches('0'))
        );
        assert_eq!(o["verificationGasLimit"], "0x432380");
        assert_eq!(o["callGasLimit"], "0x186a0");
        assert_eq!(o["preVerificationGas"], "0x325aa0");
        assert_eq!(o["maxFeePerGas"], "0x1dcd65000");
        assert_eq!(o["maxPriorityFeePerGas"], "0x1dcd65000");
        assert_eq!(o["callData"].as_str().unwrap(), format!("0x{}", hex(&op.call_data)));
        assert_eq!(o["signature"].as_str().unwrap().len(), 2 + 2 * op.signature.len());
    }
}

#[test]
fn the_pay_and_settle_calls_are_abi_encoded() {
    let p = pay(&keys(ALICE).address().unwrap(), &ETH, 250).unwrap();
    let call = pay_call(&p);
    assert_eq!(call[..4], selector("pay(address,uint256,uint256[4],bytes)"));
    assert_eq!(hex(&call[36..68]), word(250));
    assert_eq!(hex(&call[68..100]), word(u128::from(p.t[0])));
    assert_eq!(hex(&call[196..228]), word(224));
    assert_eq!(hex(&call[228..260]), word(1186));
    assert_eq!(&call[260..260 + 1186], p.payment.as_slice());
    assert_eq!(call.len(), 4 + 256 + 1216);
    let s = Proved { idx: vec![0, 1], ..fixture("settle_t2", [0x70; 20]) };
    let call = settle_call(&s.record, &s.call(), &[0x70; 20], &[0, 1]);
    assert_eq!(call, s.settle_call());
    assert_eq!(call[..4], selector("settle(bytes,bytes,address,uint256[])"));
    let n = s.call().len();
    let at = 128 + 32 + 1536 + 32 + n.next_multiple_of(32);
    assert_eq!(
        hex(&call[4..132]),
        format!(
            "{}{}{}{}",
            word(128),
            word(128 + 32 + 1536),
            "0".repeat(24) + &"70".repeat(20),
            word(at as u128)
        )
    );
    assert_eq!(hex(&call[132..164]), word(1506));
    assert_eq!(hex(&call[1700..1732]), word(n as u128));
    assert_eq!(&call[1732..1732 + n], s.call().as_slice());
    assert_eq!(hex(&call[4 + at..]), format!("{}{}{}", word(2), word(0), word(1)));
}

#[test]
fn the_verifier_calldata_is_verify_proof_words() {
    for dir in ["settle_t2", "withdraw_t2"] {
        let p = fixture(dir, gas().payee());
        let (call, n) = (p.call(), p.proof.len());
        assert_eq!(hex(&call[..4]), "e23272e3");
        assert_eq!(call[..4], selector("verify(bytes,uint256[80])"));
        assert_eq!(hex(&call[4..36]), word(2592));
        for (i, &w) in p.words.iter().enumerate() {
            assert_eq!(hex(&call[36 + 32 * i..68 + 32 * i]), word(u128::from(w)));
        }
        assert_eq!(hex(&call[2596..2628]), word(n as u128));
        assert_eq!(&call[2628..2628 + n], p.proof.as_slice());
        assert!(call[2628 + n..].iter().all(|&b| b == 0));
        assert_eq!(call.len(), 2628 + n.next_multiple_of(32));
        assert_eq!(call, verify_call(&p.proof, &p.words));
    }
    for n in [0usize, 1, 31, 32, 33] {
        let call = verify_call(&vec![0xab; n], &[7; 80]);
        assert_eq!(call.len(), 2628 + n.next_multiple_of(32));
        assert_eq!(hex(&call[2596..2628]), word(n as u128));
    }
}
