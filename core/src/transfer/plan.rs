// SPDX-License-Identifier: AGPL-3.0-or-later

//! Choosing the notes and values of a transfer.
//!
//! A note is spent in the transfer asset (input 0) when the outputs and payout
//! need more than the deposit brings, and an ETH note (input 1) pays the relay
//! and the tip. Each input is the smallest unspent note that covers its side;
//! an ETH transfer that no single note covers spends the two largest. A queued
//! payment the next transfer inserts is spendable in that same transfer.

use super::intent::{Action, Intent, Recipient, Spend};
use super::QUEUE;
use crate::note::{is_token, Asset, ETH};
use crate::scan::View;
use crate::Error;

/// A transfer with its notes and values chosen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    /// The transfer asset.
    pub asset: Asset,
    /// Input 0 (transfer asset) and input 1 (ETH); None is a dummy.
    pub inputs: [Option<Spend>; 2],
    /// Who output 0 pays.
    pub recipient: Recipient,
    /// The three output values.
    pub values: [u64; 3],
    /// The relay fee.
    pub relay: u64,
    /// The tip.
    pub tip: u64,
    /// The public deposit.
    pub amount_in: u64,
    /// The public payout.
    pub amount_out: u64,
    /// The public account of the deposit or payout.
    pub counterparty: [u8; 20],
    /// The queued leaves the transfer inserts.
    pub k: usize,
}

fn value(s: &Option<Spend>) -> u128 {
    s.as_ref().map_or(0, |s| u128::from(s.note.value))
}

/// The sum of a few values; u64 values in u128 never overflow, and None says so.
fn sum(xs: &[u128]) -> Option<u128> {
    xs.iter().try_fold(0u128, |a, &x| a.checked_add(x))
}

impl Plan {
    /// Whether the values balance in each asset, in the integers.
    pub fn balanced(&self) -> bool {
        let [o0, o1, o2] = self.values.map(u128::from);
        let [relay, tip, a_in, a_out] =
            [self.relay, self.tip, self.amount_in, self.amount_out].map(u128::from);
        let [in0, in1] = [&self.inputs[0], &self.inputs[1]].map(value);
        if is_token(&self.asset) {
            sum(&[in0, a_in]) == sum(&[o0, o1, a_out]) && Some(in1) == sum(&[o2, relay, tip])
        } else {
            sum(&[in0, in1, a_in]) == sum(&[o0, o1, o2, a_out, relay, tip])
        }
    }
}

fn smallest(notes: &[Spend], asset: &Asset, need: u64) -> Option<Spend> {
    notes
        .iter()
        .filter(|s| s.note.asset == *asset && s.note.value >= need)
        .min_by_key(|s| s.note.value)
        .cloned()
}

fn as_u64(x: u128) -> Result<u64, Error> {
    u64::try_from(x).map_err(|_| Error::Range)
}

/// The plan of `intent` against the wallet's view of the pool.
pub fn plan(view: &View, intent: &Intent) -> Result<Plan, Error> {
    let (out0, a_in, a_out, recipient, counterparty) = match &intent.action {
        Action::Send { to, units } => (*units, 0, 0, Recipient::To(to.clone()), [0u8; 20]),
        Action::Withdraw { to, units } => (0, 0, *units, Recipient::Own, *to),
        Action::Deposit { from, units } => (0, *units, 0, Recipient::Own, *from),
    };
    let k = view.ready().min(QUEUE);
    let notes = view.spendable(k);
    let fees = sum(&[u128::from(intent.relay), u128::from(intent.tip)]).ok_or(Error::Range)?;
    let pays = sum(&[u128::from(out0), u128::from(a_out)]).ok_or(Error::Range)?;
    let mut inputs = [None, None];
    let values = if is_token(&intent.asset) {
        let need0 = as_u64(pays.saturating_sub(u128::from(a_in)))?;
        if need0 > 0 {
            inputs[0] = Some(smallest(&notes, &intent.asset, need0).ok_or(Error::Funds)?);
        }
        if fees > 0 {
            inputs[1] = Some(smallest(&notes, &ETH, as_u64(fees)?).ok_or(Error::Funds)?);
        }
        let brought = sum(&[value(&inputs[0]), u128::from(a_in)]).ok_or(Error::Range)?;
        let change = brought.checked_sub(pays).ok_or(Error::Funds)?;
        let eth = value(&inputs[1]).checked_sub(fees).ok_or(Error::Funds)?;
        [out0, as_u64(change)?, as_u64(eth)?]
    } else {
        let spent = sum(&[pays, fees]).ok_or(Error::Range)?;
        let need = as_u64(spent.saturating_sub(u128::from(a_in)))?;
        if need > 0 {
            inputs = match smallest(&notes, &ETH, need) {
                Some(one) => [Some(one), None],
                None => two_largest(&notes, need).ok_or(Error::Funds)?,
            };
        }
        let total = sum(&[value(&inputs[0]), value(&inputs[1]), u128::from(a_in)]);
        let change = total.and_then(|t| t.checked_sub(spent)).ok_or(Error::Funds)?;
        [out0, as_u64(change)?, 0]
    };
    let plan = Plan {
        asset: intent.asset,
        inputs,
        recipient,
        values,
        relay: intent.relay,
        tip: intent.tip,
        amount_in: a_in,
        amount_out: a_out,
        counterparty,
        k,
    };
    plan.balanced().then_some(plan).ok_or(Error::Unbalanced)
}

fn two_largest(notes: &[Spend], need: u64) -> Option<[Option<Spend>; 2]> {
    let mut eth: Vec<&Spend> = notes.iter().filter(|s| s.note.asset == ETH).collect();
    eth.sort_by_key(|s| core::cmp::Reverse(s.note.value));
    let (a, b) = (eth.first()?, eth.get(1)?);
    let total = sum(&[u128::from(a.note.value), u128::from(b.note.value)])?;
    (total >= u128::from(need)).then(|| [Some((*a).clone()), Some((*b).clone())])
}
