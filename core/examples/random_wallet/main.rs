// SPDX-License-Identifier: AGPL-3.0-or-later

//! Random wallet transfers as NPW1, for the differential run of the STARKs
//! repository across every verifier of the transfer statement. Transfer i
//! of seed s: two wallets with keys drawn from the seed, a payment to the
//! first in ETH or a random token (with an ETH note for the fees), then
//! either a fast send from the pending note, or the insert (no relay or
//! tip, as nothing in the tree pays them yet; written, then proved here to
//! settle it) followed by a send to the second wallet or a withdrawal. Each
//! built transfer is written as `<out>/<i>-<kind>/witness.npw` with its
//! public words as `words.json`. The payment blindings come from the
//! system random source, so the bytes differ from run to run; the shapes
//! and values come from the seed.
//!
//!     cargo run --release --example random_wallet -- <seed> <count> <out-dir>

use shielded_pool_core::note::Asset;
use shielded_pool_core::payment::pay;
use shielded_pool_core::pool::Pool;
use shielded_pool_core::scan::{Event, Paid, Settled, View};
use shielded_pool_core::transfer::{build, plan, prove, Action, Built, Intent, Speed};
use zeroize::Zeroizing;

mod rng;
use rng::Rng;

const POOL: Pool = Pool { chain_id: 11_155_111, address: [0x5e; 20] };

fn name(asset: &Asset) -> &str {
    if *asset == [0; 20] {
        "ETH"
    } else {
        "token"
    }
}

fn e<T, E: std::fmt::Debug>(r: Result<T, E>) -> Result<T, String> {
    r.map_err(|x| format!("{x:?}"))
}

fn write(dir: &str, built: &Built) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|x| format!("{dir}: {x}"))?;
    let npw = Zeroizing::new(built.npw(&[]).ok_or("npw")?);
    std::fs::write(format!("{dir}/witness.npw"), npw.as_slice()).map_err(|x| x.to_string())?;
    let words: Vec<String> = built.words.iter().map(u64::to_string).collect();
    let json = format!("{{\"words\": [{}]}}\n", words.join(", "));
    std::fs::write(format!("{dir}/words.json"), json).map_err(|x| x.to_string())
}

fn one(g: &mut Rng, out: &str, i: u64) -> Result<String, String> {
    let (alice, bob) = (g.keys()?, g.keys()?);
    let asset: Asset =
        if g.upto(2) == 1 { [0; 20] } else { [0u8; 20].map(|_| g.next().to_le_bytes()[0]) };
    let paid = g.upto(1 << 40);
    let p = e(pay(&e(alice.address())?, &asset, paid))?;
    let mut events =
        vec![Event::Paid(Paid { index: 0, cm: p.cm, asset: p.asset, payment: p.payment })];
    if asset != [0; 20] {
        // A token transfer pays its relay and tip from an ETH note.
        let eth = e(pay(&e(alice.address())?, &[0; 20], g.upto(1 << 30).saturating_add(2000)))?;
        events.push(Event::Paid(Paid {
            index: 1,
            cm: eth.cm,
            asset: eth.asset,
            payment: eth.payment,
        }));
    }
    let mut view = e(View::recover(&alice, events.clone()))?;
    let (relay, tip) = (g.upto(1000).saturating_sub(1), g.upto(1000).saturating_sub(1));
    let intent = |action, speed| Intent { asset, action, relay, tip, speed };
    let to = e(bob.address())?;
    let units = g.upto(paid >> 1);
    if g.upto(3) == 1 {
        let send = intent(Action::Send { to, units }, Speed::Fast);
        let built = e(build(&alice, &view, &e(plan(&view, &send))?, POOL, [0x70; 20]))?;
        write(&format!("{out}/{i}-fast-send"), &built)?;
        return Ok(format!("{i}: {}, fast send of {units} from {paid}", name(&asset)));
    }
    let insert = e(build(
        &alice,
        &view,
        &e(plan(
            &view,
            &Intent { asset, action: Action::Insert, relay: 0, tip: 0, speed: Speed::Private },
        ))?,
        POOL,
        [0x70; 20],
    ))?;
    write(&format!("{out}/{i}-insert"), &insert)?;
    let proved = e(prove(insert, &|_| {}))?;
    events.push(Event::Settled(Settled { record: proved.record.clone(), idx: proved.idx }));
    e(view.read(&alice, events.last().ok_or("an event")?))?;
    let (kind, action) = if g.upto(2) == 1 {
        ("send", Action::Send { to, units })
    } else {
        ("withdraw", Action::Withdraw { to: [0u8; 20].map(|_| g.next().to_le_bytes()[0]), units })
    };
    let built = e(build(
        &alice,
        &view,
        &e(plan(&view, &intent(action, Speed::Private)))?,
        POOL,
        [0x70; 20],
    ))?;
    write(&format!("{out}/{i}-{kind}"), &built)?;
    Ok(format!("{i}: {}, insert, then {kind} of {units} from {paid}", name(&asset)))
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().collect();
    let [_, seed, count, out] = args.as_slice() else {
        return Err("usage: random_wallet <seed> <count> <out-dir>".into());
    };
    let seed: u64 = e(seed.parse())?;
    for i in 0..e(count.parse::<u64>())? {
        let mut g = Rng(seed.wrapping_mul(0x1_0000_0001).wrapping_add(i));
        println!("{}", one(&mut g, out, i)?);
    }
    Ok(())
}
