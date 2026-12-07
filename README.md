# NØNOS Shielded Pool

Private balances in ETH and any ERC-20, in one pool on Ethereum. A transfer hides who pays whom
and how much: it spends up to two notes and creates three, and its transparent STARK proof is
verified by the pool in the same transaction. Anyone pays a private address with the pool's
public `pay`, from any wallet, with no proof. A withdrawal is an ERC-4337 operation that pays
its gas from the note. Any public bundler, or the holder's own call to the EntryPoint, submits
it; no party is trusted or required. There is no relayer, operator, admin, pause or upgrade.

## Guarantees

A transfer settles only if its proof verifies against the 80 public words the pool computes
itself: the spent notes are in the tree, each nullifier is new, the values balance in one asset,
and the new tree root is the old one with this transfer's subtree inserted. The proof is a
format 8 STARK over Goldilocks with Keccak commitments, no trusted setup and no pairing, at
100.69 summed bits proved in Lean under the Johnson-radius proximity bound
([formal/soundness/t1.md](formal/soundness/t1.md)). Over every reachable pool state, Lean proves
that money is conserved per asset, no nullifier is spent twice, and paid notes enter the tree once
and in order ([formal/](formal/)). Every parameter is fixed at deployment or in the source, and
every contract the pool calls is pinned by code hash.

## Cost

| Path | Gas | Command |
|---|---|---|
| transfer, whole transaction, with the verifier in this tree | 4,457,346 | `pytest -s contracts/test/test_verifier.py -k real` |
| gasless withdrawal, whole `handleOps` | 4,783,070 | `pytest -s contracts/test/test_account_real.py` |
| the pool's own execution per transfer, verifier excluded | 137,879 | `pytest -s contracts/test/test_gas.py` |
| proving one transfer, 4 threads, median and p99 | 2.73 s, 3.74 s | `cargo run --release --example prove_bench -- 20` |

Transfers are held to 1,000,000 gas; the figures above are at the current proof parameters and
are over it ([docs/gas.md](docs/gas.md)).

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
- [Deployment](docs/deployment.md): local and fork runs, and the deployment plan.
- [Reproducibility](docs/reproducibility.md): pins, hashes, CI.

[SECURITY.md](SECURITY.md) says how to report a vulnerability. The code is under the GNU Affero
General Public License v3.0 or later ([LICENSE](LICENSE)).
