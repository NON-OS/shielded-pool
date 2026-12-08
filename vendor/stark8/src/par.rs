// NONOS Operating System (AGPL-3.0-or-later)

//! The prover's data parallelism: `map(n, f)` is `f(0), ..., f(n - 1)` in
//! order. With the `std` feature the indices are cut into one contiguous run
//! a thread (`NONOS_PROVER_THREADS`, by default every core), each run mapped
//! on its own thread and the runs joined in order; without it, one loop.
//! Every caller maps independent work (a coset's evaluations, its leaves), so
//! the result, and the proof's bytes, do not depend on the thread count.
//!
//! wasm32 has no std threads. There, with `std`, the runs go to a pool the
//! embedder registers once with `set_pool` (the Web Workers of a page); with none
//! registered, one loop. The runs and their order are the same.

use alloc::vec::Vec;

/// `f(0), ..., f(n - 1)`, in order.
#[cfg(all(feature = "std", not(target_arch = "wasm32")))]
pub fn map<T: Send>(n: usize, f: impl Fn(usize) -> T + Sync) -> Vec<T> {
    extern crate std;
    let t = (crate::grind::threads() as usize).clamp(1, n.max(1));
    if t == 1 {
        return (0..n).map(f).collect();
    }
    let per = n.div_ceil(t);
    std::thread::scope(|s| {
        let runs: Vec<_> = (0..t)
            .map(|i| {
                let f = &f;
                s.spawn(move || (i * per..((i + 1) * per).min(n)).map(f).collect::<Vec<T>>())
            })
            .collect();
        runs.into_iter()
            .flat_map(|h| h.join().unwrap_or_else(|_| std::panic!("a prover thread panicked")))
            .collect()
    })
}

/// `f(0), ..., f(n - 1)`, in order.
#[cfg(not(feature = "std"))]
pub fn map<T>(n: usize, f: impl Fn(usize) -> T) -> Vec<T> {
    (0..n).map(f).collect()
}

#[cfg(all(feature = "std", target_arch = "wasm32"))]
extern crate std;

/// A pool: `run(t, job)` calls `job(0), ..., job(t - 1)`, each once, on any
/// of its threads, and returns when every call has returned.
#[cfg(all(feature = "std", target_arch = "wasm32"))]
pub type Run = fn(usize, &(dyn Fn(usize) + Sync));

#[cfg(all(feature = "std", target_arch = "wasm32"))]
static POOL: std::sync::OnceLock<(usize, Run)> = std::sync::OnceLock::new();

/// Registers the pool of `threads` threads the prover uses on wasm32; the
/// first registration holds, and false means one was already registered.
#[cfg(all(feature = "std", target_arch = "wasm32"))]
pub fn set_pool(threads: usize, run: Run) -> bool {
    POOL.set((threads.max(1), run)).is_ok()
}

/// The threads of the registered pool, 1 with none.
#[cfg(all(feature = "std", target_arch = "wasm32"))]
pub(crate) fn threads() -> usize {
    POOL.get().map_or(1, |p| p.0)
}

/// `job(0), ..., job(t - 1)` on the registered pool, in order.
#[cfg(all(feature = "std", target_arch = "wasm32"))]
pub(crate) fn fork<T: Send>(t: usize, job: impl Fn(usize) -> T + Sync) -> Vec<T> {
    use std::sync::Mutex;
    let Some(&(_, run)) = POOL.get() else {
        return (0..t).map(job).collect();
    };
    let slots: Vec<Mutex<Option<T>>> = (0..t).map(|_| Mutex::new(None)).collect();
    run(t, &|i| {
        let out = job(i);
        if let Some(slot) = slots.get(i) {
            *slot.lock().unwrap_or_else(|e| e.into_inner()) = Some(out);
        }
    });
    slots
        .into_iter()
        .map(|s| {
            s.into_inner()
                .unwrap_or_else(|e| e.into_inner())
                .unwrap_or_else(|| std::panic!("a prover job did not run"))
        })
        .collect()
}

/// `f(0), ..., f(n - 1)`, in order.
#[cfg(all(feature = "std", target_arch = "wasm32"))]
pub fn map<T: Send>(n: usize, f: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let t = threads().clamp(1, n.max(1));
    if t == 1 {
        return (0..n).map(f).collect();
    }
    let per = n.div_ceil(t);
    fork(t, |i| (i * per..((i + 1) * per).min(n)).map(&f).collect::<Vec<T>>())
        .into_iter()
        .flatten()
        .collect()
}
