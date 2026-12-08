# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""Each top-level call on titanoboa runs as a transaction on Ethereum mainnet
(Osaka) runs, so its gas is the gas of a transaction. anvil_gas.py replays
measured calls as real transactions on anvil and holds the two equal.

- Access (EIP-2929): titanoboa keeps every account and slot a deployment
  touched warm. While a top-level call runs, warmth is read from a set that
  starts with its sender and target alone; py-evm still journals every
  access, so snapshots and reverts are as before. A subcall that reverts
  keeps what it warmed here, which no measured path does.
- Original values (EIP-2200, EIP-3529): the price and refund of SSTORE read
  the value of the slot when the transaction began. titanoboa reads the last
  committed value, which no top-level call commits; here the original is
  the value at the first write of the call.
- Transient storage (EIP-1153) is cleared as a transaction starts.
- MODEXP is priced by EIP-7883 (Osaka): titanoboa runs Prague, EIP-2565.
"""

import boa
import boa.util.abi
import boa.vm.py_evm
import eth.vm.forks.berlin.computation as berlin
from eth.precompiles.modexp import modexp
from eth.vm.state import BaseState

_TX = {"warm": None, "original": None}
_is_addr, _mark_addr = BaseState.is_address_warm, BaseState.mark_address_warm
_is_slot, _mark_slot = BaseState.is_storage_warm, BaseState.mark_storage_warm
_get, _set = BaseState.get_storage, BaseState.set_storage


def _is_address_warm(self, address):
    warm = _TX["warm"]
    if warm is None:
        return _is_addr(self, address)
    return address in warm or address in self.computation_class.get_precompiles()


def _mark_address_warm(self, address):
    if _TX["warm"] is not None:
        _TX["warm"].add(address)
    _mark_addr(self, address)


def _is_storage_warm(self, address, slot):
    warm = _TX["warm"]
    return _is_slot(self, address, slot) if warm is None else (address, slot) in warm


def _mark_storage_warm(self, address, slot):
    if _TX["warm"] is not None:
        _TX["warm"].add((address, slot))
    _mark_slot(self, address, slot)


def _get_storage(self, address, slot, from_journal=True):
    original = _TX["original"]
    if from_journal or original is None:
        return _get(self, address, slot, from_journal)
    if (address, slot) in original:
        return original[address, slot]
    return _get(self, address, slot, True)


def _set_storage(self, address, slot, value):
    original = _TX["original"]
    if original is not None and (address, slot) not in original:
        original[address, slot] = _get(self, address, slot, True)
    _set(self, address, slot, value)


def osaka_modexp_gas(data):
    """EIP-7883: the iteration count of EIP-2565 with 16 a byte of exponent
    past 32, a complexity of 16 up to 32-byte operands and twice the square
    of the words past them, no division, and a floor of 500."""
    b, e, m = berlin.extract_lengths(data)
    head = int.from_bytes(data[96 + b:96 + b + min(e, 32)].ljust(min(e, 32), b"\x00"), "big")
    count = max(max(head.bit_length() - 1, 0) + 16 * max(e - 32, 0), 1)
    words = (max(b, m) + 7) // 8
    return max(500, (16 if max(b, m) <= 32 else 2 * words * words) * count)


BaseState.is_address_warm, BaseState.mark_address_warm = _is_address_warm, _mark_address_warm
BaseState.is_storage_warm, BaseState.mark_storage_warm = _is_storage_warm, _mark_storage_warm
BaseState.get_storage, BaseState.set_storage = _get_storage, _set_storage
boa.vm.py_evm.register_raw_precompile(boa.util.abi.Address("0x" + "00" * 19 + "05"),
                                      modexp(gas_calculator=osaka_modexp_gas), force=True)
_execute = boa.environment.Env.execute_code


def _as_a_transaction(self, to_address=b"\x00" * 20, sender=None, *args, **kwargs):
    who = [boa.util.abi.Address(a).canonical_address for a in (to_address, sender or self.eoa)]
    _TX["warm"], _TX["original"] = set(who), {}
    self.evm.vm.state.clear_transient_storage()
    try:
        return _execute(self, to_address, sender, *args, **kwargs)
    finally:
        _TX["warm"], _TX["original"] = None, None


boa.environment.Env.execute_code = _as_a_transaction
