# Deploying the pool to Ethereum mainnet

This is the procedure of the owner. Nothing in this repository sends to a public chain by
itself: `deploy.py` and `first_use.py` serve a local anvil, and Ethereum mainnet only with
`--mainnet` and a phrase typed at a terminal. Every other chain is refused.

The deployment is final. The pool has no owner, admin, pause, upgrade or proxy, and no call
changes the verifier. It takes no fee and names no receiver. A mistake is not fixed; it is deployed again
at another address. Rehearse first.

## What is deployed

20 contracts, from one account at 20 consecutive nonces, then one optional call:

| # | Contract | What it is |
|---|---|---|
| 1 to 16 | `T2Merkle` ... `T2Last2` | the 16 parts of the T2 Yul verifier (solc 0.8.28) |
| 17 | `T2VerifierYul` | the verifier, holding the 17 part addresses (`T2Deep` fills two) |
| 18 | `entry` | the thin entry (Vyper 0.4.3); refuses to deploy unless every part holds its exact code |
| 19 | `Poseidon2` | the hash of the note tree, a fixed runtime |
| 20 | `ShieldedPool` | the pool (Vyper 0.4.3); pins the code hash of the entry, the Poseidon2 and the EntryPoint v0.7 |
| 21 | `stake()` on the pool, optional | 1 ETH, staked for the pool at the EntryPoint; no call of the pool unlocks it |

Every address is `keccak(rlp(deployer, nonce))`, so the deployer and its first nonce fix all
20 addresses before anything is sent, and the script prints them.

## Decide before starting

- **The deployer.** An account used for this deployment, with no pending transaction and no
  code: an account with an EIP-7702 delegation can have its nonce moved by anyone, who then
  takes a planned address, so `deploy.py` refuses it. It holds no power after: the pool does
  not know it.
- **The stake.** `stake()` locks 1 ETH for the pool at the EntryPoint for good. The pool works
  the same without it. It only matters to public bundlers, whose mempool rules (ERC-7562) let
  an unstaked sender keep fewer operations pending at once; every gasless withdrawal has the
  pool as its sender. Any account can send it later. `--no-stake` leaves it out of the run and
  out of `--verify`. The mainnet deployment of [docs/mainnet.md](../../docs/mainnet.md) has none.
- **The fee cap**, `--max-fee-gwei`: the most a unit of gas may cost. The deployment is
  63,884,555 gas without the stake and 63,942,611 with it (below), so a cap of 1 gwei bounds
  the gas at 0.0638 ETH and a cap of 0.2 gwei at 0.0128 ETH. What is paid is the base fee of each block and the priority fee, never more
  than the cap. The priority fee is the one the node suggests unless `--priority-gwei` names
  it; the script prints the base fee, the priority fee and the cost at that price before the
  phrase is asked for. A cap under the base fee leaves a transaction pending; see "If it
  stops". On 2026-12-11 the base fee of mainnet was 0.077 gwei (block 26,606,457).
- **The node.** Use a node that is trusted to answer truthfully, and run `--verify` against a
  second one after. A node that lies cannot change what is deployed, since the creation code is
  inside each signed transaction, but it can misreport a check.
- **The keystore.** An encrypted keystore file of the deployer (Web3 Secret Storage, as
  `cast wallet import` and `cast wallet new` write it). The script asks for its password at the
  terminal, keeps the key in memory for the run, and writes it nowhere. Any other signer works
  too: see "Another signer".

The deployer needs the gas at the fee cap with a tenth to spare, and 1 ETH more if it sends the
stake.

## 1. Reproduce the code

From a clean clone at the commit to deploy:

```
python3 -m venv .venv && . .venv/bin/activate
pip install --require-hashes -r contracts/src/compiler.lock
pip install -r contracts/test/requirements.txt
python3 contracts/verifier/yul/build.py --check
python3 contracts/deploy/hashes.py
```

`build.py --check` rebuilds the Yul verifier from its source with the pinned solc and compares
it byte for byte. `hashes.py` builds the creation code of all 20 contracts and compares each
keccak256 with `hashes.json`; it must print `0 differences`. `deploy.py` runs both again and
refuses to go on otherwise.

