// SPDX-License-Identifier: AGPL-3.0-or-later

//! Submitting a withdrawal with no ETH anywhere: the pool as an ERC-4337 account.
//!
//! The pool validates an EntryPoint v0.7 operation whose signature is the
//! record and the verifier calldata that carries its proof. Validation verifies the proof and settles the
//! withdrawal, crediting the payout; the operation's one call, `claim(who,
//! asset)`, pays it out. The relay must cover the maximum cost of the operation;
//! the pool sends the EntryPoint only what it lacks and credits the rest to the
//! counterparty, and the tip is zero (the bundler is paid through the priority
//! fee). The proof is bound to the EntryPoint as its payee. Any bundler of the public mempool can
//! carry it; the user names the bundler, and the core holds no endpoint.
//! A withdrawal can also be settled directly with [`abi::settle_call`].

pub mod abi;
mod entry;
mod op;
mod rpc;

pub use entry::handle_ops_call;
pub use op::{nonce, withdrawal, UserOperation};
pub use rpc::{Bundler, Request};

use crate::pool::UNIT;

/// The canonical ERC-4337 EntryPoint v0.7, the pool's pinned EntryPoint.
pub const ENTRY_POINT: [u8; 20] = [
    0x00, 0x00, 0x00, 0x00, 0x71, 0x72, 0x7d, 0xe2, 0x2e, 0x5e, 0x9d, 0x8b, 0xaf, 0x0e, 0xda, 0xc6,
    0xf3, 0x7d, 0xa0, 0x32,
];

/// An operation's gas limits and fee caps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gas {
    /// The verification gas limit: the proof is verified in validation.
    pub verification: u64,
    /// The call gas limit: the `claim` call.
    pub call: u64,
    /// The pre-verification gas: the bundler's calldata and overhead.
    pub pre_verification: u64,
    /// The most wei a unit of gas may cost.
    pub max_fee: u128,
    /// The most wei a unit of gas may tip the block's proposer.
    pub max_priority_fee: u128,
}

impl Gas {
    /// The limits of a T2 withdrawal at the given fee caps: 4,400,000 gas to
    /// verify and settle (the verifier call is given 4,000,000, and the pool
    /// keeps what the 63/64 rule and its own checks need), 100,000 for the
    /// claim, and 3,300,000 before verification, which covers the about 75 kB
    /// of calldata of an operation with a T2 proof at the EIP-7623 floor of 40
    /// gas a nonzero byte.
    pub fn withdrawal(max_fee: u128, max_priority_fee: u128) -> Gas {
        Gas {
            verification: 4_400_000,
            call: 100_000,
            pre_verification: 3_300_000,
            max_fee,
            max_priority_fee,
        }
    }

    /// The most the operation can be charged with no paymaster, in wei: every
    /// gas limit at the fee cap, as the pool computes it.
    pub fn max_cost(&self) -> Option<u128> {
        let gas = u128::from(self.verification)
            .checked_add(u128::from(self.call))?
            .checked_add(u128::from(self.pre_verification))?;
        gas.checked_mul(self.max_fee)
    }

    /// The smallest relay, in units, that covers the maximum cost.
    pub fn relay(&self) -> Option<u64> {
        let cost = self.max_cost()?;
        let units = cost.checked_div(UNIT)?;
        let units = if cost.checked_rem(UNIT)? == 0 { units } else { units.checked_add(1)? };
        u64::try_from(units).ok()
    }
}
