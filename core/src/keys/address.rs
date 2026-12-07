// SPDX-License-Identifier: AGPL-3.0-or-later

//! The private address any wallet pays: the public key `pk` and the X-Wing
//! encapsulation key, with a version and a checksum.
//!
//! Bytes, 1,249: `version 0x01 || pk as its 32-byte word || encapsulation key
//! (1,216)`. Text: `"nonos1"`, then lower case base32 of the bytes followed by
//! the first four bytes of `SHA-256("nonos shielded pool address v1" || bytes)`,
//! about 2,000 characters, shared as a QR code or pasted whole. Every part derives from the
//! seed, so no registry or lookup is ever needed to pay an address.

use sha2::{Digest, Sha256};
use x_wing::EncapsulationKey;

use super::base32;
use super::receive::ENCAPSULATION_KEY_BYTES;
use crate::field::{canonical, from_word, to_word, Limbs, Word};
use crate::Error;

/// The address version this core reads and writes.
pub const VERSION: u8 = 0x01;
/// Bytes in an address: version, public key, encapsulation key.
pub const ADDRESS_BYTES: usize = 1 + 32 + ENCAPSULATION_KEY_BYTES;
const PREFIX: &str = "nonos1";
const CHECK_TAG: &[u8] = b"nonos shielded pool address v1";
const CHECK: usize = 4;

/// A recipient's public keys.
#[derive(Clone, PartialEq, Eq)]
pub struct Address {
    /// The public key every note to this address is tagged under.
    pub pk: Limbs,
    ek: Vec<u8>,
}

fn checksum(bytes: &[u8]) -> [u8; CHECK] {
    let h = Sha256::new().chain_update(CHECK_TAG).chain_update(bytes).finalize();
    let mut out = [0u8; CHECK];
    out.iter_mut().zip(h.iter()).for_each(|(o, b)| *o = *b);
    out
}

impl Address {
    /// The address of an public key and an encapsulation key; refused when the
    /// public key is not canonical or the encapsulation key does not parse.
    pub fn new(pk: Limbs, ek: &[u8]) -> Result<Address, Error> {
        if !canonical(&to_word(&pk)) || ek.len() != ENCAPSULATION_KEY_BYTES {
            return Err(Error::Address);
        }
        EncapsulationKey::try_from(ek).map_err(|_| Error::Address)?;
        Ok(Address { pk, ek: ek.to_vec() })
    }

    /// The X-Wing key a payment to this address is sealed to.
    pub fn encapsulation_key(&self) -> Result<EncapsulationKey, Error> {
        EncapsulationKey::try_from(self.ek.as_slice()).map_err(|_| Error::Address)
    }

    /// The address bytes.
    pub fn bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(ADDRESS_BYTES);
        out.push(VERSION);
        out.extend_from_slice(&to_word(&self.pk));
        out.extend_from_slice(&self.ek);
        out
    }

    /// The address as text.
    pub fn text(&self) -> String {
        let mut bytes = self.bytes();
        let check = checksum(&bytes);
        bytes.extend_from_slice(&check);
        let mut out = String::from(PREFIX);
        out.push_str(&base32::encode(&bytes));
        out
    }

    /// A short fingerprint to compare two copies of an address by eye: the first
    /// ten base32 characters of SHA-256 of its bytes.
    pub fn fingerprint(&self) -> String {
        let h = Sha256::digest(self.bytes());
        base32::encode(&h).chars().take(10).collect()
    }

    /// The address in a pasted or scanned text. Whitespace is ignored and letter
    /// case is not significant; a wrong prefix, version, length or checksum, a
    /// non-canonical public key or an invalid encapsulation key is refused.
    pub fn parse(text: &str) -> Result<Address, Error> {
        let clean: String =
            text.chars().filter(|c| !c.is_whitespace()).collect::<String>().to_ascii_lowercase();
        let body = clean.strip_prefix(PREFIX).ok_or(Error::Address)?;
        let bytes = base32::decode(body).ok_or(Error::Address)?;
        if bytes.len() != ADDRESS_BYTES.saturating_add(CHECK) {
            return Err(Error::Address);
        }
        let (payload, check) = bytes.split_at(ADDRESS_BYTES);
        if checksum(payload) != check || payload.first() != Some(&VERSION) {
            return Err(Error::Address);
        }
        let rest = payload.get(1..).ok_or(Error::Address)?;
        let (pk, ek) = rest.split_at(32);
        let pk: Word = pk.try_into().map_err(|_| Error::Address)?;
        Address::new(from_word(&pk), ek)
    }
}

impl core::fmt::Debug for Address {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "Address({})", self.fingerprint())
    }
}