Then the suite and the devnet, which sends this exact deployment to a local node and a local
fork of mainnet and runs every flow and refusal on it:

```
cd contracts/test && python3 ../../ci/pytest_files.py --cap-mib 2048 && cd ../..
NOX_FORK_RPC=<mainnet rpc> python3 contracts/devnet/run.py
```

## 2. Rehearse on a fork

Start a fork of mainnet on the local machine. It reads mainnet and sends nothing to it.

```
anvil --fork-url <mainnet rpc> --hardfork osaka
```

In another terminal, with the real address of the deployer, and no key:

```
python3 contracts/deploy/deploy.py --rpc http://127.0.0.1:8545 \
    --deployer <deployer address> --state rehearsal.json
python3 contracts/deploy/deploy.py --rpc http://127.0.0.1:8545 --state rehearsal.json --verify
python3 contracts/deploy/first_use.py --rpc http://127.0.0.1:8545 --state rehearsal.json \
    --as <deployer address>
```

The fork signs for the address of the deployer, so the rehearsal deploys from the real nonce
to the addresses mainnet will give, against the real EntryPoint. The pool address it prints is
the mainnet address, as long as the deployer sends nothing else in between. If the deployer
holds too little on mainnet, the rehearsal says so; `cast rpc anvil_setBalance <address>
0x56BC75E2D63100000` funds it on the fork only.

Delete `rehearsal.json` after. Never reuse a rehearsal state file for mainnet.

## 3. Deploy

```
python3 contracts/deploy/deploy.py --rpc <mainnet rpc> --mainnet \
    --keystore <keystore file> \
    --max-fee-gwei <cap> --state deployment.json [--no-stake]
```

The script, in order:

1. refuses any chain but chain id 1;
2. rebuilds the verifier and compares all 20 creation codes with `hashes.json`;
3. asks for the keystore password;
4. plans the 20 deployments, dry-runs them on a local EVM, and compares the creation code in
   each planned transaction with `hashes.json`;
5. checks the EntryPoint v0.7 on the chain against its pinned code hash;
6. prints the chain, the deployer, its nonce and balance, each contract
   with its address and expected gas, the total, and the pool address;
7. asks for the phrase `deploy <pool address>`, typed at the terminal. Anything else stops
   the run with nothing sent;
8. sends the 20 deployments one at a time. Before each it asks the node for a gas estimate
   and stops if it is more than 5% from the measured figure. After each it compares the code
   at the planned address with the plan, byte for byte, and writes `deployment.json`;
9. unless `--no-stake`, sends `stake()` with 1 ETH, only while the stake is below 1 ETH: any
   account may add to it, and a re-run never sends it twice;
10. checks the finished deployment (below) and prints `DEPLOYED AND CHECKED` with the pool
    address.

Compare the pool address at step 6 with the one the rehearsal printed before typing the phrase.

### Expected gas

Measured by `deploy.py --write-gas` on anvil 1.10.1 with `--hardfork osaka`, a fresh chain on
127.0.0.1 with the code of the EntryPoint v0.7 set at its address (deployment reads no other
state); the figures are in `gas.json`. Mainnet runs the Osaka rules
(`eth_config` of a mainnet node on 2026-12-11: the fork of 2026-01-07, no next fork scheduled).

| Transaction | Gas | Transaction | Gas |
|---|---|---|---|
| `T2Merkle` | 4,397,054 | `T2Inverses1` | 4,488,287 |
| `T2Deep` | 4,535,461 | `T2Inverses2` | 3,761,960 |
| `T2Fri` | 1,869,787 | `T2Rest` | 3,637,367 |
| `T2Periodic` | 5,282,663 | `T2Last1` | 909,695 |
| `T2Lane0` | 3,152,182 | `T2Last2` | 928,722 |
| `T2Lane1` | 3,163,630 | `T2VerifierYul` | 1,805,558 |
| `T2Transitions` | 2,662,035 | `entry` | 416,308 |
| `T2Rules1` | 4,334,266 | `Poseidon2` | 2,225,686 |
| `T2Rules2` | 4,354,997 | `ShieldedPool` | 3,905,166 |
| `T2Rules3` | 3,578,199 | `stake()` | 58,056 |
| `T2Rules4` | 4,475,532 | **total, 21 transactions** | **63,942,611** |

