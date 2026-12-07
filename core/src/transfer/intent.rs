// SPDX-License-Identifier: AGPL-3.0-or-later

//! What the user asks a transfer to do, and the notes it may spend.

use crate::keys::Address;
use crate::note::{Asset, Note};

/// A note the transfer spends, at its leaf position.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spend {
    /// The note.
    pub note: Note,
    /// Its leaf: 8n + j for slot j of the subtree transfer n inserted.
    pub position: u64,
}

/// Who output 0 pays.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Recipient {
    /// The sender itself: the zero payment of a withdrawal or a deposit.
    Own,
    /// Another address.
    To(Address),
}

/// What the transfer does, in units of 10^9 base units.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// A private payment to an address.
    Send {
        /// The recipient.
        to: Address,
        /// The amount.
        units: u64,
    },
    /// A public payout to an account, less the pool's 0.3%.
    Withdraw {
        /// The account paid.
        to: [u8; 20],
        /// The amount spent from the notes.
        units: u64,
    },
    /// A public deposit from an account, which pays the pool's 0.3% on top.
    Deposit {
        /// The account the deposit comes from; it must send the settlement.
        from: [u8; 20],
        /// The amount credited to the notes.
        units: u64,
    },
}

/// A transfer as the user asks for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Intent {
    /// The transfer asset.
    pub asset: Asset,
    /// The payment, payout or deposit.
    pub action: Action,
    /// The relay fee to the submitter, in ETH units.
    pub relay: u64,
    /// The tip to the submitter, in ETH units.
    pub tip: u64,
}
