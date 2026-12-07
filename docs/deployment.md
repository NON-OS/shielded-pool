# Deployment

Every script here prints or runs against a local node only; none signs or sends to a public
network.

## The deployment plan

```
python3 contracts/script/plan.py CONFIG.json > PLAN.json
```

`CONFIG.json` is `{"chain_id": 1, "deployer": "0x...", "nonce": 7, "fee_receiver": "0x..."}`.
The plan holds 18 unsigned transactions at consecutive nonces: the 14 Yul verifier parts, the
Yul verifier holding their predicted addresses, the thin entry that pins them, the Poseidon2
runtime, and the pool pinning the code hashes of the entry, the Poseidon2 and the EntryPoint. It
predicts every address and every runtime code, dry-runs every transaction on a local EVM, checks
that the planned entry verifies the pinned proof, and compares each deployed code with the plan.
`plan.self_check(plan, code_at)` checks a deployment, contract by contract, against the plan.
After deployment, any account sends the one-time EntryPoint stake of the pool, 1 ETH, by
`stake()`, which the pool can never unlock.

## A fork of mainnet

```
NOX_FORK_RPC=<mainnet rpc> pytest -q contracts/test/test_fork.py contracts/test/test_live_nox.py
```

Both run against a local anvil forking mainnet: deposits, payments, transfers and withdrawals,
and a deposit of the live NOX token with an EIP-2612 permit. Without anvil or the variable they
are skipped.

## A public bundler, locally

```
NOX_FORK_RPC=<mainnet rpc> python3 contracts/script/bundler_check.py alto|rundler <binary>
NOX_GETH=<geth> python3 contracts/script/bundler_check.py alto|rundler <binary>
```

It places the EntryPoint, the verifier, the Poseidon2 and the pool on a local anvil fork or a
geth development node, starts the bundler against it, submits the real withdrawal
(`contracts/test/vectors/withdraw`) through the RPC of the bundler itself, and reads its
inclusion from the node.
