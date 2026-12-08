// SPDX-License-Identifier: AGPL-3.0-or-later

//! Exports for `ci/ct_wasm.py`, which runs the wasm build under wasmtime
//! with fuel metering and branch counters: the host writes an input
//! (`ct_input`) and the entropy the wallet draws (`ct_entropy`), calls a
//! `prepare` export (public setup, not measured), then the measured one.
//! A fresh instance for every input keeps the allocator alike.

mod paths;

use core::alloc::{GlobalAlloc, Layout};

/// A bump allocator over memory the host reserves before it measures, so
/// every export runs the same allocator steps whatever the heap holds.
struct Bump;

static mut NEXT: usize = 0;

// SAFETY: wasm runs one thread; NEXT only grows, and every block handed
// out lies below the memory the host reserved with `ct_reserve`.
unsafe impl GlobalAlloc for Bump {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        // SAFETY: one thread, as above.
        unsafe {
            let at = (NEXT + l.align() - 1) & !(l.align() - 1);
            NEXT = at + l.size();
            at as *mut u8
        }
    }
    unsafe fn dealloc(&self, _: *mut u8, _: Layout) {}
}

#[global_allocator]
static ALLOC: Bump = Bump;

/// Reserves `pages` of 64 KiB for the allocator, past the memory in use.
#[no_mangle]
pub extern "C" fn ct_reserve(pages: usize) -> usize {
    let start = core::arch::wasm32::memory_grow(0, pages);
    // SAFETY: one thread, before any allocation.
    unsafe { NEXT = start * 65536 };
    start
}

static mut INPUT: Vec<u8> = Vec::new();
static mut ENTROPY: Vec<u8> = Vec::new();
static mut DRAWN: usize = 0;

fn buffer(v: *mut Vec<u8>, len: usize) -> *mut u8 {
    // SAFETY: wasm runs one thread, and the host calls the exports one at
    // a time, so no other reference to the buffer is alive here.
    unsafe {
        *v = vec![0; len];
        (*v).as_mut_ptr()
    }
}

/// A buffer of `len` bytes for the host to write the input into.
#[no_mangle]
pub extern "C" fn ct_input(len: usize) -> *mut u8 {
    buffer(core::ptr::addr_of_mut!(INPUT), len)
}

/// A buffer of `len` bytes for the host to write the entropy into.
#[no_mangle]
pub extern "C" fn ct_entropy(len: usize) -> *mut u8 {
    buffer(core::ptr::addr_of_mut!(ENTROPY), len)
}

fn input() -> &'static [u8] {
    // SAFETY: as in `buffer`; the host has finished writing it.
    unsafe { (*core::ptr::addr_of!(INPUT)).as_slice() }
}

/// The next bytes of the host entropy, in order; refused when spent.
fn draw(out: &mut [u8]) -> Result<(), getrandom::Error> {
    // SAFETY: as in `buffer`; the host has finished writing it.
    let (e, at) = unsafe { (&*core::ptr::addr_of!(ENTROPY), &mut *core::ptr::addr_of_mut!(DRAWN)) };
    let end = at.checked_add(out.len()).ok_or(getrandom::Error::UNSUPPORTED)?;
    out.copy_from_slice(e.get(*at..end).ok_or(getrandom::Error::UNSUPPORTED)?);
    *at = end;
    Ok(())
}

getrandom::register_custom_getrandom!(draw);
