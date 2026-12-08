// SPDX-License-Identifier: AGPL-3.0-or-later

//! The receive path on secrets, for `ci/ct_open.py`: a payment opened with
//! the X-Wing key of a wallet (`payment::xwing::open`). `gen` writes, for
//! the receive key of a key seed, a fresh payment of a random value: `ok`
//! sealed to it, `seal` the same with a byte of its Poly1305 tag flipped, or
//! `other` sealed to another wallet; the open runs in a second process, in
//! `measure`, so the heap is laid out alike for every payment of a key.
//!
//!     cargo run --release --example open_paths -- gen <key> <ok|seal|other> <seed> <file>
//!     cargo run --release --example open_paths -- <file>

use shielded_pool_core::keys::Keys;
use shielded_pool_core::note::ETH;
use shielded_pool_core::payment::{pay, xwing, Opening, Refusal, PAYMENT};
use zeroize::Zeroizing;

/// The open callgrind collects in.
#[inline(never)]
fn measure(blob: &[u8], keys: &Keys, cm: &[u8; 32]) -> Result<Opening, Refusal> {
    xwing::open(blob, keys.receive(), cm)
}

fn keys(seed: u8) -> Result<Keys, String> {
    let sk = Zeroizing::new([u64::from(seed).wrapping_add(1), 2, 3, 4]);
    Keys::from_parts(sk, &Zeroizing::new([seed; 32])).map_err(|e| format!("{e:?}"))
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().collect();
    if let [_, file] = args.as_slice() {
        let b = std::fs::read(file).map_err(|e| e.to_string())?;
        let (key, rest) = b.split_first().ok_or("a key")?;
        let (blob, cm) = rest.split_at_checked(PAYMENT).ok_or("a payment")?;
        let cm: [u8; 32] = cm.try_into().map_err(|_| "a commitment")?;
        let opened = measure(blob, &keys(*key)?, &cm);
        println!("{:?}", opened.map(|o| o.value));
        return Ok(());
    }
    let [_, _, key, kind, seed, file] = args.as_slice() else {
        return Err("usage: open_paths gen <key> <ok|seal|other> <seed> <file> | <file>".into());
    };
    let key: u8 = key.parse().map_err(|_| "a key seed below 256")?;
    let units =
        seed.parse::<u64>().map_err(|_| "a seed")?.wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 24;
    let to = if kind == "other" { keys(key.wrapping_add(100))? } else { keys(key)? };
    let p = pay(&to.address().map_err(|e| format!("{e:?}"))?, &ETH, units.saturating_add(1))
        .map_err(|e| format!("{e:?}"))?;
    let mut blob = p.payment.clone();
    if kind == "seal" {
        let last = blob.last_mut().ok_or("a tag")?;
        *last ^= 1;
    }
    let mut out = vec![key];
    out.extend_from_slice(&blob);
    out.extend_from_slice(&p.cm);
    std::fs::write(file, out).map_err(|e| e.to_string())
}
