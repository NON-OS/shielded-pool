// SPDX-License-Identifier: AGPL-3.0-or-later

//! The wallets of the local devnet (`contracts/devnet/run.py`).
//!
//! The devnet script deploys the pool on a local anvil node and is the shell
//! around this driver: it reads the chain, hands every wallet here the events
//! of the pool in chain order, and sends the bytes this driver builds. The
//! driver holds the wallets, plans, builds and proves each transfer with the
//! wallet core, for the chain id and the address of the pool the script
//! deployed, and opens no connection.
//!
//! One JSON request a line on standard input, one JSON reply a line on
//! standard output: `{"ok": ...}` or `{"error": "..."}`. The commands are
//! `pool`, `wallet`, `pay`, `paid`, `settled`, `view`, `save`, `transfer`,
//! `fill` and `far` (`state.rs`, `transfer.rs`, `fill.rs`, `far.rs`). The spend keys here
//! come from published test phrases and hold nothing anywhere real.
//!
//!     cargo run --release --example devnet

mod far;
mod fill;
mod json;
mod state;
mod transfer;

use serde_json::{json, Value};

fn main() -> Result<(), String> {
    let mut state = state::State::default();
    for line in std::io::stdin().lines() {
        let line = json::e(line)?;
        let reply = json::e(serde_json::from_str::<Value>(&line)).and_then(|r| state.handle(&r));
        match reply {
            Ok(v) => println!("{}", json!({ "ok": v })),
            Err(why) => println!("{}", json!({ "error": why })),
        }
    }
    Ok(())
}
