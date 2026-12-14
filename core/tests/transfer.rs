// SPDX-License-Identifier: AGPL-3.0-or-later

//! Transfers end to end through the API of the core. By default a wallet never
//! spends a note in the transfer that inserts it: the payment to Alice is inserted
//! with three pending payments of Carol as cover by a transfer that moves no
//! value, then spent by a later send to Bob against a root every earlier note
//! shares, proved and verified on a thread of its own; the view of every wallet
//! from the chain data alone, and recovery from the seed; then the gasless
//! withdrawal, proved and wrapped as an ERC-4337 operation. The explicit
//! [`Speed::Fast`] spends a note in the transfer that inserts it, against that
//! root R' of that transfer, and so names root index n + 1.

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

use common::{keys, ALICE, BOB, CAROL};
use shielded_pool_core::account::{withdrawal, Gas};
use shielded_pool_core::note::ETH;
use shielded_pool_core::payment::{pay, Pay};
use shielded_pool_core::pool::Pool;
use shielded_pool_core::record::Record;
use shielded_pool_core::scan::{Event, Paid, Settled, View};
use shielded_pool_core::transfer::{
    build, cover, plan, plan_inserting, prove, spawn, Action, Intent, Proved, Speed, Stage,
};
use shielded_pool_core::Error;

const POOL: Pool = Pool { chain_id: 11_155_111, address: [0x5e; 20] };
const RELAYER: [u8; 20] = [0x70; 20];

fn paid(index: u64, p: &Pay) -> Event {
    Event::Paid(Paid { index, cm: p.cm, asset: p.asset, payment: p.payment.clone() })
}

fn settled(p: &Proved) -> Event {
    Event::Settled(Settled { record: p.record.clone(), idx: p.idx.clone() })
}

fn intent(action: Action, relay: u64, speed: Speed) -> Intent {
    Intent { asset: ETH, action, relay, tip: 0, speed }
}

/// Carol pays herself at queue indices 0, 1, 3 and 4, Alice is paid
/// 100,000,000 units at index 2.
fn history() -> Vec<Event> {
    let (alice, carol) = (keys(ALICE).address().unwrap(), keys(CAROL).address().unwrap());
    (0..5)
        .map(|i| {
            let (to, units) = if i == 2 { (&alice, 100_000_000) } else { (&carol, 1 + i) };
            paid(i, &pay(to, &ETH, units).unwrap())
        })
        .collect()
}

#[test]
fn by_default_a_note_is_inserted_with_cover_and_spent_by_a_later_transfer() {
    let (alice, bob) = (keys(ALICE), keys(BOB));
    let mut events = history();
    let mut a = View::recover(&alice, events.clone()).unwrap();
    assert_eq!(
        (a.queued().len(), a.waiting(), a.balance(&ETH)),
        (1, vec![0, 1, 2, 3, 4], 100_000_000)
    );

    // Private: the pending note is not an input of the transfer that inserts it.
    let to = bob.address().unwrap();
    let send =
        Intent { tip: 2, ..intent(Action::Send { to, units: 50_000_000 }, 10, Speed::Private) };
    assert_eq!(plan(&a, &send).err(), Some(Error::Funds));

    // Alice inserts her note and three of Carol, in queue order, moving no value.
    let insert = plan(&a, &intent(Action::Insert, 0, Speed::Private)).unwrap();
    assert_eq!(
        (insert.idx.clone(), insert.inputs.clone(), insert.values),
        (vec![0, 1, 2, 3], [None, None], [0; 3])
    );
    let proved = prove(build(&alice, &a, &insert, POOL, RELAYER).unwrap(), &|_| {}).unwrap();
    let rec = Record::decode(&proved.record).unwrap();
    assert_eq!((rec.insert_index, rec.root_index, proved.idx.clone()), (0, 0, vec![0, 1, 2, 3]));
    events.push(settled(&proved));
    a.read(&alice, events.last().unwrap()).unwrap();
    assert_eq!(
        (a.queued().len(), a.waiting(), a.unspent().next().unwrap().position),
        (0, vec![4], 2)
    );

    // A later send spends it against the root at its own index, not its own R'.
    let p = plan(&a, &send).unwrap();
    assert_eq!(p.values, [50_000_000, 49_999_988, 0]);
    assert_eq!((p.idx.clone(), p.inputs[0].as_ref().unwrap().position), (vec![4], 2));
    let built = build(&alice, &a, &p, POOL, RELAYER).unwrap();
    let (tx, rx) = mpsc::channel();
    let proved = spawn(built, move |s| tx.send(s).unwrap()).join().unwrap().unwrap();
    let stages: Vec<Stage> = rx.iter().collect();
    assert_eq!(stages, [Stage::Trace, Stage::Prove, Stage::Encode, Stage::Verify, Stage::Done]);
    let rec = Record::decode(&proved.record).unwrap();
    assert_eq!((rec.insert_index, rec.root_index, proved.idx.clone()), (1, 1, vec![4]));
    assert_eq!(proved.words.len(), 80);

    events.push(settled(&proved));
    a.read(&alice, events.last().unwrap()).unwrap();
    let b = View::recover(&bob, events.clone()).unwrap();
    assert_eq!((a.balance(&ETH), b.balance(&ETH)), (49_999_988, 50_000_000));
    assert_eq!(
        (b.unspent().next().unwrap().position, a.unspent().next().unwrap().position),
        (12, 13)
    );
    assert_eq!(a.sent().len(), 2);
    assert_eq!(a.sent()[1].values, [50_000_000, 49_999_988, 0]);
    assert!(b.sent().is_empty() && a.waiting().is_empty());
    let restored = View::recover(&keys(ALICE), events.clone()).unwrap();
    assert_eq!(restored.balance(&ETH), a.balance(&ETH));
    assert_eq!(restored.tree().root(), rec.new_root);
    let c = View::recover(&keys(CAROL), events.clone()).unwrap();
    assert_eq!((c.balance(&ETH), c.unspent().count()), (1 + 2 + 4 + 5, 4));

    // Bob withdraws 10,000,000 units with no ETH outside the pool: the relay
    // covers an operation at 1 gwei, and the payee binds the gas fields.
    let gas = Gas::withdrawal(1_000_000_000, 1_000_000);
    let relay = gas.relay().unwrap();
    assert_eq!(relay, 7_800_000);
    let out = intent(Action::Withdraw { to: [0xbe; 20], units: 10_000_000 }, relay, Speed::Private);
    let p = plan(&b, &out).unwrap();
    assert_eq!((p.values, p.idx.clone()), ([0, 50_000_000 - 10_000_000 - relay, 0], vec![]));
    let proved = prove(build(&bob, &b, &p, POOL, gas.payee()).unwrap(), &|_| {}).unwrap();
    let op = withdrawal(&POOL.address, &proved, gas).unwrap();
    assert_eq!(op.sender, POOL.address);
    let rec = Record::decode(&proved.record).unwrap();
    assert_eq!((rec.amount_out, rec.counterparty, rec.root_index), (10_000_000, [0xbe; 20], 2));
    events.push(settled(&proved));
    let b = View::recover(&bob, events).unwrap();
    assert_eq!(b.balance(&ETH), u128::from(50_000_000 - 10_000_000 - relay));
}

