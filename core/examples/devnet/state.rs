// SPDX-License-Identifier: AGPL-3.0-or-later

//! The wallets the driver holds, and the commands that prove nothing.

use std::collections::BTreeMap;

use serde_json::{json, Value};
use shielded_pool_core::account::abi::pay_call;
use shielded_pool_core::field::Limbs;
use shielded_pool_core::keys::{Address, Keys, Phrase};
use shielded_pool_core::payment::pay;
use shielded_pool_core::pool::Pool;
use shielded_pool_core::scan::{Event, Paid, Settled, View};
use zeroize::Zeroizing;

use crate::json::{bytes, e, fixed, hex, num, nums, text};

/// One wallet: its keys and its view of the pool.
pub struct Wallet {
    pub keys: Keys,
    pub view: View,
    /// The view as `save` kept it: an older tree, with notes spent since.
    pub saved: Option<View>,
    /// The spend key of a wallet made from raw parts, for `far`.
    pub sk: Option<Zeroizing<Limbs>>,
}

/// The pool, every wallet, and the events read so far, in chain order.
#[derive(Default)]
pub struct State {
    pub pool: Option<Pool>,
    pub wallets: BTreeMap<String, Wallet>,
    events: Vec<Event>,
}

impl State {
    pub fn pool(&self) -> Result<Pool, String> {
        self.pool.ok_or_else(|| String::from("no pool yet"))
    }

    pub fn wallet(&self, req: &Value) -> Result<&Wallet, String> {
        let name = text(req, "name")?;
        self.wallets.get(name).ok_or_else(|| format!("no wallet {name}"))
    }

    /// Every wallet reads the next event of the pool.
    pub fn read(&mut self, event: Event) -> Result<Value, String> {
        for w in self.wallets.values_mut() {
            e(w.view.read(&w.keys, &event))?;
        }
        self.events.push(event);
        Ok(json!({}))
    }

    /// A wallet from a seed phrase, or from a raw spend key and X-Wing seed.
    /// It reads the whole history first: a wallet added late is a recovery.
    fn add(&mut self, req: &Value) -> Result<Value, String> {
        let (keys, sk) = if req.get("sk").is_some() {
            let sk: Limbs = nums(req, "sk")?.try_into().map_err(|_| "sk is four limbs")?;
            let seed = Zeroizing::new(fixed::<32>(req, "seed")?);
            (e(Keys::from_parts(Zeroizing::new(sk), &seed))?, Some(Zeroizing::new(sk)))
        } else {
            let seed = e(e(Phrase::parse(text(req, "phrase")?))?.seed(""))?;
            (e(Keys::from_seed(&seed, 0))?, None)
        };
        let view = e(View::recover(&keys, self.events.iter().cloned()))?;
        let address = e(keys.address())?.text();
        let wallet = Wallet { keys, view, saved: None, sk };
        self.wallets.insert(text(req, "name")?.to_string(), wallet);
        Ok(json!({ "address": address }))
    }

    /// What a wallet holds: its notes in the tree, its pending payments, the
    /// queue indices pending for anyone, and the tree it rebuilt.
    fn view(&self, req: &Value) -> Result<Value, String> {
        let v = &self.wallet(req)?.view;
        let note = |asset: &[u8; 20], value: u64| json!({ "asset": hex(asset), "value": value });
        let unspent: Vec<Value> = v.unspent().map(|o| note(&o.note.asset, o.note.value)).collect();
        let queued: Vec<Value> = v.queued().iter().map(|(_, n)| note(&n.asset, n.value)).collect();
        Ok(json!({ "count": v.tree().count(), "root": hex(&v.tree().root()), "unspent": unspent,
                   "queued": queued, "waiting": v.waiting(), "sent": v.sent().len() }))
    }

    fn save(&mut self, req: &Value) -> Result<Value, String> {
        let name = text(req, "name")?;
        let w = self.wallets.get_mut(name).ok_or_else(|| format!("no wallet {name}"))?;
        w.saved = Some(w.view.clone());
        Ok(json!({ "count": w.view.tree().count() }))
    }

    pub fn handle(&mut self, req: &Value) -> Result<Value, String> {
        match text(req, "cmd")? {
            "pool" => {
                let pool =
                    Pool { chain_id: num(req, "chain_id")?, address: fixed(req, "address")? };
                self.pool = Some(pool);
                Ok(json!({}))
            }
            "wallet" => self.add(req),
            "pay" => {
                let to = e(Address::parse(text(req, "to")?))?;
                let p = e(pay(&to, &fixed(req, "asset")?, num(req, "units")?))?;
                Ok(json!({ "call": hex(&pay_call(&p)), "cm": hex(&p.cm) }))
            }
            "paid" => self.read(Event::Paid(Paid {
                index: num(req, "index")?,
                cm: fixed(req, "cm")?,
                asset: fixed(req, "asset")?,
                payment: bytes(req, "payment")?,
            })),
            "settled" => {
                let settled = Settled { record: bytes(req, "record")?, idx: nums(req, "idx")? };
                self.read(Event::Settled(settled))
            }
            "view" => self.view(req),
            "save" => self.save(req),
            "transfer" => crate::transfer::run(self, req),
            "fill" => crate::fill::fill(self, req),
            "far" => crate::far::spend(self, req),
            other => Err(format!("unknown command {other}")),
        }
    }
}
