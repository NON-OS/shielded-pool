# NØNOS Shielded Pool

Private balances in ETH and any ERC-20, in one pool on Ethereum. A transfer hides who pays whom
and how much: it spends up to two notes and creates three, and its transparent STARK proof is
verified by the pool in the same transaction. Anyone pays a private address with the public
`pay` of the pool, from any wallet, with no proof. A withdrawal is an ERC-4337 operation that
pays its gas from the note. Any public bundler, or the holder calling the EntryPoint,
submits it; no party is trusted or required. There is no relayer, operator, admin, pause or
upgrade.

## Guarantees

A transfer settles only if its proof verifies against the 80 public words the pool computes
itself: the spent notes are in the tree, each nullifier is new, the values balance in one asset,
and the new tree root is the old one with the subtree of this transfer inserted. The proof is a
format 8 STARK over Goldilocks with Keccak commitments, no trusted setup and no pairing, at rate
2^-7 with 23 queries: 100.24 summed bits, between 2^-100.3 and 2^-100.2, a sum Lean decides; the
bound rests on the Johnson-radius proximity gaps and on Keccak as a random oracle
([formal/soundness/t1.md](formal/soundness/t1.md)). Over
every reachable pool state, Lean proves that money is conserved per asset and no nullifier is
spent twice ([formal/](formal/)); a paid note enters the tree once, when any transfer names its
queue index, so no backlog of other payments delays it ([docs/security.md](docs/security.md)).
Every parameter is fixed at deployment or in the source, and every contract the pool calls is
pinned by code hash.

## Cost

| Path, gas on Osaka (mainnet) | Steady state | First writes | Command |
|---|---|---|---|
| transfer, whole transaction | 2,377,447 | 2,419,547 | `pytest -s contracts/test/test_gas_real.py -k steady` |
| the execution of the pool per transfer, verifier excluded | 157,802 | 199,902 | same |
| gasless withdrawal, whole `handleOps` | | 2,651,038 | `pytest -s contracts/test/test_account_real.py` |
| `pay` in ETH, execution | 67,529 | 101,729 | `pytest -s contracts/test/test_pay.py -k fresh_slot` |
| proving one transfer, 4 threads, median and p99 (4-vCPU Xeon, 2.1 GHz, AVX-512) | 0.53 s, 0.65 s | | `cargo run --release --example prove_bench -- 20` |

The steady state is a transfer on a pool in use: its root ring slot already written and its
payee an existing account; a `pay` in steady state is any after the first of the pool. The
first writes column is the real fixture as it is, each of those written for the first time.
Nearly all of a transfer is the verifier and the calldata of its proof, 52,551 bytes for the
real settlement ([docs/gas.md](docs/gas.md)).

## Build, test, reproduce

```
cargo test --release                                  # the wallet core, core/
cd contracts/test && pip install --require-hashes -r ../src/compiler.lock \
    && pip install -r requirements.txt && pytest -q   # the pool, contracts/
```

The Lean model builds with Lean 4.34 alone ([formal/README.md](formal/README.md)). Pins,
hashes and CI are in [docs/reproducibility.md](docs/reproducibility.md).

## Docs

- [Protocol](docs/protocol.md): notes, commitments, nullifiers, the transfer statement, the 80
  public words.
- [Security](docs/security.md): the threat model, what the proof guarantees, the assumptions,
  the Lean theorems.
- [Contracts](docs/contracts.md): every external function, event and immutable; no privilege;
  ERC-7562.
- [Wallet](docs/wallet.md): keys, note discovery, proving on a laptop.
- [Gas](docs/gas.md): every path measured, with its command.
- [Deployment](docs/deployment.md): the devnet in one command, fork runs, the deployment plan and
  the deploy package.
- [Mainnet](contracts/deploy/MAINNET.md): the procedure of the owner, the committed code hashes,
  the expected gas and the checks after.
- [Reproducibility](docs/reproducibility.md): pins, hashes, CI.

[SECURITY.md](SECURITY.md) says how to report a vulnerability. The code is under the GNU Affero
General Public License v3.0 or later ([LICENSE](LICENSE)).
