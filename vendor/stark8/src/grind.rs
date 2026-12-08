// NONOS Operating System (AGPL-3.0-or-later)

//! The smallest nonce a grind accepts, searched on every core (feature
//! `std`). Each round gives every thread its own run of nonces and keeps the
//! least hit of the round, so the nonce found is the one the sequential
//! search finds and a proof's bytes do not depend on the core count.
//!
//! `NONOS_PROVER_THREADS` sets the thread count; by default, every core. On
//! wasm32 the rounds run on the pool registered with `par::set_pool`.

extern crate std;

#[cfg(not(target_arch = "wasm32"))]
use alloc::vec::Vec;

/// Nonces a thread tries a round: a few milliseconds of hashing.
const RUN: u64 = 1 << 14;

#[cfg(target_arch = "wasm32")]
pub(crate) fn threads() -> u64 {
    crate::par::threads() as u64
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn threads() -> u64 {
    std::env::var("NONOS_PROVER_THREADS")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .filter(|&n| n > 0)
        .unwrap_or_else(|| std::thread::available_parallelism().map_or(1, |n| n.get() as u64))
}

/// The least n that `first(lo, hi)`, the least hit in `lo..hi`, finds.
pub fn smallest(first: impl Fn(u64, u64) -> Option<u64> + Sync) -> u64 {
    let t = threads();
    let mut base = 0u64;
    loop {
        #[cfg(target_arch = "wasm32")]
        let hit = crate::par::fork(t as usize, |i| first(base + i as u64 * RUN, base + (i as u64 + 1) * RUN))
            .into_iter()
            .flatten()
            .min();
        #[cfg(not(target_arch = "wasm32"))]
        let hit = std::thread::scope(|s| {
            let runs: Vec<_> = (0..t)
                .map(|i| {
                    let first = &first;
                    let lo = base + i * RUN;
                    s.spawn(move || first(lo, lo + RUN))
                })
                .collect();
            runs.into_iter()
                .filter_map(|h| h.join().ok().flatten())
                .min()
        });
        if let Some(n) = hit {
            return n;
        }
        base += t * RUN;
    }
}
