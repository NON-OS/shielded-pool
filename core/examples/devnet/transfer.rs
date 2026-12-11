// SPDX-License-Identifier: AGPL-3.0-or-later

//! `transfer`: one transfer of a wallet, planned, built and proved.
//!
//! The request names the wallet, the asset, the action (`send` to an address,
//! `withdraw` to an account, `deposit` from an account, `insert`), the relay,
//! the tip, the speed and the payee. With `idx` the transfer inserts those
//! queue indices; without, the cover the planner names. With `op`, the fee
//! caps of an ERC-4337 operation and the account that will send it, the
//! payee is the EntryPoint, the relay is the smallest that covers the maximum
//! cost, and the reply carries the operation and its `handleOps` call. With `stale`, the notes are chosen on the view `save` kept and
//! the transfer is built on the tree as it is now: a wallet that spends a
//! note again, which the pool must refuse.

use std::time::Instant;

use serde_json::{json, Value};
use shielded_pool_core::account::{handle_ops_call, withdrawal, Gas, UserOperation, ENTRY_POINT};
use shielded_pool_core::keys::Address;
use shielded_pool_core::transfer::{
    build, plan, plan_inserting, prove, Action, Intent, Proved, Speed,
};

use crate::json::{e, fixed, hex, num, nums, text};
use crate::state::State;

fn action(req: &Value) -> Result<Action, String> {
    match text(req, "action")? {
        "send" => {
            let to = e(Address::parse(text(req, "to")?))?;
            Ok(Action::Send { to, units: num(req, "units")? })
        }
        "withdraw" => Ok(Action::Withdraw { to: fixed(req, "to")?, units: num(req, "units")? }),
        "deposit" => Ok(Action::Deposit { from: fixed(req, "from")?, units: num(req, "units")? }),
        "insert" => Ok(Action::Insert),
        other => Err(format!("unknown action {other}")),
    }
}

/// The fee caps of `op`, as the limits of a withdrawal.
fn gas(req: &Value) -> Result<Option<Gas>, String> {
    let Some(op) = req.get("op") else {
        return Ok(None);
    };
    let (fee, tip) = (num(op, "max_fee")?, num(op, "max_priority_fee")?);
    Ok(Some(Gas::withdrawal(u128::from(fee), u128::from(tip))))
}

/// What a settlement carries, as the script sends it.
pub fn proved_json(p: &Proved, ms: u64) -> Value {
    json!({ "record": hex(&p.record), "call": hex(&p.call()), "idx": p.idx, "payee": hex(&p.payee),
            "settle": hex(&p.settle_call()), "proof_bytes": p.proof.len(), "prove_ms": ms })
}

/// The fields of a PackedUserOperation v0.7, in its order.
fn op_json(op: &UserOperation, relay: u64, sender: &[u8; 20]) -> Value {
    json!({ "sender": hex(&op.sender), "nonce": hex(&op.nonce), "call_data": hex(&op.call_data),
            "handle_ops": hex(&handle_ops_call(op, sender)),
            "account_gas_limits": hex(&op.account_gas_limits()),
            "pre_verification_gas": op.gas.pre_verification, "gas_fees": hex(&op.gas_fees()),
            "signature": hex(&op.signature), "relay": relay })
}

pub fn run(state: &State, req: &Value) -> Result<Value, String> {
    let (w, pool) = (state.wallet(req)?, state.pool()?);
    let gas = gas(req)?;
    let (relay, payee) = match gas {
        Some(g) => (g.relay().ok_or("the relay overflows")?, ENTRY_POINT),
        None => (num(req, "relay")?, fixed(req, "payee")?),
    };
    let speed = if text(req, "speed")? == "fast" { Speed::Fast } else { Speed::Private };
    let asset = fixed(req, "asset")?;
    let intent = Intent { asset, action: action(req)?, relay, tip: num(req, "tip")?, speed };
    let chosen_on = match req.get("stale").and_then(Value::as_bool) {
        Some(true) => w.saved.as_ref().ok_or("no saved view")?,
        _ => &w.view,
    };
    let planned = match req.get("idx") {
        Some(_) => e(plan_inserting(chosen_on, &intent, &nums(req, "idx")?))?,
        None => e(plan(chosen_on, &intent))?,
    };
    let built = e(build(&w.keys, &w.view, &planned, pool, payee))?;
    let start = Instant::now();
    let proved = e(prove(built, &|_| {}))?;
    let ms = u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX);
    let mut out = proved_json(&proved, ms);
    if let (Some(g), Some(fields)) = (gas, out.as_object_mut()) {
        let op = e(withdrawal(&pool.address, &proved, g))?;
        // The account that sends handleOps and is paid for the gas.
        let sender = fixed(req.get("op").unwrap_or(req), "sender")?;
        fields.insert(String::from("op"), op_json(&op, relay, &sender));
    }
    Ok(out)
}
