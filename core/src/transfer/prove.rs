// SPDX-License-Identifier: AGPL-3.0-or-later

//! Proving a built transfer at T1, on every core.
//!
//! The proof is format 8 over the transfer statement, Keccak-committed and in
//! the compact wire format the pool's verifier reads. The prover's zero
//! knowledge rows and salts come from 32 bytes of fresh entropy; the same
//! witness and entropy give the same bytes at any thread count. Every proof is
//! decoded and verified here before it is returned, so a proof that leaves the
//! device is one the pool's verifier accepts for these words.

use std::thread::JoinHandle;

use air8::shield::air::TransferAir;
use air8::shield::trace::trace;
use air8::shield::witness::Witness;
use stark8::hash::Keccak25;
use stark8::stark::{prove_with, verify_with};
use stark8::wire::{decode_compact, encode_compact};
use zeroize::Zeroizing;

use super::{Built, T1};
use crate::account::abi::{settle_call, verify_call};
use crate::field::random_bytes;
use crate::Error;

/// A stage of proving, reported as it starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    /// Filling the execution trace from the witness.
    Trace,
    /// Committing, composing and running FRI: nearly all of the time.
    Prove,
    /// Writing the compact wire bytes.
    Encode,
    /// Decoding and verifying the proof.
    Verify,
    /// The proof is ready.
    Done,
}

/// A proved transfer: everything a settlement or an ERC-4337 operation carries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proved {
    /// The 1,506-byte record.
    pub record: Vec<u8>,
    /// The proof bytes.
    pub proof: Vec<u8>,
    /// The queue indices of the pending notes the settlement inserts, in the
    /// order of its leaves.
    pub idx: Vec<u64>,
    /// The payee bound in the proof.
    pub payee: [u8; 20],
    /// The 80 public words the proof is for.
    pub words: Vec<u64>,
}

impl Proved {
    /// The complete calldata of the verifier call, `verify(proof, words)`:
    /// what the pool takes in place of a bare proof and forwards to its
    /// verifier as it is.
    pub fn call(&self) -> Vec<u8> {
        verify_call(&self.proof, &self.words)
    }

    /// The `settle` call that settles this transfer directly.
    pub fn settle_call(&self) -> Vec<u8> {
        settle_call(&self.record, &self.call(), &self.payee, &self.idx)
    }
}

/// The proof of a witness, under `entropy`, verified before it is returned.
pub fn prove_witness(
    witness: &Witness,
    entropy: &[u8],
    progress: &dyn Fn(Stage),
) -> Result<Vec<u8>, Error> {
    let words = witness.words();
    let air = TransferAir::new(&words).ok_or(Error::Words)?;
    progress(Stage::Trace);
    let mut columns = trace(witness);
    progress(Stage::Prove);
    let proof = prove_with::<Keccak25, _>(&air, &columns, &T1, entropy);
    air8::shield::wipe::wipe_trace(&mut columns);
    let proof = proof.map_err(|_| Error::Prove)?;
    progress(Stage::Encode);
    let bytes = encode_compact::<Keccak25, _>(&air, &T1, &proof).ok_or(Error::Prove)?;
    progress(Stage::Verify);
    let back = decode_compact::<Keccak25, _>(&bytes, &air, &T1).ok_or(Error::Verify)?;
    verify_with::<Keccak25, _>(&air, &back, &T1).map_err(|_| Error::Verify)?;
    progress(Stage::Done);
    Ok(bytes)
}

/// Proves a built transfer with fresh entropy.
pub fn prove(built: Built, progress: &dyn Fn(Stage)) -> Result<Proved, Error> {
    let entropy = Zeroizing::new(random_bytes::<32>()?);
    prove_with_entropy(built, entropy.as_slice(), progress)
}

/// Proves a built transfer under the given entropy: the same bytes every time,
/// for pinned vectors and measurements. A transfer sent to the pool is proved
/// with [`prove`].
pub fn prove_with_entropy(
    built: Built,
    entropy: &[u8],
    progress: &dyn Fn(Stage),
) -> Result<Proved, Error> {
    let proof = prove_witness(&built.witness, entropy, progress)?;
    Ok(Proved {
        record: built.record.clone(),
        proof,
        idx: built.idx.clone(),
        payee: built.payee,
        words: built.words.clone(),
    })
}

/// Proves on a thread of its own; `progress` is called from that thread.
pub fn spawn(
    built: Built,
    progress: impl Fn(Stage) + Send + 'static,
) -> JoinHandle<Result<Proved, Error>> {
    std::thread::spawn(move || prove(built, &progress))
}
