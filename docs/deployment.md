# Deployment

Every script here prints or runs against a local node only, but one: `contracts/deploy/deploy.py`
and `contracts/deploy/first_use.py` send to Ethereum mainnet when the owner passes `--mainnet`
and types the phrase they ask for at a terminal. Without both they serve a local anvil and
refuse every other chain. The procedure of the owner is
[contracts/deploy/MAINNET.md](../contracts/deploy/MAINNET.md).

## The devnet

```
python3 contracts/devnet/run.py
NOX_FORK_RPC=<mainnet rpc> python3 contracts/devnet/run.py
```

One command, from a clean clone with the pinned Vyper, the test tools, cargo and anvil (Foundry
1.10.1). It builds the wallet driver (`core/examples/devnet`), starts anvil on 127.0.0.1 with the
Osaka rules, and sends the 21 transactions of the deployment plan below: the creation code, the
constructor arguments and the order mainnet gets. It checks every deployed code against the plan
and the pinned proof through the deployed verifier, stakes, and then runs, each as a real
transaction with a real proof from the wallet core:

- payments with no proof in ETH, a 6-decimal token, an 18-decimal token, a token whose calls
  return nothing, and by EIP-2612 permit;
- a deposit by proof, an insert under cover notes, private sends in ETH and in a token, submitted
  by a third account for the relay;
- withdrawals through `handleOps` with no relayer, in ETH and in a token, and by `settle`;
- a withdrawal against the oldest root of the ring, 8,191 transfers back, and its refusal one
  root further;
- `stake` and `claim`, and a wallet restored from its phrase;
- every refusal: a forged proof, a changed public word, a spent nullifier, a stale root, a root
  out of the window, the wrong unit, another depositor, a replayed operation, a second stake, and
  a reentrant token and payee.

After every step it checks, to the base unit, that for every asset the pool holds exactly the
notes of the wallets and the credits, and that every wallet rebuilt the root of
the pool. It prints every transaction with its gas and exits nonzero on any surprise. With
`NOX_FORK_RPC` it runs the same again on a local fork of mainnet, read only, against the USDC,
USDT, DAI and WETH of mainnet. After each run it rehearses the deploy package of the owner on a
second node: `deploy.py`, its `--verify`, and `first_use.py`.

## The deploy package

`contracts/deploy` holds what the owner runs ([MAINNET.md](../contracts/deploy/MAINNET.md)):

| File | What it is |
|---|---|
| `hashes.json`, `hashes.py` | the keccak256 and length of the creation code of all 18 contracts; `hashes.py` rebuilds and compares |
| `gas.json` | the gas of each deployment transaction and of `stake()`, measured on anvil (Osaka) on 127.0.0.1 with the EntryPoint code set: 63,118,451 in all |
| `deploy.py` | sends the plan, one transaction at a time, each code compared with the plan after; resumes from its state file; `--verify` checks a finished deployment and sends nothing |
| `first_use.py` | one small deposit and one withdrawal by the owner, with real proofs |
| `live.py` | the guard: a local anvil, or chain id 1 with `--mainnet` and the typed phrase; a keystore signs only with `--mainnet` |

`contracts/test/test_deploy.py` holds the guard to a scripted node that answers as a public chain
does, and the whole path, the `--mainnet` one included, to a local anvil.

## The deployment plan

```
python3 contracts/script/plan.py CONFIG.json > PLAN.json
```

`CONFIG.json` is `{"chain_id": 1, "deployer": "0x...", "nonce": 7}`.
The plan holds 20 unsigned transactions at consecutive nonces: the 16 Yul verifier parts, the
Yul verifier holding their 17 predicted addresses, the thin entry that pins them, the Poseidon2
runtime, and the pool pinning the code hashes of the entry, the Poseidon2 and the EntryPoint. It
predicts every address and every runtime code, dry-runs every transaction on a local EVM, checks
that the planned entry verifies the pinned proof, and compares each deployed code with the plan.
`plan.self_check(plan, code_at)` checks a deployment, contract by contract, against the plan.
After deployment, any account may send the one-time EntryPoint stake of the pool, 1 ETH, by
`stake()`, which the pool can never unlock. The stake is optional: it only raises how many
gasless withdrawals public bundlers keep pending at once. The mainnet pool has none
([mainnet.md](mainnet.md)).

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