The mainnet deployment from `714ac3c` (blocks 26,627,829 to 26,627,896) used 63,884,567 gas
without the stake, 12 more than this table for `ShieldedPool` from the zero bytes of the
mainnet addresses; docs/mainnet.md lists each transaction.

The first mainnet deployment (blocks 26,623,074 to 26,623,094) ran the code before the DEEP
coefficients were drawn apart for gz and the gas fields bound to a withdrawal; its gas was that of
its own `gas.json`, 12 less for `T2VerifierYul` and `entry` from the zero bytes of the mainnet
addresses.

The largest transaction is 5,282,663 gas, under the cap of 16,777,216 a transaction
(EIP-7825). The gas of a deployment depends on the deployer only through the zero bytes of the
addresses in the constructor arguments, a few thousand gas at most. If a later fork of
Ethereum reprices deployment, the estimate of the node leaves the 5% band and the script stops
before sending; read the change, then go on with `--accept-gas`.

## 4. Check the deployment

```
python3 contracts/deploy/deploy.py --rpc <a second mainnet rpc> --state deployment.json --verify [--no-stake]
```

`--verify` sends nothing and needs no key. It rebuilds the code from this tree, plans the
deployment again from the deployer and the first nonce in `deployment.json`,
and checks, on the chain:

- `self_check`: each of the 20 addresses holds exactly the planned runtime code, immutables
  included, and its code hash;
- the pool reports the planned `VERIFIER`, `POSEIDON` and `ENTRY_POINT`, and a count of 0;
- the deployed verifier accepts the pinned proof (70,536 bytes, T2) and refuses it under one
  changed public word;
- without `--no-stake`, the pool is staked with at least 1 ETH at the EntryPoint, with no
  withdrawal scheduled.

Run it once right after the deployment, and again after the deployment block is finalized
(two epochs, about 13 minutes), before the address is announced.

## 5. First use

One small deposit and one withdrawal, by the owner, with real proofs:

```
python3 contracts/deploy/first_use.py --rpc <mainnet rpc> --mainnet \
    --keystore <keystore file> --max-fee-gwei <cap> --state deployment.json
```

It builds the wallet core (`cargo`), makes a fresh wallet, prints what it will deposit, asks
for the phrase `use <pool address>`, and sends three transactions from the account:

| Transaction | Gas, measured in the rehearsal | What is checked after |
|---|---|---|
| `pay`: a deposit of ETH to the wallet, no proof | 120,898 | the pool queued the commitment the wallet computed |
| `settle`: the payment moves from the queue into the tree | 3,545,235 | the count moved by one |
| `handleOps`: the withdrawal, sent to the EntryPoint by the account itself | 3,760,411 | the recipient received the whole amount and the unused relay, to the wei; the wallet holds nothing; its root is the root of the pool |

The deposit is the withdrawal (`--units`, default 1,000,000 units, 0.001 ETH) and the relay:
the most the withdrawal operation can cost, 7,800,000 gas at the fee cap. At a cap of 0.2 gwei
the relay is 0.00156 ETH. The EntryPoint takes that prefund from the note, pays the account
that sent `handleOps` for the gas, and keeps the rest as the deposit of the pool, where it
lowers the prefund of later withdrawals: it does not come back to the owner. For this command,
choose a cap near twice the base fee, not a generous one. The secret of the wallet is kept in
`deployment.json.first_use_wallet` until the run is finished; if the run stops, the same
command finishes it.

### First use with a token

The same command with `--asset NOX` (or the 0x address of another token) and `--units` in units
of the pool for that token: for NOX one unit is 10^9 base units, 0.000000001 NOX, so
`--units 1000000000` is 1 NOX. It reads the unit from `unit_of(token)`, or from the decimals of
the token before the pool first holds it, checks that the account holds the amount, and sends
four transactions:

