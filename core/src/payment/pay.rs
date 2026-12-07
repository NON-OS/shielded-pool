// SPDX-License-Identifier: AGPL-3.0-or-later

//! Paying a private address with the pool's public `pay`, from any account and
//! with no proof.
//!
//! The payer draws a fresh three-lane blinding r, computes the one-time owner
//! tag `t = compress(pk, [r0, r1, r2, 6])` from the address of the recipient,
//! and seals r and the value to the X-Wing key of the recipient. The pool takes
//! the amount and its fee, computes `cm = compress(t, [units, a0, a1, a2 + 2^48])`
//! itself and queues it, so the value is
//! bound without a proof. `t` is fresh for every payment and unlinkable to `pk`
//! without r, so the call shows the payer, the amount, the asset and the time,
//! never the recipient.

use super::xwing::{seal, Opening};
use crate::field::{random_blind, Limbs, Word};
use crate::keys::Address;
use crate::note::{hash, Asset};
use crate::pool::VALUE_LIMIT;
use crate::Error;

/// The arguments of one `pay(asset, units, t, payment)` call, and the
/// commitment the pool queues for it.
#[derive(Clone, PartialEq, Eq)]
pub struct Pay {
    /// The asset paid.
    pub asset: Asset,
    /// The value in units of 10^9 base units.
    pub units: u64,
    /// The recipient's one-time owner tag.
    pub t: Limbs,
    /// The commitment the pool computes and queues.
    pub cm: Word,
    /// The 1,186-byte payment ciphertext.
    pub payment: Vec<u8>,
}

/// A payment of `units` of `asset` to `to`; refused for zero or for a value at
/// or above 2^61 units, which the pool refuses too.
pub fn pay(to: &Address, asset: &Asset, units: u64) -> Result<Pay, Error> {
    if units == 0 || units >= VALUE_LIMIT {
        return Err(Error::Range);
    }
    let opening = Opening { r: random_blind()?, value: units };
    let t = hash::tag(&to.pk, &opening.r);
    let cm = hash::commit(&t, units, asset);
    let payment = seal(&opening, &to.encapsulation_key()?, &cm)?;
    Ok(Pay { asset: *asset, units, t, cm, payment })
}

impl core::fmt::Debug for Pay {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Pay").field("asset", &self.asset).field("units", &self.units).finish()
    }
}
