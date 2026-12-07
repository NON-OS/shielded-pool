// SPDX-License-Identifier: AGPL-3.0-or-later

//! The pool a wallet uses, and its public amounts.
//!
//! Public amounts are whole units of 10^9 base units, each below 2^61. The pool
//! takes a protocol fee of 0.3% on every public amount, deposit, payment and
//! withdrawal alike, and none on a private transfer; on a whole number of units
//! it is exactly 3,000,000 base units a unit.

/// Base units (wei for ETH, the token's smallest unit otherwise) in one unit.
pub const UNIT: u128 = 1_000_000_000;

/// Every value, relay, tip and public amount is below this many units.
pub const VALUE_LIMIT: u64 = 1 << 61;

/// The protocol fee on one unit of a public amount, in base units.
pub const FEE_PER_UNIT: u128 = 3_000_000;

/// The pool a transfer is proved for: the chain and the contract are public words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pool {
    /// The chain id.
    pub chain_id: u64,
    /// The pool contract's address.
    pub address: [u8; 20],
}

/// What a `pay` of `units`, or a deposit of `units`, costs its payer in base
/// units: the amount and its fee. None at or above the value limit.
pub fn gross(units: u64) -> Option<u128> {
    if units >= VALUE_LIMIT {
        return None;
    }
    u128::from(units).checked_mul(UNIT.checked_add(FEE_PER_UNIT)?)
}

/// What a withdrawal of `units` pays its recipient in base units: the amount less
/// its fee. None at or above the value limit.
pub fn net(units: u64) -> Option<u128> {
    if units >= VALUE_LIMIT {
        return None;
    }
    u128::from(units).checked_mul(UNIT.checked_sub(FEE_PER_UNIT)?)
}

/// The whole units in `base` base units, refused when `base` is not a whole number
/// of units or reaches the value limit.
pub fn units(base: u128) -> Option<u64> {
    if base.checked_rem(UNIT)? != 0 {
        return None;
    }
    let u = u64::try_from(base.checked_div(UNIT)?).ok()?;
    (u < VALUE_LIMIT).then_some(u)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fee_is_three_tenths_of_a_percent_on_each_side() {
        assert_eq!(gross(250), Some(250 * 1_003_000_000));
        assert_eq!(net(10), Some(10 * 997_000_000));
        assert_eq!(gross(VALUE_LIMIT), None);
        assert_eq!(units(7 * UNIT), Some(7));
        assert_eq!(units(UNIT + 1), None);
    }
}
