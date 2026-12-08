// SPDX-License-Identifier: AGPL-3.0-or-later

//! The wallet paths on secrets: `ct_prepare(kind)` does the public setup
//! from the input (a u64, little endian) and the host entropy, and
//! `ct_run` runs the path the host measures.

use shielded_pool_core::keys::{Address, Keys, Phrase, Seed};
use shielded_pool_core::note::ETH;
use shielded_pool_core::payment::{pay, xwing, PAYMENT};
use shielded_pool_core::pool::Pool;
use shielded_pool_core::scan::{Event, Paid, Settled, View};
use shielded_pool_core::transfer::{build, plan, Action, Intent, Plan, Speed};
use zeroize::Zeroizing;

const POOL: Pool = Pool { chain_id: 11_155_111, address: [0x5e; 20] };

enum State {
    Seed(Phrase),
    Keys(Seed),
    Pay(Box<Address>, u64),
    Open(Box<Keys>, Vec<u8>, [u8; 32]),
    Build(Box<(Keys, View, Plan)>),
}

static mut STATE: Option<State> = None;
static mut ADDRESS: Option<Address> = None;

fn keys(sk: [u64; 4], seed: u8) -> Keys {
    Keys::from_parts(Zeroizing::new(sk), &Zeroizing::new([seed; 32])).expect("keys")
}

fn intent(action: Action) -> Intent {
    let (relay, tip) = if action == Action::Insert { (0, 0) } else { (10, 3) };
    Intent { asset: ETH, action, relay, tip, speed: Speed::Private }
}

/// The view and plan of an insert (`send` false) or a send of half of a
/// payment of `paid` to the wallet of `alice`, as `build_paths` makes.
fn wallet(alice: &Keys, paid: u64, send: bool) -> (View, Plan) {
    let p = pay(&alice.address().expect("address"), &ETH, paid).expect("pay");
    let events = vec![Event::Paid(Paid { index: 0, cm: p.cm, asset: p.asset, payment: p.payment })];
    let mut view = View::recover(alice, events).expect("view");
    let insert = plan(&view, &intent(Action::Insert)).expect("plan");
    if !send {
        return (view, insert);
    }
    let built = build(alice, &view, &insert, POOL, [0x70; 20]).expect("build");
    let settled = Event::Settled(Settled { record: built.record.clone(), idx: built.idx.clone() });
    view.read(alice, &settled).expect("read");
    let to = keys([7, 8, 9, 10], 0xb0).address().expect("address");
    let send = plan(&view, &intent(Action::Send { to, units: paid >> 1 })).expect("plan");
    (view, send)
}

/// The public setup of path `kind` for the input: 0 a phrase to its seed,
/// 1 a seed to its keys and address, 2 a payment of the input value, 3 to
/// 5 an open of a payment sealed to the key (3), with its tag flipped (4)
/// or sealed to another wallet (5), 6 and 7 a build of an insert and of a
/// send from a wallet whose key and payment come from the input.
/// Gives the length of the phrase text for path 0, else 0.
#[no_mangle]
pub extern "C" fn ct_prepare(kind: u32) -> u32 {
    let v = u64::from_le_bytes(super::input().try_into().expect("a u64"));
    let bob = || keys([2, 2, 3, 4], 1);
    let state = match kind {
        0 => State::Seed(Phrase::generate(12).expect("phrase")),
        1 => State::Keys(Phrase::generate(12).and_then(|p| p.seed("")).expect("seed")),
        2 => State::Pay(Box::new(bob().address().expect("address")), (v >> 24) + 1),
        3..=5 => {
            let to = if kind == 5 { keys([102, 2, 3, 4], 101) } else { bob() };
            let p = pay(&to.address().expect("address"), &ETH, (v >> 24) + 1).expect("pay");
            let mut blob = p.payment;
            if kind == 4 {
                *blob.last_mut().expect("a tag") ^= 1;
            }
            State::Open(Box::new(bob()), blob, p.cm)
        }
        _ => {
            let alice = keys([v >> 1, v.rotate_left(17) >> 1, v.rotate_left(31) >> 1, 5], 0xa1);
            let (view, plan) = wallet(&alice, (v >> 24) + 1000, kind == 7);
            State::Build(Box::new((alice, view, plan)))
        }
    };
    let len = if let State::Seed(p) = &state { p.text().len() as u32 } else { 0 };
    // SAFETY: wasm runs one thread and the host calls one export at a time.
    unsafe { STATE = Some(state) };
    len
}

/// The measured path: a byte of what it gives, so it is not dropped.
#[no_mangle]
pub extern "C" fn ct_run() -> u32 {
    // SAFETY: as in `ct_prepare`, which ran first.
    let s = unsafe { (*core::ptr::addr_of!(STATE)).as_ref() }.expect("ct_prepare first");
    match s {
        State::Seed(p) => u32::from(p.seed("").is_ok()),
        State::Keys(seed) => {
            let a = Keys::from_seed(seed, 0).and_then(|k| k.address()).expect("address");
            let b = u32::from(a.bytes()[0]);
            // SAFETY: as in `ct_prepare`.
            unsafe { ADDRESS = Some(a) };
            b
        }
        State::Pay(to, units) => pay(to, &ETH, *units).map_or(0, |p| u32::from(p.cm[0])),
        State::Open(k, blob, cm) => {
            let blob = blob.get(..PAYMENT).unwrap_or(blob);
            xwing::open(blob, k.receive(), cm).map_or(1, |_| 0)
        }
        State::Build(b) => {
            let (k, view, plan) = &**b;
            build(k, view, plan, POOL, [0x70; 20]).map_or(0, |b| b.words.len() as u32)
        }
    }
}

/// A payment to the address path 1 derived, after it: its ML-KEM key
/// expands the same matrix from the public seed rho, so the host takes
/// these counts from those of path 1.
#[no_mangle]
pub extern "C" fn ct_public() -> u32 {
    // SAFETY: as in `ct_prepare`; path 1 ran first.
    let a = unsafe { (*core::ptr::addr_of!(ADDRESS)).as_ref() }.expect("path 1 first");
    pay(a, &ETH, 1).map_or(0, |p| u32::from(p.cm[0]))
}
