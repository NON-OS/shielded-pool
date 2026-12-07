// SPDX-License-Identifier: AGPL-3.0-or-later

//! From the seed to an account's key material.
//!
//! Account `i` is the hardened BIP-32 node `m / 1314082892' / i'` of the seed
//! (1314082892 is "NSPL" in ASCII), so its keys share nothing with the seed's
//! Ethereum accounts and no account's keys are computable from another's. The
//! node's key and chain code are the input keying material of HKDF-SHA256 with
//! salt `"nonos shielded pool keys v1"`, and each key is one expansion under its
//! own label:
//!
//! - the spend key `sk`: 64 bytes under `"nonos shielded pool spend key v1"`,
//!   read as 8-byte big-endian chunks, the first four below p (rejection, so the
//!   key is uniform);
//! - the X-Wing receiving seed: 32 bytes under
//!   `"nonos shielded pool receive key v1"`.
//!
//! Changing a label changes every key under it, and the wallet no longer finds
//! its notes.

use hkdf::Hkdf;
use nonos_hd::bip32::{child_hardened, master_from_seed};
use sha2::Sha256;
use zeroize::{Zeroize, Zeroizing};

use super::phrase::Seed;
use crate::field::{limbs_from_bytes, Limbs};
use crate::Error;

/// The BIP-32 purpose index of every account of the pool, "NSPL" in ASCII.
pub const PURPOSE: u32 = 0x4E53_504C;

const SALT: &[u8] = b"nonos shielded pool keys v1";
const SPEND: &[u8] = b"nonos shielded pool spend key v1";
const RECEIVE: &[u8] = b"nonos shielded pool receive key v1";

/// The HKDF pseudorandom key of one account, wiped on drop.
pub(crate) struct Material(Zeroizing<[u8; 32]>);

impl Material {
    /// The key material of account `index` of `seed`.
    pub(crate) fn of(seed: &Seed, index: u32) -> Result<Material, Error> {
        let master = master_from_seed(seed.bytes()).ok_or(Error::Derive)?;
        let purpose = child_hardened(&master, PURPOSE).ok_or(Error::Derive)?;
        let node = child_hardened(&purpose, index).ok_or(Error::Derive)?;
        let mut ikm = Zeroizing::new([0u8; 64]);
        let (key, chain) = ikm.split_at_mut(32);
        key.copy_from_slice(&node.key);
        chain.copy_from_slice(&node.chain);
        let (mut prk, _) = Hkdf::<Sha256>::extract(Some(SALT), ikm.as_slice());
        let mut out = Zeroizing::new([0u8; 32]);
        out.copy_from_slice(prk.as_slice());
        prk.as_mut_slice().zeroize();
        Ok(Material(out))
    }

    fn expand<const N: usize>(&self, info: &[u8]) -> Result<Zeroizing<[u8; N]>, Error> {
        let mut out = Zeroizing::new([0u8; N]);
        let hk = Hkdf::<Sha256>::from_prk(self.0.as_slice()).map_err(|_| Error::Derive)?;
        hk.expand(info, out.as_mut_slice()).map_err(|_| Error::Derive)?;
        Ok(out)
    }

    /// The spend key: four uniform field elements.
    pub(crate) fn spend_key(&self) -> Result<Zeroizing<Limbs>, Error> {
        let bytes = self.expand::<64>(SPEND)?;
        limbs_from_bytes(bytes.as_slice()).map(Zeroizing::new).ok_or(Error::Derive)
    }

    /// The 32-byte X-Wing seed of the receiving key.
    pub(crate) fn receive_seed(&self) -> Result<Zeroizing<[u8; 32]>, Error> {
        self.expand::<32>(RECEIVE)
    }
}
