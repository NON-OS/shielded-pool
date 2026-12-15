# NØNOS Shielded Pool

Private balances in ETH and any ERC-20, in one pool on Ethereum. A transfer hides who pays whom
and how much: it spends up to two notes and creates three, and its transparent STARK proof is
verified by the pool in the same transaction. Anyone pays a private address with the public
`pay` of the pool, from any wallet, with no proof. A withdrawal is an ERC-4337 operation that
pays its gas from the note. Any bundler, or the holder calling the EntryPoint, submits it; no
party is trusted or required. There is no relayer, operator, admin, pause or
upgrade.

**Live on Ethereum mainnet** since block 26,627,896:
[`0xaFd32F7b0E40844257853473602F8Cb6570E21E2`](https://etherscan.io/address/0xaFd32F7b0E40844257853473602F8Cb6570E21E2),
built from commit `714ac3c`. All 20 contracts, their transactions, and the command that checks
them against this source are in [docs/mainnet.md](docs/mainnet.md).

- [How a note moves](#how-a-note-moves)
- [Contracts](#contracts)
- [A gasless withdrawal](#a-gasless-withdrawal)
- [Trust](#trust)
- [Guarantees](#guarantees)
- [Privacy: what the chain sees](#privacy-what-the-chain-sees)
- [Cost](#cost)
- [Status and open items](#status-and-open-items)
- [Build, test, reproduce](#build-test-reproduce)
- [Docs](#docs)

## How a note moves

A payment enters the pool as a commitment in a queue. It reaches the note tree when any
transfer names its queue index, and from then on it is spent like any other note: privately,
into new notes of the tree, or out of the pool by a withdrawal. A withdrawal is a transfer too;
it settles by `settle`, sent by any account, or through the EntryPoint by `handleOps`, sent by
any bundler or by the holder. What each step puts on chain is in
[Privacy: what the chain sees](#privacy-what-the-chain-sees).

```mermaid
%%{init: {'theme':'neutral'}}%%
flowchart TB
    PAY["pay: from any account, no proof"] --> Q["Pending in the queue"]
    Q -->|"a transfer names its queue index"| T["Note in the tree"]
    T -->|"settle: 2 notes in, 3 out"| T
    T -->|"withdrawal by settle"| OUT["Payout to the counterparty,<br/>or a credit paid by claim"]
    T -->|"withdrawal by handleOps"| OUT
```

The recipient of a `pay` never shows: the owner tag is a compression of the recipient key with
a fresh 192-bit `r`, and only the recipient opens the 1,186-byte X-Wing payment. A nullifier
shows, but not which note it spends among all the notes of its membership root.

## Contracts

`contracts/src/ShieldedPool.vy` and the fourteen Vyper 0.4.3 modules it imports compile to one
contract.
The pool calls three contracts, each fixed at construction and pinned by code hash: the T2 Yul
verifier (through the thin entry, which pins the verifier and its 16 parts), the Yul Poseidon2,
and the ERC-4337 EntryPoint v0.7. Every external entry is open to any account; the one caller
check is `msg.sender == ENTRY_POINT` in `validateUserOp`, which ERC-4337 requires
([docs/contracts.md](docs/contracts.md)).

```mermaid
%%{init: {'theme':'neutral'}}%%
flowchart TB
    A["Any account"] -->|"pay, settle, claim"| P["ShieldedPool<br/>one Vyper contract, 14 modules"]
    EP["EntryPoint v0.7"] -->|"validateUserOp"| P
    P -->|"staticcall verify, 4,000,000 gas"| EN["entry.vy"]
    EN --> V["T2VerifierYul"]
    V -->|"17 static calls"| PARTS["16 Yul parts"]
    P -->|"staticcall commit"| H["Poseidon2"]
```

Every arrow is a call at run time; the entry checks the code hash of the verifier and of each
part once, at construction. There is no owner or admin edge anywhere in this map: no contract has an owner, setter, pause,
upgrade, self-destruct or delegate call (`contracts/test/check_no_privilege.py`,
`contracts/test/test_privilege.py`, `contracts/test/test_trust.py`). The deployment is the 20
contracts of [contracts/deploy/MAINNET.md](contracts/deploy/MAINNET.md),
20 transactions and 63,884,567 gas on mainnet, with no stake ([docs/mainnet.md](docs/mainnet.md)).

## A gasless withdrawal

The proof is the signature. The pool is the ERC-4337 account, so a withdrawal needs no ETH in
any account of the user: the relay, a public word bound in the proof and paid from the ETH note
the transfer spends, covers the maximum cost of the operation. The pool sends the EntryPoint
only the prefund it asks for (`missing`) and credits the rest of the relay to the recipient. No
relayer is trusted: any submitter can send the operation, and none can redirect it, since the
record, the queue indices, the nonce and the call `claim(who, asset)` are each bound in the proof
or checked against it.

```mermaid
%%{init: {'theme':'neutral'}}%%
sequenceDiagram
    autonumber
    participant W as Wallet
    participant S as Bundler or holder
    participant E as EntryPoint
    participant P as Pool
    participant V as Verifier
    participant R as Recipient

    W->>W: prove at T2
    W->>S: user operation<br/>(proof in signature)
    S->>E: handleOps
    E->>P: validateUserOp
    Note over P: caller is the EntryPoint<br/>withdrawal only, tip 0<br/>nonce from nf0, nf1<br/>80 words rebuilt
    P->>V: verify, 4M gas
    V-->>P: true
    Note over P: mark nf0, nf1<br/>push the root<br/>credit the payout
    P->>E: prefund from the relay
    P-->>E: valid
    E->>P: claim(who, asset)
    P->>R: payout
    E->>S: gas refund
```

A proof that does not verify returns SIG_VALIDATION_FAILED (1), pays only `missing` and writes
nothing; the EntryPoint then refuses the operation with AA24
(`contracts/test/test_validation_failure.py`, `formal/ShieldedPool/Validate.lean`:
`refused_writes_nothing`). Validation keeps the ERC-7562 rules, held by an opcode scan of every
contract and a trace of a real withdrawal through the EntryPoint code
(`contracts/test/test_erc7562.py`, `contracts/test/test_erc7562_trace.py`). The wallet core
builds the operation and the JSON-RPC bodies, and holds no default bundler
([docs/wallet.md](docs/wallet.md#gasless-submission)).

## Trust

| Relied on | For | Absent |
|---|---|---|
| Ethereum consensus and the EVM as specified | every rule of the pool | owner or admin |
| Keccak as a random oracle, 280-bit digests and transcript | Fiat-Shamir and the commitments of the proof | upgrade, proxy or pause |
| proximity gaps up to the Johnson radius (BCIKS20) | the 141.4 summed bits | fee or fee receiver |
| Poseidon2 over Goldilocks | the note tree and the commitments | operator or trusted relayer |
| X-Wing and ChaCha20-Poly1305 | the privacy of payments and notes blocks | |
| EntryPoint v0.7, pinned by code hash | the gasless path only | |

Every assumption is stated exactly in [docs/security.md](docs/security.md#assumptions-stated-exactly).
The fee is absent by construction: the pool has no rate, no receiver and no entry that could
start one (`contracts/test/test_no_fee.py`). Every parameter is fixed at deployment or in the
source.

## Guarantees

A transfer settles only if its proof verifies against the 80 public words the pool computes
itself (`contracts/src/statement.vy`). The proof is a format 8 STARK over Goldilocks with Keccak
commitments, no trusted setup and no pairing, at rate 2^-9 with 27 queries and 280-bit digests:
141.4 summed bits, between 2^-141.5 and 2^-141.4, a sum Lean decides; the bound rests on the
Johnson-radius proximity gaps, on Keccak as a random oracle, and on the DEEP argument named as
the first item to audit ([formal/soundness/t2.md](formal/soundness/t2.md)).

| Guarantee | Held by |
|---|---|
| A settled transfer spends notes of the tree, owned by the spender, with values that balance in one asset, and inserts exactly its subtree at the count of the pool | the transfer statement and its proof ([docs/protocol.md](docs/protocol.md#the-statement)); `contracts/test/test_binding.py` on a real proof |
| The proof is sound to 141.4 summed bits | `Shield.T2.t2_summed_bits` ([formal/soundness/t2.md](formal/soundness/t2.md)), conditional on the three items there |
| Money is conserved per asset: the pool holds the notes not spent, plus credits, and nothing else | Lean `money` ([formal/](formal/)); `contracts/test/test_conservation.py` |
| No nullifier is spent twice | Lean `no_double_spend`, `same_nullifier_refused` |
| A paid note enters the tree at most once, and only a paid note enters | Lean `pending_exact`, `inserted_once`, `leaves_paid`; `contracts/test/test_queue.py` |
| No backlog of other payments delays a note: one transfer naming its index inserts it | Lean `liveness`; `contracts/test/test_liveness.py` (4,096 spam payments delay a victim by no transfer) |
| Membership roots are exactly the last 8,192 | Lean `window_exact`, `root_is_history`; `contracts/test/test_ring.py` |
| The pool has no fee, owner, setter, pause or upgrade | `contracts/test/test_no_fee.py`; Lean `no_privilege`; `contracts/test/check_no_privilege.py`, `contracts/test/test_privilege.py` |
| Withdrawals stay possible in the last eighth of the tree | Lean `reserve_refuses_pay`, `reserve_settles_only_exits`; `contracts/test/test_reserve.py` |
| A refused proof in `validateUserOp` writes nothing | Lean `refused_writes_nothing`; `contracts/test/test_validation_failure.py` |
| No withdrawal recipient can make a transfer revert; a refused payout is credited and paid by `claim` | `contracts/test/test_exits.py`, `contracts/test/test_token.py` ([docs/contracts.md](docs/contracts.md#payouts)) |
| The verifier is the pinned build of NON-OS/STARKs `875988c` | `contracts/verifier/entry.vy`, `ci/starks_pin.py`, `python3 contracts/verifier/yul/build.py --check` ([docs/reproducibility.md](docs/reproducibility.md)) |
| A wallet reads the whole history from the logs of the pool | `contracts/test/test_events.py` |

Every Lean theorem above depends only on `propext` and `Quot.sound`.

## Privacy: what the chain sees

A plain transfer on Ethereum names the sender, the recipient and the amount, and links them
for good. A transfer in the pool shows two nullifiers and three commitments: nothing names the
notes it spends, their owner, the recipients or the values.

```mermaid
%%{init: {'theme':'neutral'}}%%
flowchart TB
    subgraph PLAIN["A plain ETH transfer"]
        direction TB
        A1["sender 0xA..."] -->|"1.5 ETH, public"| B1["recipient 0xB..."]
    end
    subgraph POOL["A transfer in the pool"]
        direction TB
        N["2 nullifiers<br/>which notes: hidden"] --> S["one proof<br/>verified on chain"]
        S --> C["3 commitments<br/>owners and values: hidden"]
    end
```

From [docs/protocol.md](docs/protocol.md#what-an-observer-learns) and
[docs/security.md](docs/security.md#privacy-stated-exactly).

| Action | Public | Hidden |
|---|---|---|
| `pay` | the paying account, the amount, the asset, the commitment, its queue index, the sealed 1,186-byte payment | the recipient |
| insert (a transfer naming queue indices) | which indices it inserts, in which order, so the link from each pay to the transfer that inserts it | whose note each one is: any transfer may name any pending index |
| spend | one nullifier for each input | which note it spends, among all notes of its membership root |
| spend against its own root R' (root index `n + 1`) | that the spender owns one of the notes the transfer inserts, among at most four | which of the four; the wallet never does it by default (`Speed::Fast` only) |
| every transfer | its public words: roots, nullifiers, output commitments, the asset, the relay and tip and their payee, a deposit or withdrawal and its counterparty | the spender, the values of its notes, its recipients |
| submission through the public ERC-4337 mempool | the pool as the sender | any account of the user; the network address of the user is hidden only as far as the connection hides it |

## Cost

| Path, gas on Osaka (mainnet) | Steady state | First writes | Command |
|---|---|---|---|
| transfer, whole transaction | 3,512,711 | 3,529,811 | `pytest -s contracts/test/test_gas_real.py -k steady` |
| the execution of the pool per transfer, verifier excluded | 171,622 | 188,722 | same |
| gasless withdrawal, whole `handleOps` | | 3,826,636 | `pytest -s contracts/test/test_account_real.py` |
| `pay` in ETH, execution | 62,182 | 79,282 | `pytest -s contracts/test/test_pay.py -k fresh_slot` |
| proving one T2 transfer and verifying it, 4 threads, median and p99 (4-vCPU Xeon, 2.3 GHz, AVX-512; peak RSS 848 MiB) | 1.78 s, 2.23 s | | `cargo run --release --example prove_bench -- 20` |

Where the gas of a transfer in steady state goes, from [docs/gas.md](docs/gas.md) and
`test_verifier.py`: the verifier call (2,192,053), the rest of the execution (2,351,831 less the
verifier call), and the calldata of the proof with the base of the transaction (3,512,711 less
the execution, at the standard calldata price: the EIP-7623 floor does not bind, since the
execution is above it).

```mermaid
%%{init: {'theme':'neutral', 'themeVariables': {'pie1': '#333333', 'pie2': '#777777', 'pie3': '#aaaaaa', 'pieSectionTextColor': '#ffffff', 'pieStrokeColor': '#ffffff'}}}%%
pie showData
    title A transfer in steady state, 3,512,711 gas
    "verifier call" : 2192053
    "pool execution" : 159778
    "calldata and transaction base" : 1160880
```

The steady state is a transfer on a pool in use: its root ring slot already written (the
payee sends the transfer, so it is always an existing account); a `pay` in steady state is any after the first of the pool. The
first writes column is the real fixture as it is, each of those written for the first time.
Nearly all of a transfer is the verifier and the calldata of its proof, 69,556 bytes for the
real settlement (74,052 bytes of calldata). Every path, its parts and the cost model are in
[docs/gas.md](docs/gas.md); `contracts/test/anvil_gas.py` holds the whole-transaction figures to
the gas anvil charges.

## Status and open items

- **Take it if you can.** [CHALLENGE.md](CHALLENGE.md): Season 1, five notes of 6,700,000 NOX
  in all, each kept by whoever can spend it, to block 26,847,597.
- **No external audit firm yet.** An adversarial review of the pool, the proof system and the
  wallet found no way to steal, mint or freeze funds. Its 23 findings, each with its status and
  the test that holds it, are in [docs/review.md](docs/review.md); fixed findings are also in
  [SECURITY.md](SECURITY.md).
- **One note spent twice is refused by the pool.** The T2 verifier on mainnet, generated at
  NON-OS/STARKs `875988c`, accepts a valid proof whose two nullifiers are equal: that check is
  on the public words, not a constraint. `open()` refuses it (`contracts/src/transfer.vy`,
  `"spent"`), on both `settle` and `validateUserOp`, and the pool cannot be changed. Any other
  caller of the deployed verifier must make the same check; the verifier generated in
  NON-OS/STARKs makes it from 2026-12-14.
- **Soundness rests on two published inputs.** BCIKS20 Theorem 1.6 at the Johnson radius, as
  stated, and Keccak as a random oracle: 141.4 bits over the protocol rounds, 139.5 with the
  280-bit hash, both in Lean ([formal/soundness/t2.md](formal/soundness/t2.md)). Assumption D is
  not used. Notes, nullifiers and the tree are Poseidon2 digests of about 256 bits, so about 128
  bits of collision resistance: the floor of the whole system.
- **One transfer per pool state.** A proof inserts at the index the pool holds, so a transfer
  that lands first makes every pending proof stale (`"stale"`); the wallet proves again. An
  empty transfer costs only gas, so anyone can delay others for about 8 ETH a day at 0.33 gwei.
  Nothing is lost: the nullifiers stay unspent. A withdrawal that names a queue slot can also be
  taken first; it fails the same way.
- **Fixed verifier gas.** The pool hands the verifier exactly 4,000,000 gas; 300 honest proofs
  used at most 2,228,333 locally and 2,223,226 through the mainnet verifier, 1.80 times below.
  A future fork that raised the price of this mix of arithmetic, KECCAK256, memory and MODEXP by
  80% would stop every withdrawal; each upcoming fork should be measured against that margin.
- **A token issuer can freeze its token.** Circle can blacklist any address, the pool included;
  every USDC note would then be unspendable. ETH and NOX have no such switch. On 2026-12-14 the
  pool is not blacklisted and holds no USDC.
- **Public bundlers.** No public bundler is yet confirmed to accept the T2 gasless withdrawal.
  `contracts/script/bundler_check.py` submits the real withdrawal to alto or rundler on a local
  fork ([docs/deployment.md](docs/deployment.md#a-public-bundler-locally)); until one does,
  the holder can call `handleOps` itself or withdraw by `settle`.
- **The first mainnet cycle is linkable.** Its three accounts were funded from the deployer and
  both withdrawals used `settle`, so that run shows the mechanics, not the privacy: fund a
  withdrawal account from a source unlinked to the deposit.

## Build, test, reproduce

```
cargo test --release                                  # the wallet core, core/
cd contracts/test && pip install --require-hashes -r ../src/compiler.lock \
    && pip install -r requirements.txt && pytest -q   # the pool, contracts/
```

The Lean model builds with Lean 4.34 alone ([formal/README.md](formal/README.md)). Pins,
hashes and CI are in [docs/reproducibility.md](docs/reproducibility.md).

## Docs

[docs/README.md](docs/README.md) maps every document. In short:

- [Protocol](docs/protocol.md): notes, commitments, nullifiers, the queue, the transfer
  statement, the 80 public words.
- [Security](docs/security.md): the threat model, what the proof guarantees, the assumptions,
  the Lean theorems, timing on secret values.
- [Contracts](docs/contracts.md): every external function, event and immutable; no privilege;
  ERC-4337 and ERC-7562.
- [Wallet](docs/wallet.md): keys, note discovery, proving, gasless submission.
- [Gas](docs/gas.md): every path measured, with its command.
- [Deployment](docs/deployment.md): the devnet in one command, fork runs, the deployment plan and
  the deploy package.
- [On mainnet](docs/mainnet.md): the deployed pool, its 20 addresses and transactions, and the
  command that checks them.
- [Mainnet procedure](contracts/deploy/MAINNET.md): the deployment procedure, the committed code hashes,
  the expected gas and the checks after.
- [Reproducibility](docs/reproducibility.md): pins, hashes, CI.
- [Specification](spec/README.md) and [formal](formal/README.md): the pinned statement and
  parameters, and the Lean model.

[SECURITY.md](SECURITY.md) says how to report a vulnerability. The code is under the GNU Affero
General Public License v3.0 or later ([LICENSE](LICENSE)).
