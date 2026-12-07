// SPDX-License-Identifier: AGPL-3.0-or-later

//! The receiving key: an X-Wing (ML-KEM-768 with X25519) key pair whose public
//! half is in the address. A payment stays sealed while either ML-KEM-768 or
//! X25519 holds. The key pair decrypts payments and cannot spend them.

use x_wing::{
    Ciphertext, Decapsulate, DecapsulationKey, Decapsulator, KeyExport, SharedKey,
    ENCAPSULATION_KEY_SIZE,
};
use zeroize::Zeroizing;

/// Bytes in an X-Wing encapsulation key: ML-KEM-768's 1,184, then X25519's 32.
pub const ENCAPSULATION_KEY_BYTES: usize = ENCAPSULATION_KEY_SIZE;

/// This account's X-Wing key pair. The decapsulation key is wiped on drop.
pub struct ReceiveKey {
    dk: DecapsulationKey,
}

impl ReceiveKey {
    /// The key pair of a 32-byte X-Wing seed.
    pub(crate) fn from_seed(seed: &Zeroizing<[u8; 32]>) -> ReceiveKey {
        ReceiveKey { dk: DecapsulationKey::from(**seed) }
    }

    /// The public half a payer seals to.
    pub fn encapsulation_key(&self) -> [u8; ENCAPSULATION_KEY_BYTES] {
        let mut out = [0u8; ENCAPSULATION_KEY_BYTES];
        out.copy_from_slice(&self.dk.encapsulation_key().to_bytes());
        out
    }

    /// The shared secret of an X-Wing ciphertext sealed to this key. A ciphertext
    /// sealed to another key gives an unrelated secret, never an error.
    pub(crate) fn decapsulate(&self, ct: &Ciphertext) -> SharedKey {
        self.dk.decapsulate(ct)
    }
}
