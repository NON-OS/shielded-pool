// SPDX-License-Identifier: AGPL-3.0-or-later

//! The pay side on secrets, for `ci/ct_pay.py`: a payment made to the
//! address of a key seed (`payment::pay`), its value from the command
//! line, its note blinding and the X-Wing ephemeral secrets (the X25519
//! scalar and the ML-KEM randomness) drawn fresh from the system, all
//! inside `measure`, the function callgrind collects in.
//!
//!     cargo run --release --example pay_paths -- <key> <units>

use shielded_pool_core::keys::{Address, Keys};
use shielded_pool_core::note::ETH;
use shielded_pool_core::payment::{pay, Pay};
use zeroize::Zeroizing;

/// The payment callgrind collects in.
#[inline(never)]
fn measure(to: &Address, units: u64) -> Result<Pay, String> {
    pay(to, &ETH, units).map_err(|e| format!("{e:?}"))
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().collect();
    let [_, key, units] = args.as_slice() else {
        return Err("usage: pay_paths <key> <units>".into());
    };
    let key: u8 = key.parse().map_err(|_| "a key seed below 256")?;
    let units: u64 = units.parse().map_err(|_| "units")?;
    let sk = Zeroizing::new([u64::from(key).wrapping_add(1), 2, 3, 4]);
    let keys = Keys::from_parts(sk, &Zeroizing::new([key; 32])).map_err(|e| format!("{e:?}"))?;
    let to = keys.address().map_err(|e| format!("{e:?}"))?;
    let p = measure(&to, units)?;
    println!("{} bytes of payment", p.payment.len());
    Ok(())
}
