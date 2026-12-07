// SPDX-License-Identifier: AGPL-3.0-or-later

//! Transfers end to end through the core's own API: a public payment to Alice,
//! a private send from Alice to Bob that spends that payment in the transfer
//! that inserts it, proved and verified on a thread of its own; both wallets'
//! views from the chain data alone, and recovery from the seed; then Bob's
//! gasless withdrawal, proved and wrapped as an ERC-4337 operation.

// A test indexes, unwraps and does plain arithmetic on its own constants.
#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::arithmetic_side_effects,
    clippy::integer_division,
    clippy::modulo_arithmetic
)]

mod common;

use std::sync::mpsc;

use common::{keys, ALICE, BOB};
use shielded_pool_core::account::{withdrawal, Gas, ENTRY_POINT};
use shielded_pool_core::note::ETH;
use shielded_pool_core::payment::pay;
use shielded_pool_core::pool::Pool;
use shielded_pool_core::record::Record;
use shielded_pool_core::scan::{Event, Paid, Settled, View};
use shielded_pool_core::transfer::{build, plan, prove, spawn, Action, Intent, Stage};

const POOL: Pool = Pool { chain_id: 11_155_111, address: [0x5e; 20] };
const RELAYER: [u8; 20] = [0x70; 20];

fn paid(index: u64, p: &shielded_pool_core::payment::Pay) -> Event {
    Event::Paid(Paid { index, cm: p.cm, asset: p.asset, payment: p.payment.clone() })
}

#[test]
fn a_send_and_a_gasless_withdrawal_prove_and_every_wallet_finds_its_notes() {
    let (alice, bob) = (keys(ALICE), keys(BOB));
    let mut events = vec![paid(0, &pay(&alice.address().unwrap(), &ETH, 100_000_000).unwrap())];
    let mut a = View::recover(&alice, events.clone()).unwrap();
    assert_eq!((a.queued().len(), a.ready(), a.balance(&ETH)), (1, 1, 100_000_000));

    // Alice pays Bob 50,000,000 units, a relay of 10 and a tip of 2 to whoever submits.
    let to = bob.address().unwrap();
    let intent =
        Intent { asset: ETH, action: Action::Send { to, units: 50_000_000 }, relay: 10, tip: 2 };
    let p = plan(&a, &intent).unwrap();
    assert_eq!(p.values, [50_000_000, 49_999_988, 0]);
    assert_eq!((p.k, p.inputs[0].as_ref().unwrap().position), (1, 0));
    let built = build(&alice, &a, &p, POOL, RELAYER).unwrap();
    let (tx, rx) = mpsc::channel();
    let proved = spawn(built, move |s| tx.send(s).unwrap()).join().unwrap().unwrap();
    let stages: Vec<Stage> = rx.iter().collect();
    assert_eq!(stages, [Stage::Trace, Stage::Prove, Stage::Encode, Stage::Verify, Stage::Done]);
    let rec = Record::decode(&proved.record).unwrap();
    // It spends the payment it inserts, so its memberships use its own new root.
    assert_eq!((rec.insert_index, rec.root_index, proved.k), (0, 1, 1));
    assert_eq!(proved.words.len(), 80);

    events.push(Event::Settled(Settled { record: proved.record.clone(), k: proved.k }));
    a.read(&alice, events.last().unwrap()).unwrap();
    let b = View::recover(&bob, events.clone()).unwrap();
    assert_eq!(a.balance(&ETH), 49_999_988);
    assert_eq!(b.balance(&ETH), 50_000_000);
    assert_eq!(b.unspent().next().unwrap().position, 4);
    assert_eq!(a.unspent().next().unwrap().position, 5);
    assert_eq!(a.sent().len(), 1);
    assert_eq!(a.sent()[0].values, [50_000_000, 49_999_988, 0]);
    assert!(b.sent().is_empty());
    let restored = View::recover(&keys(ALICE), events.clone()).unwrap();
    assert_eq!(restored.balance(&ETH), a.balance(&ETH));
    assert_eq!(restored.tree().root(), rec.new_root);

    // Bob withdraws 10,000,000 units with no ETH outside the pool: the relay
    // covers an operation at 1 gwei, and the EntryPoint is the payee.
    let gas = Gas::withdrawal(1_000_000_000, 1_000_000);
    let relay = gas.relay().unwrap();
    assert_eq!(relay, 7_600_000);
    let out = Intent {
        asset: ETH,
        action: Action::Withdraw { to: [0xbe; 20], units: 10_000_000 },
        relay,
        tip: 0,
    };
    let p = plan(&b, &out).unwrap();
    assert_eq!(p.values, [0, 50_000_000 - 10_000_000 - relay, 0]);
    let proved = prove(build(&bob, &b, &p, POOL, ENTRY_POINT).unwrap(), &|_| {}).unwrap();
    let op = withdrawal(&POOL.address, &proved, gas).unwrap();
    assert_eq!(op.sender, POOL.address);
    let rec = Record::decode(&proved.record).unwrap();
    assert_eq!((rec.amount_out, rec.counterparty, rec.root_index), (10_000_000, [0xbe; 20], 1));
    events.push(Event::Settled(Settled { record: proved.record, k: proved.k }));
    let b = View::recover(&bob, events).unwrap();
    assert_eq!(b.balance(&ETH), u128::from(50_000_000 - 10_000_000 - relay));
}