#[test]
fn fast_spends_the_note_it_inserts_against_its_own_new_root() {
    let (alice, bob) = (keys(ALICE), keys(BOB));
    let mut events = history();
    let a = View::recover(&alice, events.clone()).unwrap();
    let to = bob.address().unwrap();
    let send = intent(Action::Send { to, units: 40_000_000 }, 10, Speed::Fast);
    let p = plan(&a, &send).unwrap();
    // The cover is the same; input 0 is the note at q2, position 8n + 2.
    assert_eq!((p.idx.clone(), p.inputs[0].as_ref().unwrap().position), (vec![0, 1, 2, 3], 2));
    let proved = prove(build(&alice, &a, &p, POOL, RELAYER).unwrap(), &|_| {}).unwrap();
    let rec = Record::decode(&proved.record).unwrap();
    assert_eq!((rec.insert_index, rec.root_index), (0, 1), "root index n + 1: the link is public");
    events.push(settled(&proved));
    let (a, b) =
        (View::recover(&alice, events.clone()).unwrap(), View::recover(&bob, events).unwrap());
    assert_eq!((a.balance(&ETH), b.balance(&ETH)), (59_999_990, 40_000_000));
    assert_eq!(a.waiting(), vec![4]);
}

#[test]
fn the_insert_names_pending_indices_only() {
    let (alice, carol) = (keys(ALICE), keys(CAROL));
    let events = history();
    let (a, c) =
        (View::recover(&alice, events.clone()).unwrap(), View::recover(&carol, events).unwrap());
    // The cover is the oldest four waiting, whoever owns them: it names no owner.
    assert_eq!((cover(&a), cover(&c)), (vec![0, 1, 2, 3], vec![0, 1, 2, 3]));
    let bob = View::default();
    assert!(cover(&bob).is_empty());
    let send = intent(Action::Insert, 0, Speed::Private);
    for bad in [vec![5], vec![2, 2], vec![0, 1, 2, 3, 4]] {
        assert_eq!(plan_inserting(&a, &send, &bad).err(), Some(Error::Shape));
    }
    let p = plan_inserting(&a, &send, &[4, 2]).unwrap();
    assert_eq!(a.window(&p.idx).unwrap()[1], a.window(&[2]).unwrap()[0]);
}

#[test]
fn a_view_refuses_history_out_of_order_or_against_its_tree() {
    let (alice, bob) = (keys(ALICE), keys(BOB));
    let p = pay(&alice.address().unwrap(), &ETH, 9).unwrap();
    assert!(View::recover(&alice, [paid(1, &p)]).is_err());
    let a = View::recover(&alice, [paid(0, &p)]).unwrap();
    let send = intent(Action::Send { to: bob.address().unwrap(), units: 4 }, 0, Speed::Fast);
    let built = build(&alice, &a, &plan(&a, &send).unwrap(), POOL, RELAYER).unwrap();
    // The same record read with other indices inserts another subtree than its root commits to.
    let mut wrong = a.clone();
    let settled = |idx: Vec<u64>| Event::Settled(Settled { record: built.record.clone(), idx });
    for bad in [vec![], vec![1], vec![0, 0]] {
        assert!(wrong.read(&alice, &settled(bad)).is_err());
    }
    assert_eq!(wrong.tree().count(), 0);
    wrong.read(&alice, &settled(vec![0])).unwrap();
    assert!(wrong.read(&alice, &settled(vec![0])).is_err());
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
        speed: Speed::Fast,
    };
    assert_eq!(plan(&a, &send(1_001)).err(), Some(Error::Funds));
    let p = plan(&a, &send(400)).unwrap();
    assert_eq!(p.values, [400, 600, 43]);
    let proved = prove(build(&alice, &a, &p, POOL, RELAYER).unwrap(), &|_| {}).unwrap();
    let mut all = events;
    all.push(settled(&proved));
    let (a, b) = (View::recover(&alice, all.clone()).unwrap(), View::recover(&bob, all).unwrap());
    assert_eq!((a.balance(&token), a.balance(&ETH)), (600, 43));
    assert_eq!((b.balance(&token), b.balance(&ETH)), (400, 0));
}
