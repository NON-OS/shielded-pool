"""A gasless withdrawal copied out of the mempool into settle, with the real
T2 proof and the real Yul verifier: the copy names as payee the gas word of
the operation, an address no one holds, so settle refuses it ("payee") and
the operation of the user still settles."""
import boa
import kit as K
import ref_record as sr
from test_account import handle, op_payee, operation
from test_account_real import REAL, REAL_VGL, REAL_CGL, REAL_PVG, REAL_FEE
from test_verifier import load_fixture, place, record, verifier


def test_a_copied_operation_is_refused_and_the_user_still_settles():
    fx, proof = load_fixture(REAL)
    saved = boa.env.evm.patch.chain_id
    with boa.env.anchor():
        boa.env.evm.patch.chain_id = fx["chain_id"]
        try:
            pool, _ = K.deploy(verifier=verifier(), override_address="0x" + fx["pool"])
            place(pool, fx)
            boa.env.set_balance(pool.address, 10**18)
            raw, w = record(fx), fx["words"]
            to = "0x" + sr.decode(raw)["counterparty"].hex()
            word = op_payee(REAL_VGL, REAL_CGL, REAL_PVG, REAL_FEE)
            op = operation(pool.address, raw, K.call(proof, w), [],
                           vgl=REAL_VGL, cgl=REAL_CGL, pvg=REAL_PVG, fee=REAL_FEE)
            thief = boa.env.generate_address("thief")
            boa.env.set_balance(thief, 10**18)
            with boa.reverts("payee"):
                pool.settle(raw, K.call(proof, w), word, [], sender=thief)
            assert boa.env.get_balance(word) == 0
            K.new_tx()
            assert not handle([op]).is_error
            assert boa.env.get_balance(word) == 0
            assert boa.env.get_balance(to) >= K.base(w[47])
            assert pool.spent(sr.decode(raw)["nf0"])
        finally:
            boa.env.evm.patch.chain_id = saved
