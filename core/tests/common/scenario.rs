// SPDX-License-Identifier: AGPL-3.0-or-later

//! The six pinned T2 settlements the real pool accepts, built with the core:
//! the tree and its paths, the record, the 80 public words, the proof under
//! fixed entropy, and the `settle.json` the pool tests read.
//! `examples/fixtures.rs` writes them; `tests/fixtures.rs` holds `spec/vectors`
//! to them byte for byte.
//!
//! The settlement, the withdrawal and the deposit are ETH transfers that spend
//! two notes at positions 5 and 9 of a tree of two subtrees under the spend key
//! [1, 2, 3, 4], each note blinded by the three-lane r [pos, 1, 2], and insert
//! their outputs as subtree 2. The settlement inserts two pending payments made
//! with `pay`, queue indices 0 and 1, and pays a relay of 10 and a tip of 5 to
//! 0x70..70; the deposit is the same with 100 units in from 0xde..de, which it
//! pays relay and tip to, as it sends the deposit itself; the
//! withdrawal pays 37,000,000 units to 0xbe..be through the EntryPoint.
//!
//! The self-insert, on an empty pool: one payment of 1,000 units to the key
//! [1, 2, 3, 4] under r [0, 1, 2], then one transfer at n = 0 that inserts it
//! and spends it against its own root (root index 1), relay 10 and tip 5.
//!
//! The window fixture: the two notes of the settlement spent at n = 8,194
//! against the root at index 3, the oldest in the ring window, relay 10 and
//! tip 5, no payment inserted. The reserve fixture: the same two notes at the
//! first count of the reserve band, 2^23 - 2^20, a withdrawal of 100 units to
//! 0xbe..be; its tree takes minutes and about half a gigabyte, so the tests
//! hold its bytes to their pinned SHA-256 instead of building it.

#[path = "scenario_json.rs"]
mod json;
pub use json::notes;
#[path = "scenario_self.rs"]
mod one;
#[path = "scenario_two.rs"]
mod two;
#[path = "scenario_window.rs"]
mod win;

/// Which pinned settlement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Which {
    /// Two notes spent, two pending payments inserted, relay and tip paid.
    Settle,
    /// Two notes spent, a payout through the EntryPoint.
    Withdraw,
    /// One pending payment inserted and spent by the same transfer.
    SelfInsert,
    /// The settlement with a deposit of 100 units from 0xde..de.
    Deposit,
    /// Two notes spent at n = 8,194 against the oldest root in the window.
    Window,
    /// A withdrawal at the first count of the reserve band.
    Reserve,
}

impl Which {
    /// The fixture of a name, as `examples/fixtures.rs` takes it.
    pub fn parse(name: &str) -> Option<Which> {
        match name {
            "settle" => Some(Which::Settle),
            "withdraw" => Some(Which::Withdraw),
            "self_insert" => Some(Which::SelfInsert),
            "deposit" => Some(Which::Deposit),
            "window" => Some(Which::Window),
            "reserve" => Some(Which::Reserve),
            _ => None,
        }
    }
}

/// A built fixture: its `settle.json` text, its words, record and proof.
pub struct Fixture {
    pub json: String,
    pub words: Vec<u64>,
    pub record: Vec<u8>,
    pub proof: Vec<u8>,
}

/// The fixture `which`.
pub fn build(which: Which) -> Fixture {
    match which {
        Which::SelfInsert => one::self_insert(),
        Which::Window => win::window(),
        Which::Reserve => win::reserve(),
        _ => two::spend_two(which),
    }
}
