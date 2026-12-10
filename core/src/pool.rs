// SPDX-License-Identifier: AGPL-3.0-or-later

//! The pool a wallet uses, and its public amounts.
//!
//! Public amounts are whole units below 2^61. A unit is 10^9 wei for ETH, and
//! for a token the figure the pool stores on first use (`contracts/src/scale.vy`,
//! [`unit_for`]): 10^(decimals - 9) from 12 decimals up, else 1,000 base units.
//! The pool takes a protocol fee of 0.3% on every public amount, deposit,
//! payment and withdrawal alike, and none on a private transfer; on a whole
//! number of units it is a whole number of base units.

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

/// The base units in one unit of a token with `decimals`, as the pool fixes it
/// on first use; `None` (no readable `decimals()`) is 10^9. Refused past 36,
/// as the pool refuses. ETH is [`UNIT`]. A wallet reads the stored figure,
/// `unit_of(token)`, once the pool holds the token, and uses this before.
pub fn unit_for(decimals: Option<u32>) -> Option<u128> {
    match decimals {
        None => Some(UNIT),
        Some(d) if d > 36 => None,
        Some(d) if d >= 12 => 10u128.checked_pow(d.checked_sub(9)?),
        Some(_) => Some(1_000),
    }
}

/// [`gross`] for an asset of `unit` base units a unit.
pub fn gross_in(units: u64, unit: u128) -> Option<u128> {
    let a = (units < VALUE_LIMIT).then_some(u128::from(units).checked_mul(unit)?)?;
    a.checked_add(a.checked_mul(3)?.checked_div(1_000)?)
}

/// [`net`] for an asset of `unit` base units a unit.
pub fn net_in(units: u64, unit: u128) -> Option<u128> {
    let a = (units < VALUE_LIMIT).then_some(u128::from(units).checked_mul(unit)?)?;
    a.checked_sub(a.checked_mul(3)?.checked_div(1_000)?)
}

/// [`units`] for an asset of `unit` base units a unit.
pub fn units_in(base: u128, unit: u128) -> Option<u64> {
    if unit == 0 || base.checked_rem(unit)? != 0 {
        return None;
    }
    let u = u64::try_from(base.checked_div(unit)?).ok()?;
    (u < VALUE_LIMIT).then_some(u)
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

    #[test]
    fn a_token_unit_follows_its_decimals_and_keeps_the_fee_whole() {
        assert_eq!(unit_for(Some(6)), Some(1_000));
        assert_eq!(unit_for(Some(8)), Some(1_000));
        assert_eq!(unit_for(Some(18)), Some(UNIT));
        assert_eq!(unit_for(Some(24)), Some(10u128.pow(15)));
        assert_eq!(unit_for(None), Some(UNIT));
        assert_eq!(unit_for(Some(37)), None);
        assert_eq!(gross_in(7, 1_000), Some(7_021));
        assert_eq!(net_in(1_000, 1_000), Some(997_000));
        assert_eq!(gross_in(250, UNIT), gross(250));
        assert_eq!(net_in(10, UNIT), net(10));
        assert_eq!(units_in(5_000, 1_000), Some(5));
        assert_eq!(units_in(5_001, 1_000), None);
    }
}