#[test]
fn a_view_refuses_history_out_of_order_or_against_its_tree() {
    let (alice, bob) = (keys(ALICE), keys(BOB));
    let p = pay(&alice.address().unwrap(), &ETH, 9).unwrap();
    assert!(View::recover(&alice, [paid(1, &p)]).is_err());
    let a = View::recover(&alice, [paid(0, &p)]).unwrap();
    let send = Intent {
        asset: ETH,
        action: Action::Send { to: bob.address().unwrap(), units: 4 },
        relay: 0,
        tip: 0,
    };
    let built = build(&alice, &a, &plan(&a, &send).unwrap(), POOL, RELAYER).unwrap();
    // The same record read with k = 0 inserts another subtree than its root commits to.
    let mut wrong = a.clone();
    let settled = |k| Event::Settled(Settled { record: built.record.clone(), k });
    assert!(wrong.read(&alice, &settled(0)).is_err());
    assert_eq!(wrong.tree().count(), 0);
    wrong.read(&alice, &settled(1)).unwrap();
    assert!(wrong.read(&alice, &settled(1)).is_err());
}

#[test]
fn a_token_send_pays_its_relay_from_an_eth_note_and_proves() {
    let (alice, bob) = (keys(ALICE), keys(BOB));
    let token = [0xa0; 20];
    let me = alice.address().unwrap();
    let events =
        vec![paid(0, &pay(&me, &token, 1_000).unwrap()), paid(1, &pay(&me, &ETH, 50).unwrap())];
    let a = View::recover(&alice, events.clone()).unwrap();
    let to = bob.address().unwrap();
    let send = |units| Intent {
        asset: token,
        action: Action::Send { to: to.clone(), units },
        relay: 7,
        tip: 0,
    };
    assert_eq!(plan(&a, &send(1_001)).err(), Some(shielded_pool_core::Error::Funds));
    let p = plan(&a, &send(400)).unwrap();
    assert_eq!(p.values, [400, 600, 43]);
    let proved = prove(build(&alice, &a, &p, POOL, RELAYER).unwrap(), &|_| {}).unwrap();
    let mut all = events;
    all.push(Event::Settled(Settled { record: proved.record, k: proved.k }));
    let (a, b) = (View::recover(&alice, all.clone()).unwrap(), View::recover(&bob, all).unwrap());
    assert_eq!((a.balance(&token), a.balance(&ETH)), (600, 43));
    assert_eq!((b.balance(&token), b.balance(&ETH)), (400, 0));
}
