# formal

Lean 4 (4.34, core only, no Mathlib) proofs about the pool's one path: a transfer whose proof
is verified in the same transaction. No file uses `sorry`, `admit` or an axiom of its own; every
theorem below depends only on `propext` and `Quot.sound` (`#print axioms`).

| File | Main results |
|---|---|
| `ShieldedPool/Queue.lean` | the queue of paid commitments: `push_refines`, `take_refines` |
| `ShieldedPool/Ring.lean` | the queue in a ring of 4,096 slots: `push_refines`, `push_full`, `take_refines` |
| `ShieldedPool/Pool.lean` | the pool: `pay`, `flush`, `transfer`, and `Reach` |
| `ShieldedPool/PoolRun.lean` | over every reachable state: `queue_in_order`, `no_double_spend`, `money`, `subtrees_in_range`, `at_most_four`, `no_privilege` |
| `soundness/t1.md` | the transfer proof's summed soundness, 100.6 bits |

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

The ring (`Ring.lean`) refines the queue (`Queue.lean`): a push writes slot `tail mod 4096` and
never overwrites a pending commitment, and a push to a full ring is refused.

## What is assumed

* A transfer reaches the pool only with a proof that verifies. The model takes what the proof
  establishes as the transfer's precondition: fresh, distinct nullifiers; inputs that are notes
  of the tree; one asset; and `Σ inputs + deposit = Σ outputs + withdrawal + fee`.
* The tree's hashing is the proved insert of the statement and is not modelled.
* The proof's soundness is `soundness/t1.md`.

## Build

```
mkdir -p olean/ShieldedPool
for f in Queue Ring Pool PoolRun; do
  LEAN_PATH=olean lean -DautoImplicit=false -o olean/ShieldedPool/$f.olean ShieldedPool/$f.lean
done
```
