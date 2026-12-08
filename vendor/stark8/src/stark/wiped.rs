// NONOS Operating System (AGPL-3.0-or-later)

//! A buffer of the prover that holds values of the trace, cleared when it
//! is dropped, on every path out of `prove_with` (a refusal included), with
//! stores the compiler keeps although the memory is freed next.

use super::rows::Lde;
use crate::fp::Fp;
use crate::fp3::Fp3;
use alloc::vec::Vec;
use core::ops::{Deref, DerefMut};

/// What can be cleared in place.
pub trait Scrub {
    fn scrub(&mut self);
}

/// Plain data for which all zero bytes are a value (zero): a byte, `Fp` one
/// u64 below p, `Fp3` three of them.
trait Zeroable: Copy {}
impl Zeroable for u8 {}
impl Zeroable for [u8; 45] {}
impl Zeroable for Fp {}
impl Zeroable for Fp3 {}

fn clear<T: Zeroable>(d: &mut [T]) {
    let (ptr, len) = (d.as_mut_ptr(), d.len());
    // SAFETY: `ptr` is valid for `len` writes of `T` (it comes from the
    // exclusive slice), and all zero bytes are a value of `T` (`Zeroable`).
    unsafe { core::ptr::write_bytes(ptr, 0, len) };
    // The pointer handed to `black_box` may be read after, as far as the
    // compiler knows, so the zeroing above is never removed as dead; it
    // stays one memset rather than a volatile store a word.
    core::hint::black_box(ptr);
}

/// The salt messages, each the seed, the tree and the index.
impl Scrub for Vec<[u8; 45]> {
    fn scrub(&mut self) {
        clear(self);
    }
}

impl Scrub for Vec<Fp3> {
    fn scrub(&mut self) {
        clear(self);
    }
}

impl Scrub for Vec<Vec<Fp>> {
    fn scrub(&mut self) {
        self.iter_mut().for_each(|c| clear(c));
    }
}

impl Scrub for Vec<Vec<Fp3>> {
    fn scrub(&mut self) {
        self.iter_mut().for_each(|c| clear(c));
    }
}

/// The zero-knowledge stream: its seed and last block give every mask.
impl Scrub for super::zk::Rng {
    fn scrub(&mut self) {
        clear(&mut self.seed);
        clear(&mut self.block);
    }
}

/// The salt seed: with it every unopened leaf digest is a hash of known values.
impl Scrub for super::salt::Salts {
    fn scrub(&mut self) {
        clear(&mut self.seed);
    }
}

impl Scrub for Lde {
    fn scrub(&mut self) {
        self.cosets.scrub();
    }
}

/// `T`, cleared on drop.
pub struct Wiped<T: Scrub>(pub T);

impl<T: Scrub> Drop for Wiped<T> {
    fn drop(&mut self) {
        self.0.scrub();
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
    }
}

impl<T: Scrub> Deref for Wiped<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}

impl<T: Scrub> DerefMut for Wiped<T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.0
    }
}

#[cfg(test)]
#[path = "wiped_tests.rs"]
mod tests;
