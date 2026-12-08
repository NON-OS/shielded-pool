// SPDX-License-Identifier: AGPL-3.0-or-later

//! The wallet core building transfers on secrets, for `ci/ct_build.py`:
//! one public shape (an ETH payment to the wallet, the insert of it, then
//! a send of part of it to a fixed recipient with a fixed relay and tip)
//! and secrets from a seed (the spend key, the amount paid and the amount
//! sent; every blinding and the X-Wing encapsulations are drawn fresh).
//! The receive keys stay fixed: ML-KEM samples from the bytes of a public
//! key, so its work depends on the key, which is public. Both builds run
//! inside `measure`, the function callgrind collects in.
//!
//!     cargo run --release --example build_paths -- <seed>

use shielded_pool_core::keys::Keys;
use shielded_pool_core::note::ETH;
use shielded_pool_core::payment::pay;
use shielded_pool_core::pool::Pool;
use shielded_pool_core::scan::{Event, Paid, Settled, View};
use shielded_pool_core::transfer::{build, plan, Action, Built, Intent, Plan, Speed};
use zeroize::Zeroizing;

const POOL: Pool = Pool { chain_id: 11_155_111, address: [0x5e; 20] };

fn e<T, E: std::fmt::Debug>(r: Result<T, E>) -> Result<T, String> {
    r.map_err(|x| format!("{x:?}"))
}

/// The builds callgrind collects in.
#[inline(never)]
fn measure(keys: &Keys, view: &View, plan: &Plan) -> Result<Built, String> {
    e(build(keys, view, plan, POOL, [0x70; 20]))
}

fn main() -> Result<(), String> {
    let seed: u64 = e(std::env::args().nth(1).unwrap_or_default().parse())?;
    let mut s = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
    let mut next = move || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        s
    };
    let sk = Zeroizing::new([0; 4].map(|_: u64| next() >> 1));
    let alice = e(Keys::from_parts(sk, &Zeroizing::new([0xa1; 32])))?;
    let bob = e(Keys::from_parts(Zeroizing::new([7, 8, 9, 10]), &Zeroizing::new([0xb0; 32])))?;
    let paid = (next() >> 24).saturating_add(1000);
    let p = e(pay(&e(alice.address())?, &ETH, paid))?;
    let mut events =
        vec![Event::Paid(Paid { index: 0, cm: p.cm, asset: p.asset, payment: p.payment })];
    let mut view = e(View::recover(&alice, events.clone()))?;
    let insert =
        Intent { asset: ETH, action: Action::Insert, relay: 0, tip: 0, speed: Speed::Private };
    let built = measure(&alice, &view, &e(plan(&view, &insert))?)?;
    events.push(Event::Settled(Settled { record: built.record.clone(), idx: built.idx.clone() }));
    e(view.read(&alice, events.last().ok_or("an event")?))?;
    let units = paid >> 1;
    let to = e(bob.address())?;
    let send = Intent {
        asset: ETH,
        action: Action::Send { to, units },
        relay: 10,
        tip: 3,
        speed: Speed::Private,
    };
    let built = measure(&alice, &view, &e(plan(&view, &send))?)?;
    println!("{} words", built.words.len());
    Ok(())
}
