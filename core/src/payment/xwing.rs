// SPDX-License-Identifier: AGPL-3.0-or-later

//! The payment ciphertext: one note's opening sealed to its recipient's X-Wing
//! key, 1,186 bytes, one shape for every payment.
//!
//! | offset | bytes | field |
//! |---|---|---|
//! | 0 | 1 | version, `0x01` |
//! | 1 | 1 | view tag |
//! | 2 | 1,120 | X-Wing ciphertext: ML-KEM-768 (1,088), then X25519 (32) |
//! | 1,122 | 48 | the sealed opening: r0, r1, r2 (8 each), the value (8), 16 zero bytes |
//! | 1,170 | 16 | the Poly1305 tag |
//!
//! Each lane of the blinding and the value is 8 bytes big-endian; the opening
//! reads only with every lane below p, the value below 2^61 and the padding zero.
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

use crate::field::{be8, canonical_limbs, random_bytes, Blind, Word};
use crate::keys::ReceiveKey;
use crate::pool::VALUE_LIMIT;
use crate::Error;

/// The payment ciphertext's version.
pub const VERSION: u8 = 0x01;
/// Bytes in a payment ciphertext.
pub const PAYMENT: usize = 2 + CIPHERTEXT_SIZE + OPENING + TAG;
const OPENING: usize = 48;
const R_BYTES: usize = 24;
const VALUE_END: usize = R_BYTES + 8;
const TAG: usize = 16;
const SEALED_AT: usize = 2 + CIPHERTEXT_SIZE;
const NONCE: [u8; NONCE_LEN] = [0u8; NONCE_LEN];
const SALT: &[u8] = b"nonos shielded pool payment v1";

/// What a recipient needs to spend a note besides its own keys and the public
/// asset: the owner tag's blinding and the value.
#[derive(Clone, PartialEq, Eq, Zeroize, ZeroizeOnDrop)]
pub struct Opening {
    /// The three-lane blinding r of the owner tag `compress(pk, [r0, r1, r2, 6])`.
    pub r: Blind,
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
    let lanes = opening.r.iter().chain([&opening.value]);
    body.chunks_exact_mut(8).zip(lanes).for_each(|(d, s)| d.copy_from_slice(&s.to_be_bytes()));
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
    // The seal is opened whatever the view tag, so a payment to another
    // wallet and one with a bad seal take one path to their refusal.
    let seen = blob.get(1) == Some(&tag);
    let sealed = blob.get(SEALED_AT..).ok_or(Refusal::Shape)?;
    let mut body = [0u8; OPENING];
    let opened = aead_open(&aead_key, &NONCE, &aad(tag, cm), sealed, &mut body) == Ok(OPENING);
    aead_key.zeroize();
    let missed = [Refusal::Tag, Refusal::Auth];
    if core::hint::black_box(u8::from(seen) & u8::from(opened)) == 0 {
        // A seal that opens under a wrong view tag left its plaintext here.
        body.zeroize();
        return Err(missed.get(usize::from(seen)).copied().unwrap_or(Refusal::Auth));
    }
    let mut r: Blind = [0; 3];
    r.iter_mut().zip(body.chunks_exact(8)).for_each(|(l, c)| *l = u64::from_be_bytes(be8(c)));
    let value = u64::from_be_bytes(be8(body.get(R_BYTES..VALUE_END).unwrap_or_default()));
    let padded = body.get(VALUE_END..).is_some_and(|p| p.iter().all(|&b| b == 0));
    body.zeroize();
    let opening = Opening { r, value };
    r.zeroize();
    if !canonical_limbs(&opening.r) || value >= VALUE_LIMIT || !padded {
        return Err(Refusal::Malformed);
    }
    Ok(opening)
}
