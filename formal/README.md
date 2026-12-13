# formal

Lean 4 (4.34, core only, no Mathlib) proofs about the one path of the pool: a transfer whose
proof is verified in the same transaction. No file uses `sorry`, `admit` or an axiom of its own;
every theorem below depends only on `propext` and `Quot.sound` (`#print axioms`).

| File | Main results |
|---|---|
| `ShieldedPool/Notes.lean` | notes and their values: `removeAll_val`, what a spend keeps |
| `ShieldedPool/Queue.lean` | the queue of `queue.vy` by index: `take_ok`, `take_some` |
| `ShieldedPool/Contract.lean` | `contracts/src/ShieldedPool.vy` call by call, and `Reach` |
| `ShieldedPool/ContractRun.lean` | over every reachable state: `money`, `pending_exact`, `inserted_paid`, `inserted_once`, `leaves_paid`, `no_double_spend`, `same_nullifier_refused`, `count_in_range`, `reserve_refuses_pay`, `reserve_settles_only_exits`, `no_privilege`, `liveness` |
| `ShieldedPool/Validate.lean` | `validateUserOp` with the verifier answer as an argument: `refused_writes_nothing` (a refused proof returns SIG_VALIDATION_FAILED and only the prefund leaves), `accepted_is_the_step`, `step_passes_reads` |
| `ShieldedPool/Ring.lean` | `contracts/src/ring.vy`: `window_exact` (the last 8,192 roots answer, no other), `root_is_history` (every root answered is the true root after that many transfers) |
| `soundness/t2.md` | the summed soundness of the transfer proof, 141.4 bits at rate 2^-9 |
| `soundness/t1.md` | the previous set, 100.24 bits at rate 2^-7 |

## The contract

`Contract.lean` reads `ShieldedPool.vy` as a state machine over its storage: the queue of
`queue.vy` (the commitment pending at each index, and the tail), the nullifiers of `spend.vy`,
the count of `ring.vy`, the credits of `payout.vy`, and the holding of each asset in base units.
Each external call (`pay`, `settle`, `validateUserOp`, `claim`, `stake`) is one step, each
`assert` one of its conditions. The pool takes no fee, and the model has no fee state.

## What is proved

Over every state a run of the pool reaches:

* **Money** (`money`): each asset held is exactly `10^9` times the value of the notes not spent
  in it, plus its credits, and nothing else. A transfer moves value in its asset and, for relay
  and tip, in ETH; a deposit comes in whole, a payout goes out whole, and a refused payout is
  credited whole.
* **The queue** (`pending_exact`, `inserted_paid`, `inserted_once`, `leaves_paid`): an index is
  pending exactly while it is paid and not inserted, and holds the commitment its payment wrote.
  Every inserted index was paid and none is inserted twice. The leaves a settlement inserts are
  the commitments paid at the indices it names, at most four, none inserted before: no leaf is
  invented. No order is imposed between pending notes.
* **Nullifiers** (`no_double_spend`, `same_nullifier_refused`): none is marked twice, and a
  record that names one nullifier twice reverts.
* **The count** (`count_in_range`): `n == count` with `n < 2^(DEPTH - 3)` keeps the count at
  most the subtrees of the tree.
* **No privilege** (`no_privilege`): no call takes a caller, and the state holds no owner,
  parameter or pause.
* **Liveness** (`liveness`): from any reachable state, a settlement that names one pending index
  succeeds and inserts it, whatever else is pending. It needs only what the contract asks of the
  call itself: the tree not full, two fresh distinct nullifiers (the note and a dummy), and a
  record whose proof holds at that state, built at its count. No other party acts.

## What is assumed

* A transfer reaches the pool only with a proof that verifies. The model takes what the proof
  establishes as the precondition of the transfer (`Rec.proved`): inputs that are notes of the
  tree, and values that balance in each asset with the deposit, the payout and, in ETH, the
  relay and tip.
* The hashing of the tree is the proved insert of the statement and is not modelled.
* The soundness of the proof is `soundness/t2.md`.
* Whether a payout is accepted is the choice of the recipient, an argument of `settle`. The
  commitment `pay` computes is an argument of the call, as `H_CM` is not modelled; it is never
  the zero word, a Poseidon2 preimage of zero no payer can find, which `pay` takes as `cm ≠ 0`.

## The theorem graph

`graph.json` lists every declaration of the tree: its name, kind, pretty-printed statement,
file and line, the declarations it uses, its axiom closure and its status (`proved`, `trusted
hole` or `sorry`). `scripts/export_graph.py` writes it by running Lean inside the built tree,
and the formal job regenerates it and fails when the committed file differs. After a build:

```
python3 scripts/export_graph.py --custom --cwd . --run lean --lean-path olean \
  --prefixes ShieldedPool --imports ShieldedPool.ContractRun,ShieldedPool.Validate,ShieldedPool.Ring --src formal --out graph.json
```

## Build

```
mkdir -p olean/ShieldedPool
for f in Notes Queue Contract ContractRun Validate Ring; do
  LEAN_PATH=olean lean -DautoImplicit=false -o olean/ShieldedPool/$f.olean ShieldedPool/$f.lean
done
```
