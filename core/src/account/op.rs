// SPDX-License-Identifier: AGPL-3.0-or-later

//! The EntryPoint v0.7 operation of a withdrawal, field by field as the pool's
//! `validateUserOp` checks it:
//!
//! - `sender`: the pool;
//! - `nonce`: one key per nullifier pair at sequence 0, the low 192 bits of
//!   `keccak256(nf0 || nf1)` shifted left by 64;
//! - `initCode` and `paymasterAndData`: empty;
//! - `callData`: `claim(counterparty, asset)`;
//! - `accountGasLimits`: `verification << 128 | call`; `gasFees`:
//!   `max priority fee << 128 | max fee`;
//! - `signature`: `abi.encode(record, call, idx)`, `call` the verifier calldata
//!   that carries the proof ([`Proved::call`]) and `idx` the queue indices of
//!   the pending notes the withdrawal inserts, a `uint256[]` of at most four.

use stark8::keccak::keccak256;

use super::abi::{claim_call, signature};
use super::Gas;
use crate::field::Word;
use crate::pool::UNIT;
use crate::record::Record;
use crate::transfer::Proved;
use crate::Error;

/// A PackedUserOperation of EntryPoint v0.7 with no factory and no paymaster.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserOperation {
    /// The account: the pool.
    pub sender: [u8; 20],
    /// The nonce, a 256-bit big-endian word.
    pub nonce: Word,
    /// The call the operation makes.
    pub call_data: Vec<u8>,
    /// The gas limits and fee caps.
    pub gas: Gas,
    /// The signature field: the record, the verifier calldata and idx.
    pub signature: Vec<u8>,
}

impl UserOperation {
    /// The packed `accountGasLimits` word.
    pub fn account_gas_limits(&self) -> Word {
        self.gas.limits()
    }

    /// The packed `gasFees` word.
    pub fn gas_fees(&self) -> Word {
        self.gas.fees()
    }
}

/// The nonce of the operation that spends `nf0` and `nf1`.
pub fn nonce(nf0: &Word, nf1: &Word) -> Word {
    let mut both = [0u8; 64];
    both.iter_mut().zip(nf0.iter().chain(nf1)).for_each(|(d, s)| *d = *s);
    let h = keccak256(&both);
    let mut out = [0u8; 32];
    out.iter_mut().zip(h.iter().skip(8)).for_each(|(d, s)| *d = *s);
    out
}

/// The operation that submits the proved withdrawal to `pool`. Refused unless
/// the record pays out with no deposit and no tip, the payee of the proof is
/// [`Gas::payee`] of `gas`, and the relay covers the maximum cost of the
/// operation.
pub fn withdrawal(pool: &[u8; 20], proved: &Proved, gas: Gas) -> Result<UserOperation, Error> {
    let rec = Record::decode(&proved.record)?;
    if rec.amount_in != 0 || rec.amount_out == 0 || rec.tip != 0 || proved.payee != gas.payee() {
        return Err(Error::Shape);
    }
    let paid = u128::from(rec.relay).checked_mul(UNIT).ok_or(Error::Relay)?;
    if paid < gas.max_cost().ok_or(Error::Relay)? {
        return Err(Error::Relay);
    }
    Ok(UserOperation {
        sender: *pool,
        nonce: nonce(&rec.nf[0], &rec.nf[1]),
        call_data: claim_call(&rec.counterparty, &rec.asset),
        gas,
        signature: signature(&proved.record, &proved.call(), &proved.idx),
    })
}
