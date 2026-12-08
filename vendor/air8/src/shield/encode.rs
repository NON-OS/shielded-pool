// NONOS Operating System (AGPL-3.0-or-later)

//! NPW1 written: the bytes `input::parse` reads (the layout is there).

use super::input::{Transfer, MAGIC};
use super::layout::DEPTH;
use alloc::vec::Vec;

/// `t` as NPW1 bytes; `parse` reads them back.
pub fn encode(t: &Transfer) -> Vec<u8> {
    let mut b = Vec::from(&MAGIC[..]);
    b.extend_from_slice(&[1, 0, DEPTH as u8, 0]);
    let mut u = |x: u64| b.extend_from_slice(&x.to_le_bytes());
    let w = &t.w;
    w.sk.iter().chain(&w.asset).for_each(|x| u(x.value()));
    for i in &w.inputs {
        u(i.dummy as u64);
        u(i.v);
        i.r.iter().for_each(|x| u(x.value()));
        u(i.pos);
        i.seed
            .iter()
            .chain(i.siblings.iter().flatten())
            .for_each(|x| u(x.value()));
    }
    for o in &w.outputs {
        o.t.iter().for_each(|x| u(x.value()));
        u(o.v);
    }
    u(w.n);
    w.insert_siblings
        .iter()
        .chain(&w.queue)
        .flatten()
        .for_each(|x| u(x.value()));
    u(w.bound.len() as u64);
    w.bound.iter().for_each(|&(i, v)| (u(i as u64), u(v)).1);
    [w.fee, w.tip, w.amount_in, w.amount_out]
        .into_iter()
        .for_each(&mut u);
    t.root.iter().chain(&t.root_old).for_each(|x| u(x.value()));
    u(t.spent.len() as u64);
    t.spent.iter().flatten().for_each(|x| u(x.value()));
    b
}
