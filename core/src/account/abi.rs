// SPDX-License-Identifier: AGPL-3.0-or-later

//! The Solidity ABI encodings of the pool's calls, written out by hand: every
//! argument is a static word, an address, a `bytes` or a `uint256[]`, so a few
//! lines cover them.

use stark8::keccak::keccak256;

use crate::field::Word;
use crate::payment::Pay;

/// A function's selector: the first four bytes of keccak256 of its signature.
pub fn selector(signature: &str) -> [u8; 4] {
    let h = keccak256(signature.as_bytes());
    [h[0], h[1], h[2], h[3]]
}

/// An unsigned integer as a word.
pub(crate) fn uint(x: u128) -> Word {
    let mut out = [0u8; 32];
    out.iter_mut().skip(16).zip(x.to_be_bytes()).for_each(|(d, s)| *d = s);
    out
}

/// An address as a word, left padded.
pub(crate) fn address(a: &[u8; 20]) -> Word {
    let mut out = [0u8; 32];
    out.iter_mut().skip(12).zip(a).for_each(|(d, s)| *d = *s);
    out
}

/// A dynamic `bytes` tail: its length, then its data zero padded to a word.
pub(super) fn tail(b: &[u8]) -> Vec<u8> {
    let mut out = uint(b.len() as u128).to_vec();
    out.extend_from_slice(b);
    out.resize(out.len().next_multiple_of(32), 0);
    out
}

/// A dynamic `uint256[]` tail: its length, then one word per element.
fn array(xs: &[u64]) -> Vec<u8> {
    let mut out = uint(xs.len() as u128).to_vec();
    xs.iter().for_each(|&x| out.extend_from_slice(&uint(u128::from(x))));
    out
}

/// Head words then tails, each `None` head slot the offset of the next tail.
pub(super) fn encode(head: &[Option<Word>], tails: Vec<Vec<u8>>) -> Vec<u8> {
    let mut offset = head.len().saturating_mul(32);
    let mut tails = tails.into_iter();
    let mut out = Vec::new();
    let mut rest = Vec::new();
    for slot in head {
        match slot {
            Some(w) => out.extend_from_slice(w),
            None => {
                let t = tails.next().unwrap_or_default();
                out.extend_from_slice(&uint(offset as u128));
                offset = offset.saturating_add(t.len());
                rest.extend(t);
            }
        }
    }
    out.extend(rest);
    out
}

pub(super) fn call(signature: &str, args: Vec<u8>) -> Vec<u8> {
    let mut out = selector(signature).to_vec();
    out.extend(args);
    out
}

/// `claim(who, asset)`: the one call an ERC-4337 withdrawal makes.
pub fn claim_call(who: &[u8; 20], asset: &[u8; 20]) -> Vec<u8> {
    call("claim(address,address)", encode(&[Some(address(who)), Some(address(asset))], vec![]))
}

/// The offset of the proof in the verifier calldata: the offset word and the
/// 80 public words come first.
pub const VERIFY_OFFSET: usize = 32 * (1 + 80);

/// `verify(proof, words)`, the complete calldata of the verifier call: the
/// selector, the offset 2592, the 80 public words, the proof length and the
/// proof zero padded to 32 bytes. The pool checks that the words are the ones
/// it computes and forwards these bytes to its verifier as they are.
pub fn verify_call(proof: &[u8], words: &[u64]) -> Vec<u8> {
    let mut head = vec![None];
    head.extend(words.iter().map(|&w| Some(uint(u128::from(w)))));
    call("verify(bytes,uint256[80])", encode(&head, vec![tail(proof)]))
}

/// `abi.encode(record, call, idx)`: the signature field of an ERC-4337
/// withdrawal, `call` the verifier calldata of [`verify_call`] and `idx` the
/// queue indices of the pending notes it inserts. Its one layout: the three
/// offsets 96, 1664 and 1696 plus the padded call, then the record, the call
/// and idx, each a length word and its data.
pub fn signature(record: &[u8], call: &[u8], idx: &[u64]) -> Vec<u8> {
    encode(&[None, None, None], vec![tail(record), tail(call), array(idx)])
}

/// `settle(record, call, payee, idx)`: a settlement sent directly, `call` the
/// verifier calldata of [`verify_call`] and `idx` the queue indices of the
/// pending notes it inserts, in the order of its leaves. A deposit is sent by
/// its counterparty, with `pool::gross(amount_in)` as the value for ETH or
/// that much approved for a token.
pub fn settle_call(record: &[u8], call_data: &[u8], payee: &[u8; 20], idx: &[u64]) -> Vec<u8> {
    let head = [None, None, Some(address(payee)), None];
    call(
        "settle(bytes,bytes,address,uint256[])",
        encode(&head, vec![tail(record), tail(call_data), array(idx)]),
    )
}

/// `pay(asset, units, t, payment)`: a public payment to a private address. For
/// ETH the call's value is `pool::gross(units)`; a token is taken by
/// `transferFrom` after an approval.
pub fn pay_call(pay: &Pay) -> Vec<u8> {
    let mut head = vec![Some(address(&pay.asset)), Some(uint(u128::from(pay.units)))];
    head.extend(pay.t.iter().map(|&l| Some(uint(u128::from(l)))));
    head.push(None);
    call("pay(address,uint256,uint256[4],bytes)", encode(&head, vec![tail(&pay.payment)]))
}
