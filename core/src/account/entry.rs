// SPDX-License-Identifier: AGPL-3.0-or-later

//! The call that hands a withdrawal to the EntryPoint. Any account may send
//! it: the EntryPoint pays that account, the beneficiary, for the gas out of
//! the relay of the note, so a wallet withdraws with no bundler and no
//! relayer by sending `handleOps` itself.

use super::abi::{address, call, encode, tail, uint};
use super::op::UserOperation;

/// One PackedUserOperation as a dynamic tuple: nine head words, `initCode`
/// and `paymasterAndData` empty, then the four byte strings.
fn packed(op: &UserOperation) -> Vec<u8> {
    let head = [
        Some(address(&op.sender)),
        Some(op.nonce),
        None,
        None,
        Some(op.account_gas_limits()),
        Some(uint(u128::from(op.gas.pre_verification))),
        Some(op.gas_fees()),
        None,
        None,
    ];
    encode(&head, vec![tail(&[]), tail(&op.call_data), tail(&[]), tail(&op.signature)])
}

/// `handleOps([op], beneficiary)` of EntryPoint v0.7: the one operation, and
/// the account the EntryPoint pays for the gas.
pub fn handle_ops_call(op: &UserOperation, beneficiary: &[u8; 20]) -> Vec<u8> {
    // An array of one dynamic tuple: its length, the offset of the tuple
    // after the one offset word, the tuple.
    let mut ops = uint(1).to_vec();
    ops.extend_from_slice(&uint(32));
    ops.extend(packed(op));
    call(
        "handleOps((address,uint256,bytes,bytes,bytes32,uint256,bytes32,bytes,bytes)[],address)",
        encode(&[None, Some(address(beneficiary))], vec![ops]),
    )
}
