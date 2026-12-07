// SPDX-License-Identifier: AGPL-3.0-or-later

//! The two pinned T1 settlements the real pool accepts, built with the core: the
//! tree and its paths, the record, the 80 public words, the proof under fixed
//! entropy, and the `settle.json` the pool tests read. `examples/fixtures.rs`
//! writes them; `tests/fixtures.rs` holds `spec/vectors` to them byte for byte.
//!
//! Both are ETH transfers that spend two notes at positions 5 and 9 of a tree of
//! two subtrees under the spend key [1, 2, 3, 4], each note blinded by the
//! three-lane r [pos, 1, 2], and insert their outputs as subtree 2. The
//! settlement takes two queued payments made with `pay` and pays a relay of 10
//! and a tip of 5 to 0x70..70; the withdrawal pays 37,000,000 units to
//! 0xbe..be through the EntryPoint, with a relay of 63,000,000.

use air8::shield::witness::{Input, Output, Witness};
use shielded_pool_core::field::{from_word, Limbs};
use shielded_pool_core::keys::Keys;
use shielded_pool_core::note::hash::{commit, nullifier};
use shielded_pool_core::note::{Note, ETH};
use shielded_pool_core::pool::Pool;
use shielded_pool_core::record::Record;
use shielded_pool_core::transfer::prove_witness;
use shielded_pool_core::tree::Tree;
use shielded_pool_core::words::{words, Context};
use stark8::keccak::keccak256;
use stark8::Fp;
use zeroize::Zeroizing;

/// The ERC-4337 EntryPoint v0.7, the payee of a withdrawal.
const ENTRY_POINT: &str = "0000000071727de22e5e9d8baf0edac6f37da032";

/// A built fixture: its `settle.json` text, its words, record and proof.
pub struct Fixture {
    pub json: String,
    pub words: Vec<u64>,
    pub record: Vec<u8>,
    pub proof: Vec<u8>,
}

/// The 1,234-byte notes block both fixtures carry: a keccak chain.
pub fn notes() -> Vec<u8> {
    let mut out = Vec::new();
    let mut h = keccak256(b"v4 settle fixture notes");
    while out.len() < 1234 {
        out.extend_from_slice(&h);
        h = keccak256(&h);
    }
    out.truncate(1234);
    out
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn bytes20(s: &str) -> [u8; 20] {
    let v: Vec<u8> =
        (0..40).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect();
    v.try_into().unwrap()
}

fn list(xs: &[u64]) -> String {
    xs.iter().map(u64::to_string).collect::<Vec<_>>().join(", ")
}

/// The settlement (`withdraw` false) or the withdrawal fixture.
pub fn build(withdraw: bool) -> Fixture {
    let pool_hex = if withdraw {
        "5e1d00000000000000000000000000000000c0de"
    } else {
        "5e1d00000000000000000000000000000000c0d4"
    };
    let payee_hex = if withdraw { ENTRY_POINT.to_string() } else { "70".repeat(20) };
    let pays: Vec<(Limbs, u64)> =
        if withdraw { vec![] } else { vec![([101, 102, 103, 104], 7), ([201, 202, 203, 204], 9)] };
    let keys = Keys::from_parts(Zeroizing::new([1, 2, 3, 4]), &Zeroizing::new([7u8; 32])).unwrap();
    let values = if withdraw { [100_000_000, 1_000] } else { [500, 300] };
    let spent = [(5u64, values[0]), (9, values[1])]
        .map(|(pos, value)| (pos, Note { asset: ETH, value, r: [pos, 1, 2] }));
    let mut tree = Tree::default();
    for (pos, note) in &spent {
        let mut leaves = [[0u8; 32]; 8];
        leaves[(pos % 8) as usize] = note.commitment(keys.pk());
        tree.insert(&leaves, true).unwrap();
    }
    let mut queue = [[0u8; 32]; 4];
    for (q, (t, units)) in queue.iter_mut().zip(&pays) {
        *q = commit(t, *units, &ETH);
    }
    let last = if withdraw { 500 } else { 285 };
    let outs: [(Limbs, u64); 3] =
        [([20, 21, 22, 23], 200), ([40, 41, 42, 43], 300), ([60, 61, 62, 63], last)];
    let cm = outs.map(|(t, v)| commit(&t, v, &ETH));
    let r_old = tree.root();
    let mut after = tree.clone();
    let leaves = [queue[0], queue[1], queue[2], queue[3], cm[0], cm[1], cm[2], [0; 32]];
    let new_root = after.insert(&leaves, true).unwrap();
    let rec = Record {
        insert_index: 2,
        root_index: 2,
        new_root,
        nf: spent.each_ref().map(|(pos, n)| nullifier(keys.nk(), &n.commitment(keys.pk()), *pos)),
        cm,
        relay: if withdraw { 63_000_000 } else { 10 },
        tip: if withdraw { 0 } else { 5 },
        asset: ETH,
        amount_in: 0,
        amount_out: if withdraw { 37_000_000 } else { 0 },
        counterparty: if withdraw { [0xbe; 20] } else { [0; 20] },
        notes: notes(),
    };
    let record = rec.encode().unwrap();
    let pool = Pool { chain_id: 1, address: bytes20(pool_hex) };
    let w = words(&rec, &Context { pool, payee: bytes20(&payee_hex), r_old, r_mem: r_old, queue });
    let witness = Witness {
        sk: [1, 2, 3, 4].map(Fp::new),
        asset: [Fp::ZERO; 3],
        inputs: spent.each_ref().map(|(pos, n)| Input {
            dummy: false,
            v: n.value,
            r: n.r.map(Fp::new),
            pos: *pos,
            siblings: tree.path(*pos).unwrap().iter().map(|s| s.map(Fp::new)).collect(),
            seed: [Fp::ZERO; 4],
        }),
        outputs: outs.map(|(t, v)| Output { t: t.map(Fp::new), v }),
        n: 2,
        insert_siblings: tree.insert_siblings().iter().map(|s| s.map(Fp::new)).collect(),
        queue: queue.map(|q| from_word(&q).map(Fp::new)),
        bound: (0..11).chain(51..64).map(|i| (i, w[i])).collect(),
        fee: rec.relay,
        tip: rec.tip,
        amount_in: 0,
        amount_out: rec.amount_out,
    };
    assert_eq!(witness.words(), w, "the words of the witness are those of the record");
    let proof = prove_witness(&witness, b"v4 settle fixture", &|_| {}).unwrap();
    let pays = pays.iter().map(|(t, u)| format!("{{\"t\": [{}], \"units\": {u}}}", list(t)));
    let json = format!(
        "{{\n  \"chain_id\": 1,\n  \"pool\": \"{pool_hex}\",\n  \"payee\": \"{payee_hex}\",\n  \
         \"count\": 2,\n  \"root_index\": 2,\n  \"pays\": [{}],\n  \"notes\": \"{}\",\n  \
         \"words\": [{}]\n}}\n",
        pays.collect::<Vec<_>>().join(", "),
        hex(&rec.notes),
        list(&w)
    );
    Fixture { json, words: w, record, proof }
}
