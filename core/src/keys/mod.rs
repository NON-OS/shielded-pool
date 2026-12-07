// SPDX-License-Identifier: AGPL-3.0-or-later

//! The keys of one account, all from the seed phrase.
//!
//! ```text
//! phrase --BIP-39--> seed --BIP-32 m/1314082892'/i'--> account material
//!   account material --HKDF--> sk (4 limbs) --H_NK--> nk --H_PK--> pk
//!                                                     nk --HKDF--> ovk
//!   account material --HKDF--> X-Wing seed --> receiving key pair
//! ```
//!
//! `sk` proves ownership inside a transfer and never leaves the device; `nk`
//! computes nullifiers; `pk` and the X-Wing encapsulation key form the address;
//! `ovk` reopens the sender's own change and history. A restored phrase
//! restores every key, and with them every note the chain holds for them.

mod address;
mod base32;
mod derive;
mod outgoing;
mod phrase;
mod receive;

pub use address::{Address, ADDRESS_BYTES};
pub use derive::PURPOSE;
pub use outgoing::OutgoingKey;
pub use phrase::{Phrase, Seed};
pub use receive::{ReceiveKey, ENCAPSULATION_KEY_BYTES};

use zeroize::Zeroizing;

use crate::field::Limbs;
use crate::note::hash;
use crate::Error;

/// Every key of one account.
pub struct Keys {
    sk: Zeroizing<Limbs>,
    nk: Zeroizing<Limbs>,
    pk: Limbs,
    receive: ReceiveKey,
    outgoing: OutgoingKey,
}

impl Keys {
    /// The keys of account `index` of a seed.
    pub fn from_seed(seed: &Seed, index: u32) -> Result<Keys, Error> {
        let material = derive::Material::of(seed, index)?;
        Keys::from_parts(material.spend_key()?, &material.receive_seed()?)
    }

    /// The keys of a spend key and an X-Wing seed, as `from_seed` derives them.
    pub fn from_parts(
        sk: Zeroizing<Limbs>,
        x_wing_seed: &Zeroizing<[u8; 32]>,
    ) -> Result<Keys, Error> {
        if !crate::field::canonical_limbs(sk.as_slice()) {
            return Err(Error::Derive);
        }
        let nk = Zeroizing::new(hash::nk(&sk));
        let outgoing = OutgoingKey::from_nk(&nk).ok_or(Error::Derive)?;
        Ok(Keys {
            pk: hash::pk(&nk),
            sk,
            nk,
            receive: ReceiveKey::from_seed(x_wing_seed),
            outgoing,
        })
    }

    /// The spend key, for the prover's witness.
    pub(crate) fn sk(&self) -> &Limbs {
        &self.sk
    }

    /// The nullifier key.
    pub fn nk(&self) -> &Limbs {
        &self.nk
    }

    /// The public key the address publishes.
    pub fn pk(&self) -> &Limbs {
        &self.pk
    }

    /// The X-Wing receiving key.
    pub fn receive(&self) -> &ReceiveKey {
        &self.receive
    }

    /// The outgoing key.
    pub fn outgoing(&self) -> &OutgoingKey {
        &self.outgoing
    }

    /// The address other wallets pay.
    pub fn address(&self) -> Result<Address, Error> {
        Address::new(self.pk, &self.receive.encapsulation_key())
    }
}

impl core::fmt::Debug for Keys {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("Keys(redacted)")
    }
}
