// SPDX-License-Identifier: AGPL-3.0-or-later

//! The scan on secrets, for `ci/ct_scan.py`: one wallet, from one state, reads
//! one settled transfer that is its own or one that is not (`View::read`).
//! Five payments: four to a third wallet, one to the wallet `own` (index 4).
//! The `own` transfer is the insert `own` builds (its note and three others as
//! cover); the `other` transfer is the insert the third wallet builds of its
//! own four notes, which leaves the note of `own` pending. Either is read once
//! by `own`, from the same view, in `measure`. Every payment, blinding and
//! encapsulation is fresh.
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
    let (own, third) = (keys(1)?, keys(3)?);
    let err = |e| format!("{e:?}");
    let (own_to, third_to) = (own.address().map_err(err)?, third.address().map_err(err)?);
    let mut events = Vec::new();
    for i in 0..5u64 {
        let to = if i == 4 { &own_to } else { &third_to };
        let p = pay(to, &ETH, 1_000u64.saturating_add(i)).map_err(err)?;
        events.push(Event::Paid(Paid { index: i, cm: p.cm, asset: p.asset, payment: p.payment }));
    }
    let mut view = View::recover(&own, events.clone()).map_err(err)?;
    let (builder, from) = if side == "own" {
        (&own, view.clone())
    } else {
        (&third, View::recover(&third, events).map_err(err)?)
    };
    let intent =
        Intent { asset: ETH, action: Action::Insert, relay: 0, tip: 0, speed: Speed::Private };
    let p = plan(&from, &intent).map_err(err)?;
    let built = build(builder, &from, &p, POOL, [0x70; 20]).map_err(err)?;
    let event = Event::Settled(Settled { record: built.record.clone(), idx: built.idx.clone() });
    measure(&mut view, &own, &event)?;
    println!("{side}: idx {:?}, {} notes", built.idx, view.unspent().count());
    Ok(())
}
