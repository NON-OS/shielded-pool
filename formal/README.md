# formal

Lean 4 (4.34, core only, no Mathlib) proofs about the pool's one path: a transfer whose proof
is verified in the same transaction. No file uses `sorry`, `admit` or an axiom of its own; every
theorem below depends only on `propext` and `Quot.sound` (`#print axioms`).

| File | Main results |
|---|---|
| `ShieldedPool/Queue.lean` | the queue of paid commitments: `push_refines`, `take_refines` |
| `ShieldedPool/Ring.lean` | the queue in a ring of 4,096 slots: `push_refines`, `push_full`, `take_refines` |
| `ShieldedPool/Pool.lean` | the pool: `pay`, `transfer`, and `Reach` |
| `ShieldedPool/PoolRun.lean` | over every reachable state: `queue_in_order`, `no_double_spend`, `money`, `subtrees_in_range`, `at_most_four`, `no_privilege` |
| `ShieldedPool/Contract.lean` | `contracts/src/ShieldedPool.vy` call by call, and `Reach` |
| `ShieldedPool/ContractRun.lean` | over every reachable state of the contract: `money`, `queue_in_order`, `no_double_spend`, `count_in_range`, `same_nullifier_refused`, `take_at_most_four` |
| `soundness/t1.md` | the summed soundness of the transfer proof, 100.24 bits at rate 2^-7 |

## What is proved

Over every state a run of the pool reaches:

* **The queue is inserted once and in order** (`queue_in_order`): the commitments inserted are a
  prefix of the commitments paid, in the order paid. A subtree takes at most four queued
  commitments (`at_most_four`).
* **No nullifier is spent twice** (`no_double_spend`).
* **Money is conserved** (`money`): for every asset, the pool holds exactly the value of the
  notes not spent.
* **The tree never overflows** (`subtrees_in_range`): every 8-leaf subtree index used is below
  `2^29`, the subtrees of a height-32 tree.
* **No privilege** (`no_privilege`): no call takes a caller, and the state holds no owner,
  parameter or pause.

## The contract

`Contract.lean` reads `ShieldedPool.vy` as a state machine over its storage: the queue of
`queue.vy`, a ring of 4,096 slots (`Ring.R`) that holds the queue (`Queue.Q`, a ghost), the nullifiers of `spend.vy`, the count of `ring.vy`, the fees of
`fee.vy`, the credits of `payout.vy`, and the holding of each asset in base units. Each external
call (`pay`, `settle`, `validateUserOp`, `claim`, `send_fees`, `stake`) is one step, each
`assert` one of its conditions. Over every state a run reaches:

* **Money** (`money`): each asset held is `10^9` times the value of the notes not spent in it,
  plus its accrued fees, plus its credits. A transfer moves value in its asset and, for relay
  and tip, in ETH; a deposit pays 0.3% on top, a payout 0.3% out of it, and a refused payout is
  credited.
* **The queue** (`queue_in_order`, `take_at_most_four`): the commitments inserted are a prefix
  of those paid, at most four a settlement. The ring holds the queue in every reachable state
  (`Ring.Rel`), so a push never overwrites a pending commitment and a take reads the queue.
* **Nullifiers** (`no_double_spend`, `same_nullifier_refused`): none is marked twice, and a
  record that names one nullifier twice reverts.
* **The count** (`count_in_range`): `n == count` with `n < 2^29` keeps the count at most `2^29`.

The ring (`Ring.lean`) refines the queue (`Queue.lean`): a push writes slot `tail mod 4096` and
never overwrites a pending commitment, and a push to a full ring is refused.

## What is assumed

* A transfer reaches the pool only with a proof that verifies. The model takes what the proof
  establishes as the transfer's precondition: fresh, distinct nullifiers; inputs that are notes
  of the tree; one asset; and `Σ inputs + deposit = Σ outputs + withdrawal + fee`.
* The tree's hashing is the proved insert of the statement and is not modelled.
* The proof's soundness is `soundness/t1.md`.
* In `Contract.lean`, whether a payout is accepted is the choice of the recipient, an argument of
  `settle`; the commitment `pay` computes is an argument of the call, as `H_CM` is not modelled.

## The theorem graph

`graph.json` lists every declaration of the tree: its name, kind, pretty-printed statement,
file and line, the declarations it uses, its axiom closure and its status (`proved`, `trusted
hole` or `sorry`). `scripts/export_graph.py` writes it by running Lean inside the built tree,
and the formal job regenerates it and fails when the committed file differs. After a build:

```
python3 scripts/export_graph.py --custom --cwd . --run lean --lean-path olean \
  --prefixes ShieldedPool --imports ShieldedPool.PoolRun,ShieldedPool.Ring,ShieldedPool.ContractRun \
  --src formal --out graph.json
```

## Build

```
mkdir -p olean/ShieldedPool
for f in Queue Ring Pool PoolRun Contract ContractRun; do
  LEAN_PATH=olean lean -DautoImplicit=false -o olean/ShieldedPool/$f.olean ShieldedPool/$f.lean
done
```