| Transaction | Gas, measured on a local fork of mainnet | What is checked after |
|---|---|---|
| `approve`: the pool may take exactly the amount | 51,068 | the allowance is the amount |
| `pay`: the deposit, no proof, no wei | 199,220, the first NOX deposit of the pool, which stores its unit and what it owes in NOX | the pool queued the commitment the wallet computed, and its balance of the token grew by exactly the amount |
| `settle`: the payment moves from the queue into the tree | 3,535,989 | the count moved by one |
| `settle`: the withdrawal, sent by the account itself | 3,560,360 | the recipient received the whole amount, to the base unit; the wallet holds nothing; its root is the root of the pool |

The relay of an operation is always ETH, which a note of a token cannot pay, so a token
withdrawal here is a `settle` the account sends and pays the gas of, with no relay. A token
that delivers less than it was sent is refused by the pool (`received` in `intake.vy`); NOX
taxes only transfers to or from a pair, and the pool is not one.

### A private payment

With `--send UNITS` the first use also pays privately: after the insert, the first wallet pays
UNITS to a second fresh wallet inside the pool, with its change back to itself; the second
wallet withdraws what it received to `--send-to` (default the account) and the first withdraws
its change to `--to`. Every transaction comes from the account, and every withdrawal is a
`settle`. For NOX, `--units 1000000000 --send 400000000` pays 0.4 NOX of 1 NOX privately:

| Transaction | Gas, measured on a local fork of mainnet | What is checked after |
|---|---|---|
| `approve`, `pay`, `settle` (insert) | 51,068; 177,594; 3,555,404 | as above |
| `settle`: the private payment | 3,533,115 | the pool emitted one `Transfer` log, and its record moves nothing in or out and names no counterparty |
| `settle`: the second wallet withdraws 0.4 NOX | 3,585,568 | the recipient received it to the base unit |
| `settle`: the first wallet withdraws its 0.6 NOX change | 3,574,680 | the recipient received it to the base unit; both wallets hold nothing |

What an outsider sees of the private payment is one `Transfer(index, record, idx)` log: two
nullifiers, three commitments and the sealed notes, the asset, an amount in and an amount out of
zero and no counterparty. Who paid whom and how much is not on chain. The asset is, and so is
the account that sent the transaction. A payment hides among the other users of the pool: while
one account is the only user, its deposit and its withdrawals are easy to link, however private
the payment between them.

`--log-blocks N` reads the logs of the pool in pages of at most N blocks, for a node that caps
`eth_getLogs` (one that allows 10 blocks needs `--log-blocks 10`). The figures above are from `first_use.py` (ETH, the default),
`first_use.py --asset NOX --units 1000000000 --log-blocks 10` and the same with
`--send 400000000`, run one after the other against one anvil fork of mainnet taken at block
26,627,555 (blocks 26,627,577 to 26,627,590), on a 4-core x86_64 host. The gas of a `settle` moves by a few thousand from run to run, with the
length of its proof.

## If it stops

`deploy.py` exits nonzero with `STOPPED:` and the reason. Nothing is lost: run the same command
with the same `--state` file. It reads the chain, checks and skips what is deployed, waits for
what is pending, and goes on.

- **A transaction stays pending** (the fee cap is under the base fee): run again with a
  higher `--max-fee-gwei` and `--replace`. The node accepts a replacement only at caps at
  least a tenth higher.
- **A deployment transaction reverts or the code differs from the plan**: stop. Do not send
  the rest by hand. The pool of this plan can no longer exist at its address; start again
  from the current nonce with a new state file. Nothing deployed so far holds any value.
- **The deployer sent another transaction in between**: its nonce no longer matches the
  plan; the script says so. Start again with a new state file.
- **The estimate is outside the 5% band**: see "Expected gas".

## Another signer

`contracts/script/plan.py CONFIG.json` prints the same 20 unsigned transactions for any
signer, a hardware wallet included. The signer must have no code (no EIP-7702 delegation).
Send them in order from the planned nonces, then, if wanted, `stake()`.
To check the result, write the state file by hand and run `--verify`:

```
{"chain_id": 1, "deployer": "0x...", "nonce": <first nonce>,
 "sent": {"ShieldedPool": {"block": <its block>}}}
```

## After

Publish the pool address, the commit, `deployment.json` and `hashes.json`. With them anyone
repeats section 1 and section 4 and holds the same result with no trust in the deployer: the
deployed code is the code this repository builds, and the pool pins everything it calls.
