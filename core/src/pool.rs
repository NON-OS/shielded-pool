// SPDX-License-Identifier: AGPL-3.0-or-later

//! The pool a wallet uses, and its public amounts.
//!
//! Public amounts are whole units below 2^61. A unit is 10^9 wei for ETH, and
//! for a token the figure the pool stores on first use (`contracts/src/scale.vy`,
//! [`unit_for`]): 10^(decimals - 9) from 12 decimals up, else 1,000 base units.
//! The pool takes no fee: a deposit and a payment cost exactly their amount
//! in base units, and a withdrawal pays out exactly its amount.

/// Base units (wei for ETH, the token's smallest unit otherwise) in one unit.
pub const UNIT: u128 = 1_000_000_000;

/// Every value, relay, tip and public amount is below this many units.
pub const VALUE_LIMIT: u64 = 1 << 61;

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

/// [`base`] for an asset of `unit` base units a unit.
pub fn base_in(units: u64, unit: u128) -> Option<u128> {
    (units < VALUE_LIMIT).then_some(u128::from(units).checked_mul(unit)?)
}

/// [`units`] for an asset of `unit` base units a unit.
pub fn units_in(base: u128, unit: u128) -> Option<u64> {
    if unit == 0 || base.checked_rem(unit)? != 0 {
        return None;
    }
    let u = u64::try_from(base.checked_div(unit)?).ok()?;
    (u < VALUE_LIMIT).then_some(u)
}

/// The base units of `units` units: what a `pay` or a deposit of `units`
/// costs its payer, and what a withdrawal of `units` pays its recipient. None
/// at or above the value limit.
pub fn base(units: u64) -> Option<u128> {
    base_in(units, UNIT)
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
    fn a_public_amount_is_exactly_its_units_in_base_units() {
        assert_eq!(base(250), Some(250 * UNIT));
        assert_eq!(base(0), Some(0));
        assert_eq!(base(VALUE_LIMIT - 1), Some(u128::from(VALUE_LIMIT - 1) * UNIT));
        assert_eq!(base(VALUE_LIMIT), None);
        assert_eq!(units(7 * UNIT), Some(7));
        assert_eq!(units(UNIT + 1), None);
        assert_eq!(base(250).and_then(units), Some(250));
    }

    #[test]
    fn a_token_unit_follows_its_decimals() {
        assert_eq!(unit_for(Some(6)), Some(1_000));
        assert_eq!(unit_for(Some(8)), Some(1_000));
        assert_eq!(unit_for(Some(18)), Some(UNIT));
        assert_eq!(unit_for(Some(24)), Some(10u128.pow(15)));
        assert_eq!(unit_for(None), Some(UNIT));
        assert_eq!(unit_for(Some(37)), None);
        assert_eq!(base_in(7, 1_000), Some(7_000));
        assert_eq!(base_in(250, UNIT), base(250));
        assert_eq!(base_in(VALUE_LIMIT, 1), None);
        assert_eq!(base_in(VALUE_LIMIT - 1, u128::MAX), None);
        assert_eq!(units_in(5_000, 1_000), Some(5));
        assert_eq!(units_in(5_001, 1_000), None);
    }
}
