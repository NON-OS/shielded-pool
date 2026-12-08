// SPDX-License-Identifier: AGPL-3.0-or-later

//! The scan on secrets, for `ci/ct_scan.py`: one settled transfer read by the
//! wallet it pays and by a wallet it does not (`View::read`). Five payments,
//! one of them to the wallet `own`, are read by both wallets; the wallet `own`
//! then builds the transfer that inserts them (its note, three others as
//! cover), and that transfer is read once, by `own` or by `other`, in
//! `measure`. Every payment, blinding and encapsulation is fresh.
//!
//!     cargo run --release --example scan_paths -- <own|other>

use shielded_pool_core::keys::Keys;
use shielded_pool_core::note::ETH;
use shielded_pool_core::payment::pay;
use shielded_pool_core::pool::Pool;
use shielded_pool_core::scan::{Event, Paid, Settled, View};
use shielded_pool_core::transfer::{build, plan, Action, Intent, Speed};
use zeroize::Zeroizing;

const POOL: Pool = Pool { chain_id: 11_155_111, address: [0x5e; 20] };

/// The read callgrind collects in.
#[inline(never)]
fn measure(view: &mut View, keys: &Keys, event: &Event) -> Result<(), String> {
    view.read(keys, event).map_err(|e| format!("{e:?}"))
}

fn keys(seed: u64) -> Result<Keys, String> {
    let sk = Zeroizing::new([seed, 2, 3, 4]);
    Keys::from_parts(sk, &Zeroizing::new([seed as u8; 32])).map_err(|e| format!("{e:?}"))
}

fn main() -> Result<(), String> {
    let side = std::env::args().nth(1).ok_or("usage: scan_paths <own|other>")?;
    let (own, other, third) = (keys(1)?, keys(2)?, keys(3)?);
    let err = |e| format!("{e:?}");
    let (own_to, third_to) = (own.address().map_err(err)?, third.address().map_err(err)?);
    let mut events = Vec::new();
    for i in 0..5u64 {
        let to = if i == 2 { &own_to } else { &third_to };
        let p = pay(to, &ETH, 1_000u64.saturating_add(i)).map_err(err)?;
        events.push(Event::Paid(Paid { index: i, cm: p.cm, asset: p.asset, payment: p.payment }));
    }
    let a = View::recover(&own, events.clone()).map_err(err)?;
    let b = View::recover(&other, events).map_err(err)?;
    let intent =
        Intent { asset: ETH, action: Action::Insert, relay: 0, tip: 0, speed: Speed::Private };
    let built = build(&own, &a, &plan(&a, &intent).map_err(err)?, POOL, [0x70; 20]).map_err(err)?;
    let event = Event::Settled(Settled { record: built.record.clone(), idx: built.idx.clone() });
    let (mut view, keys) = if side == "own" { (a, own) } else { (b, other) };
    measure(&mut view, &keys, &event)?;
    println!("{side}: {} notes", view.unspent().count());
    Ok(())
}
