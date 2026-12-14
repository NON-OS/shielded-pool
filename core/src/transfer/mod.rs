// SPDX-License-Identifier: AGPL-3.0-or-later

//! One transfer, from intent to proof, on the device.
//!
//! A transfer spends two inputs and creates three outputs. Input 0 and outputs
//! 0 and 1 are in the transfer asset; input 1 and output 2 are in ETH, so any
//! transfer can pay its relay fee from an ETH note. When the transfer asset is
//! ETH the two sides are one sum. Either input may be a dummy. Output 0 pays the
//! recipient (the sender itself for a deposit or a withdrawal); outputs 1 and 2
//! are the sender's change. In the transfer asset,
//! `in0 + amount_in = out0 + out1 + amount_out`; in ETH, `in1 = out2 + relay + tip`.
//!
//! A transfer also inserts up to four pending paid notes, named by queue
//! index. [`plan`] names the pending notes of this wallet and pending notes of
//! others as cover ([`cover`]) and, by default ([`Speed::Private`]), never
//! spends a note in the transfer that inserts it.
//!
//! [`plan`] chooses the notes and values, [`build`] makes the record and the
//! witness and checks that the record's 80 public words are the witness's, and
//! [`prove`] proves at T2, verifies its own proof and returns it with its
//! words; [`Proved::call`] is the verifier calldata the pool takes, the proof
//! and its 80 words as `verify(proof, words)`. Proving reports its stages to a callback, and [`spawn`] runs it on its
//! own thread so a user interface never waits on it.

mod build;
mod intent;
mod npw;
mod plan;
mod prove;

pub use build::{build, Built};
pub use intent::{Action, Intent, Recipient, Speed, Spend};
pub use plan::{cover, plan, plan_inserting, Plan};
pub use prove::{prove, prove_with_entropy, prove_witness, spawn, Proved, Stage};

use stark8::stark::Params;

/// Queued leaves a transfer inserts at most.
pub const QUEUE: usize = 4;

/// The parameter set the verifier of the pool checks: format 8 at T2, rate
/// 2^-9, 27 queries, 24-bit grinds on the queries, the commitments and DEEP,
/// final degree 2^8, binary Merkle trees, 2q + 7 random trace rows; 141.4
/// summed bits at the Johnson radius. DEEP draws a coefficient for each column at
/// z and another at gz. Proofs are committed with Keccak35, 35-byte digests and
/// transcript state, in the compact wire format.
pub const T2: Params = Params {
    log_blowup: 9,
    queries: 27,
    query_grind: 24,
    commit_grind: 24,
    deep_grind: 24,
    final_log: 8,
    log_arity: 1,
    zk_margin: 7,
    pair_gammas: true,
};
