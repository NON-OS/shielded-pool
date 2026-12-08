// NONOS Operating System (AGPL-3.0-or-later)

//! NPW1: one user transfer as the prover takes it, in bytes. "NPW1", the
//! version (u16, 1) and the tree depth (u16, 26), then little-endian u64
//! words: sk (4); the asset (3); each of 2 inputs: dummy (0 or 1), v, r (3),
//! pos, seed (4), its 26 siblings (4 each); each of 3 outputs: t (4), v; n
//! and its 23 insert siblings (4 each); the 4 queue leaves (4 each); the
//! count of bound words (at most 80, one per public word) and each as
//! (offset, value); fee, tip, amount in, amount out; the note root and the
//! insert root before (4 each); the count of spent nullifiers (at most 1024)
//! and each (4). Every word is below p; nothing follows. `check` says whether
//! it can be proved.

use super::check::wipe;
use super::hash::Digest;
use super::layout::{public, DEPTH, INSERT_DEPTH, QUEUE};
use super::witness::{Input, Output, Witness};
use super::words::Words;
use alloc::vec::Vec;
use stark8::Fp;

pub const MAGIC: &[u8; 4] = b"NPW1";
pub const MAX_BOUND: usize = public::WORDS;
pub const MAX_SPENT: usize = 1024;

/// A transfer to prove: the witness, the roots its paths must rebuild, and
/// the nullifiers the caller knows are spent.
pub struct Transfer {
    pub w: Witness,
    pub root: Digest,
    pub root_old: Digest,
    pub spent: Vec<Digest>,
}

/// A witness of zeros, for `parse_into` to fill.
pub fn blank() -> Witness {
    let input = || Input {
        dummy: false,
        v: 0,
        r: [Fp::ZERO; 3],
        pos: 0,
        siblings: Vec::new(),
        seed: [Fp::ZERO; 4],
    };
    let output = || Output {
        t: [Fp::ZERO; 4],
        v: 0,
    };
    Witness {
        sk: [Fp::ZERO; 4],
        asset: [Fp::ZERO; 3],
        inputs: [input(), input()],
        outputs: [output(), output(), output()],
        n: 0,
        insert_siblings: Vec::new(),
        queue: [[Fp::ZERO; 4]; QUEUE],
        bound: Vec::new(),
        fee: 0,
        tip: 0,
        amount_in: 0,
        amount_out: 0,
    }
}

/// The transfer in `b`, or None if it is not NPW1 at depth 26.
pub fn parse(b: &[u8]) -> Option<Transfer> {
    let mut w = blank();
    let (root, root_old, spent) = parse_into(b, &mut w)?;
    Some(Transfer {
        w,
        root,
        root_old,
        spent,
    })
}

/// Reads `b` into `w` field by field, in place; the roots and the spent
/// list come back. If `b` is not NPW1 at depth 26, `w` is wiped, whatever
/// it had been given before the bytes ran out or went wrong, and None.
pub fn parse_into(b: &[u8], w: &mut Witness) -> Option<(Digest, Digest, Vec<Digest>)> {
    let got = fill(b, w);
    if got.is_none() {
        wipe(w);
    }
    got
}

fn fill(b: &[u8], w: &mut Witness) -> Option<(Digest, Digest, Vec<Digest>)> {
    let (head, rest) = b.strip_prefix(MAGIC)?.split_first_chunk::<4>()?;
    let mut r = Words(rest);
    let ok = head == &[1, 0, DEPTH as u8, 0] && r.read(&mut w.sk) && r.read(&mut w.asset);
    for x in w.inputs.iter_mut().take(ok as usize * 2) {
        x.dummy = [false, true].get(r.u()? as usize).copied()?;
        x.v = r.u()?;
        let ok = r.read(&mut x.r);
        x.pos = r.u().filter(|_| ok)?;
        x.siblings = r.read(&mut x.seed).then(|| r.digests(DEPTH)).flatten()?;
    }
    for o in w.outputs.iter_mut().take(ok as usize * 3) {
        o.v = r.read(&mut o.t).then(|| r.u()).flatten()?;
    }
    w.n = r.u().filter(|_| ok)?;
    w.insert_siblings = r.digests(INSERT_DEPTH)?;
    let q = r.digests(QUEUE)?;
    w.queue = [q[0], q[1], q[2], q[3]];
    let nb = r.u()? as usize;
    w.bound = (0..nb.min(MAX_BOUND + 1))
        .map(|_| Some((r.u()? as usize, r.u()?)))
        .collect::<Option<_>>()?;
    if nb > MAX_BOUND || w.bound.iter().any(|&(i, _)| i >= public::WORDS) {
        return None;
    }
    (w.fee, w.tip, w.amount_in, w.amount_out) = (r.u()?, r.u()?, r.u()?, r.u()?);
    let (mut root, mut root_old) = ([Fp::ZERO; 4], [Fp::ZERO; 4]);
    if !(r.read(&mut root) && r.read(&mut root_old)) {
        return None;
    }
    let ns = r.u()? as usize;
    let spent = r.digests(ns.min(MAX_SPENT + 1))?;
    (ns <= MAX_SPENT && r.0.is_empty()).then_some((root, root_old, spent))
}
