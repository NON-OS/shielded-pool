// NONOS Operating System (AGPL-3.0-or-later)

//! NKA-2026-175 and 176, at the allocator: every block `prove` frees is
//! scanned before it goes back, and none may hold a word of the caller
//! entropy, the zero-knowledge seed, the salt seed, or the zero-knowledge
//! stream (the Keccak output lanes every mask and random row is drawn from).

mod common;

use common::{air, trace, P};
use stark8::keccak::Keccak;
use stark8::stark::prove;
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};
use std::sync::OnceLock;

/// Words that must not be left in freed memory, sorted, each with its kind.
static SECRETS: OnceLock<Vec<(u64, usize)>> = OnceLock::new();
static ON: AtomicBool = AtomicBool::new(false);
static HITS: [AtomicUsize; 4] = [const { AtomicUsize::new(0) }; 4];
const KINDS: [&str; 4] = ["entropy", "zk seed", "salt seed", "zk stream"];

struct Scan;

// SAFETY: every call is passed to `System` unchanged; `dealloc` only reads
// the block it is handed, which is live until `System.dealloc` returns.
unsafe impl GlobalAlloc for Scan {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        // SAFETY: the contract of the caller for `alloc` is passed on as is.
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, l: Layout) {
        if ON.load(SeqCst) {
            if let Some(s) = SECRETS.get() {
                // SAFETY: `ptr` is a live block of `l.size()` bytes until the
                // `System.dealloc` below; reading it allocates nothing.
                let b = unsafe { core::slice::from_raw_parts(ptr, l.size()) };
                for w in b.windows(8) {
                    let v = u64::from_le_bytes(w.try_into().unwrap_or([0; 8]));
                    if let Ok(i) = s.binary_search_by_key(&v, |e| e.0) {
                        HITS[s[i].1].fetch_add(1, SeqCst);
                    }
                }
            }
        }
        // SAFETY: the contract of the caller for `dealloc` is passed on as is.
        unsafe { System.dealloc(ptr, l) }
    }
}

#[global_allocator]
static A: Scan = Scan;

fn keccak(parts: &[&[u8]]) -> [u8; 32] {
    let mut k = Keccak::default();
    parts.iter().for_each(|p| k.update(p));
    k.finalize()
}

fn words(b: &[u8], kind: usize, out: &mut Vec<(u64, usize)>) {
    for w in b.chunks_exact(8) {
        out.push((u64::from_le_bytes(w.try_into().expect("8 bytes")), kind));
    }
}

#[test]
fn prove_frees_no_seed_mask_or_stream_word() {
    let entropy: [u8; 32] = core::array::from_fn(|i| (i as u8).wrapping_mul(97) ^ 0xA5);
    let zk_seed = keccak(&[b"NONOS-STARK8-ZK", &entropy]);
    let salt_seed = keccak(&[b"NONOS-STARK8-SALT", &entropy]);
    // One allocation of the full size: a growing list would free copies of
    // the secrets before the scan starts, and a later block could reuse them.
    let mut s = Vec::with_capacity(12 + 4 * 4096);
    words(&entropy, 0, &mut s);
    words(&zk_seed, 1, &mut s);
    words(&salt_seed, 2, &mut s);
    for i in 0u64..4096 {
        words(&keccak(&[&zk_seed, &i.to_le_bytes()]), 3, &mut s);
    }
    s.sort_unstable();
    SECRETS.set(s).expect("set once");
    let (a, t) = (air(6, true), trace(6, true));
    ON.store(true, SeqCst);
    let proof = prove(&a, &t, &P, &entropy);
    ON.store(false, SeqCst);
    assert!(proof.is_ok());
    let hits: Vec<_> = KINDS
        .iter()
        .zip(&HITS)
        .map(|(k, h)| (*k, h.load(SeqCst)))
        .collect();
    assert!(hits.iter().all(|h| h.1 == 0), "freed words: {hits:?}");
}
