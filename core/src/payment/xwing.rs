// SPDX-License-Identifier: AGPL-3.0-or-later

//! The payment ciphertext: one note's opening sealed to its recipient's X-Wing
//! key, 1,186 bytes, one shape for every payment.
//!
//! | offset | bytes | field |
//! |---|---|---|
//! | 0 | 1 | version, `0x01` |
//! | 1 | 1 | view tag |
//! | 2 | 1,120 | X-Wing ciphertext: ML-KEM-768 (1,088), then X25519 (32) |
//! | 1,122 | 48 | the sealed opening: r's 32-byte word, the value (8), 8 zero bytes |
//! | 1,170 | 16 | the Poly1305 tag |
//!
//! From the X-Wing shared secret `ss`, HKDF-SHA256 with salt
//! `"nonos shielded pool payment v1"` expands the ChaCha20-Poly1305 key (info
//! `"key"`) and the view tag (info `"view tag"`, one byte). The associated data is
//! `version || view tag || cm`, so an opening reads only beside the commitment
//! it was sealed for. Each key seals one message, so the nonce is zero. The tag
//! depends on the per-payment secret, never on the recipient alone, so it
//! groups nothing; it lets a scan skip all but about 1 in 256 foreign payments
//! before the AEAD.

use hkdf::Hkdf;
use nonos_seal::{open as aead_open, seal as aead_seal, NONCE_LEN};
use sha2::Sha256;
use x_wing::{Ciphertext, EncapsulationKey, CIPHERTEXT_SIZE};
use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::field::{be8, canonical_limbs, from_word, random_bytes, to_word, Limbs, Word};
use crate::keys::ReceiveKey;
use crate::pool::VALUE_LIMIT;
use crate::Error;

/// The payment ciphertext's version.
pub const VERSION: u8 = 0x01;
/// Bytes in a payment ciphertext.
pub const PAYMENT: usize = 2 + CIPHERTEXT_SIZE + OPENING + TAG;
const OPENING: usize = 48;
const TAG: usize = 16;
const SEALED_AT: usize = 2 + CIPHERTEXT_SIZE;
const NONCE: [u8; NONCE_LEN] = [0u8; NONCE_LEN];
const SALT: &[u8] = b"nonos shielded pool payment v1";

/// What a recipient needs to spend a note besides its own keys and the public
/// asset: the owner tag's blinding and the value.
#[derive(Clone, PartialEq, Eq, Zeroize, ZeroizeOnDrop)]
pub struct Opening {
    /// The blinding r of the owner tag `H_T(pk, r)`.
    pub r: Limbs,
    /// The value in units.
    pub value: u64,
}

/// Why a payment ciphertext did not open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// Not this format's length or version.
    Shape,
    /// The view tag differs: almost surely another wallet's payment.
    Tag,
    /// The seal did not authenticate under this key and commitment.
    Auth,
    /// It opened to a blinding, value or padding no wallet writes.
    Malformed,
}

fn derive(ss: &[u8]) -> Option<([u8; 32], u8)> {
    let hk = Hkdf::<Sha256>::new(Some(SALT), ss);
    let (mut key, mut tag) = ([0u8; 32], [0u8; 1]);
    hk.expand(b"key", &mut key).ok()?;
    hk.expand(b"view tag", &mut tag).ok()?;
    Some((key, tag[0]))
}

fn aad(tag: u8, cm: &Word) -> [u8; 34] {
    let mut out = [0u8; 34];
    out[0] = VERSION;
    out[1] = tag;
    out.iter_mut().skip(2).zip(cm).for_each(|(d, s)| *d = *s);
    out
}

/// Seals `opening` to `to`, bound to the commitment `cm`, with fresh
/// encapsulation randomness.
pub fn seal(opening: &Opening, to: &EncapsulationKey, cm: &Word) -> Result<Vec<u8>, Error> {
    let mut randomness = random_bytes::<64>()?;
    let (ct, mut ss) = to.encapsulate_deterministic(&randomness.into());
    randomness.zeroize();
    let derived = derive(ss.as_slice());
    ss.as_mut_slice().zeroize();
    let (mut key, tag) = derived.ok_or(Error::Seal)?;
    let mut body = [0u8; OPENING];
    body.iter_mut().zip(to_word(&opening.r)).for_each(|(d, s)| *d = s);
    body.iter_mut().skip(32).zip(opening.value.to_be_bytes()).for_each(|(d, s)| *d = s);
    let mut sealed = [0u8; OPENING + TAG];
    let wrote = aead_seal(&key, &NONCE, &aad(tag, cm), &body, &mut sealed);
    key.zeroize();
    body.zeroize();
    if wrote != Ok(sealed.len()) {
        return Err(Error::Seal);
    }
    let mut blob = Vec::with_capacity(PAYMENT);
    blob.extend_from_slice(&[VERSION, tag]);
    blob.extend_from_slice(ct.as_slice());
    blob.extend_from_slice(&sealed);
    Ok(blob)
}

/// Opens a payment ciphertext sealed to `key` for the commitment `cm`.
pub fn open(blob: &[u8], key: &ReceiveKey, cm: &Word) -> Result<Opening, Refusal> {
    if blob.len() != PAYMENT || blob.first() != Some(&VERSION) {
        return Err(Refusal::Shape);
    }
    let ct = blob.get(2..SEALED_AT).ok_or(Refusal::Shape)?;
    let ct = Ciphertext::try_from(ct).map_err(|_| Refusal::Shape)?;
    let mut ss = key.decapsulate(&ct);
    let derived = derive(ss.as_slice());
    ss.as_mut_slice().zeroize();
    let (mut aead_key, tag) = derived.ok_or(Refusal::Shape)?;
    if blob.get(1) != Some(&tag) {
        aead_key.zeroize();
        return Err(Refusal::Tag);
    }
    let sealed = blob.get(SEALED_AT..).ok_or(Refusal::Shape)?;
    let mut body = [0u8; OPENING];
    let opened = aead_open(&aead_key, &NONCE, &aad(tag, cm), sealed, &mut body);
    aead_key.zeroize();
    if opened != Ok(OPENING) {
        return Err(Refusal::Auth);
    }
    let r = from_word(&body.get(..32).and_then(|w| w.try_into().ok()).unwrap_or([0xff; 32]));
    let value = u64::from_be_bytes(be8(body.get(32..40).unwrap_or_default()));
    let padded = body.get(40..).is_some_and(|p| p.iter().all(|&b| b == 0));
    body.zeroize();
    if !canonical_limbs(&r) || value >= VALUE_LIMIT || !padded {
        return Err(Refusal::Malformed);
    }
    Ok(Opening { r, value })
}
