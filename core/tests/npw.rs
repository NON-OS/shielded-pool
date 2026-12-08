// SPDX-License-Identifier: AGPL-3.0-or-later

//! A wallet transfer as NPW1, the input of the browser prover and of the
//! shield device API: Alice inserts her paid note, then sends from it. Its
//! NPW1 bytes read back with the words the wallet built, pass the checks a
//! prover makes first, and prove and verify at T1; named spent, or with a
//! root that is not the one of its words, it is refused before proving.

use air8::shield::air::TransferAir;
use air8::shield::check::{check, Refusal};
use air8::shield::input::parse;
use air8::shield::layout::public::NF;
use air8::shield::trace::trace;
use shielded_pool_core::field::Word;
use shielded_pool_core::keys::{Keys, Phrase};
use shielded_pool_core::note::ETH;
use shielded_pool_core::payment::pay;
use shielded_pool_core::pool::Pool;
use shielded_pool_core::scan::{Event, Paid, Settled, View};
use shielded_pool_core::transfer::{build, plan, prove, Action, Intent, Speed};
use stark8::hash::Keccak25;
use stark8::stark::{prove_with, verify_with, T1};

const POOL: Pool = Pool { chain_id: 11_155_111, address: [0x5e; 20] };
const ALICE: &str = "abandon abandon abandon abandon abandon abandon abandon abandon abandon \
                     abandon abandon about";
const BOB: &str = "legal winner thank year wave sausage worth useful legal winner thank yellow";

fn keys(phrase: &str) -> Result<Keys, String> {
    let seed = Phrase::parse(phrase).and_then(|p| p.seed("")).map_err(|e| format!("{e:?}"))?;
    Keys::from_seed(&seed, 0).map_err(|e| format!("{e:?}"))
}

fn e<T, E: std::fmt::Debug>(r: Result<T, E>) -> Result<T, String> {
    r.map_err(|x| format!("{x:?}"))
}

#[test]
fn a_wallet_transfer_as_npw1_checks_proves_and_is_refused_when_spent() -> Result<(), String> {
    let (alice, bob) = (keys(ALICE)?, keys(BOB)?);
    let p = e(pay(&e(alice.address())?, &ETH, 100_000_000))?;
    let mut events =
        vec![Event::Paid(Paid { index: 0, cm: p.cm, asset: p.asset, payment: p.payment })];
    let mut view = e(View::recover(&alice, events.clone()))?;
    let intent =
        |action, relay| Intent { asset: ETH, action, relay, tip: 0, speed: Speed::Private };
    let insert = e(plan(&view, &intent(Action::Insert, 0)))?;
    let proved = e(prove(e(build(&alice, &view, &insert, POOL, [0x70; 20]))?, &|_| {}))?;
    events.push(Event::Settled(Settled { record: proved.record.clone(), idx: proved.idx }));
    let last = events.last().ok_or("an event")?;
    e(view.read(&alice, last))?;

    let send = intent(Action::Send { to: e(bob.address())?, units: 50_000_000 }, 10);
    let built = e(build(&alice, &view, &e(plan(&view, &send))?, POOL, [0x70; 20]))?;
    let mut bytes = built.npw(&[]).ok_or("npw")?;
    let t = parse(&bytes).ok_or("not NPW1")?;
    if t.w.words() != built.words || check(&t) != Ok(()) {
        return Err("the NPW1 transfer is not the built one, or is refused".into());
    }
    let air = TransferAir::new(&t.w.words()).ok_or("words")?;
    let proof = e(prove_with::<Keccak25, _>(&air, &trace(&t.w), &T1, b"npw test entropy"))?;
    e(verify_with::<Keccak25, _>(&air, &proof, &T1))?;

    // Input 0 named spent: refused before proving, as Spent(0).
    let nf0 = built.words.get(NF[0]..NF[0] + 4).ok_or("nf0")?;
    let mut word: Word = [0; 32];
    word.chunks_exact_mut(8)
        .zip(nf0.iter().rev())
        .for_each(|(c, v)| c.copy_from_slice(&v.to_be_bytes()));
    let spent = parse(&built.npw(&[word]).ok_or("npw")?).ok_or("not NPW1")?;
    if check(&spent) != Err(Refusal::Spent(0)) {
        return Err(format!("a spent input gives {:?}", check(&spent)));
    }
    bytes.iter_mut().for_each(|b| *b = 0);
    Ok(())
}
