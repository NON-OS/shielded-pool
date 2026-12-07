# Security

## Threat model

The pool holds funds against anyone: every caller, every bundler, every block builder. Nothing
in the contracts answers to an account. The privacy of a user holds against anyone who reads the
chain; against the network, it holds to the extent the connection of the user hides their
address.

## What a settled transfer guarantees

A transfer settles only if the verifier accepts its proof for the 80 words the pool computes
([protocol.md](protocol.md)). Then:

- each input is a note of the tree, owned by the key of the spender, or a dummy of value zero;
- each nullifier belongs to that input and is marked spent; a second use is refused;
- the values balance in the asset of the transfer and in ETH, and every value is below `2^61`,
  so no sum wraps;
- the new root is the old root with exactly this subtree inserted at index `n`, the count of the
  pool;
- the leaves `q0..q3` are the commitments of the pending notes at the queue indices `idx` the
  transfer names, in that order, each slot cleared as it is read, so each paid note enters the
  tree at most once and no transfer inserts a note that was never paid;
- a deposit comes from its counterparty, with the 0.3% fee, in exactly the amount bound.

## Assumptions, stated exactly

- **Soundness of the proof.** 100.24 summed bits at the T1 parameters (rate `2^-7`, 23
  queries, 20-bit grinds), proved in Lean with no axioms (`Shield.T1.t1_summed_bits` at
  NON-OS/STARKs `4d61402`, between `2^-100.3` and `2^-100.2`): proven bits only, no conjecture,
  conditional on the Johnson-radius proximity gaps of BCIKS20 for Reed-Solomon codes and on
  Keccak as a random oracle for Fiat-Shamir ([formal/soundness/t1.md](../formal/soundness/t1.md)).
- **Poseidon2 over Goldilocks**, width 8, is collision resistant at the 2^128 level the tree and
  the commitments use.
- **X-Wing** (ML-KEM-768 with X25519) keeps the opening of a payment private; ChaCha20-Poly1305
  keeps the notes block private.
- **The EntryPoint v0.7** at `0x0000000071727De22E5E9d8BAf0edAc6f37da032` behaves as its audited
  code does; the pool pins its code hash.

## What the Lean model proves

Over every state a run of the pool reaches ([formal/](../formal/)):

| Theorem | Statement |
|---|---|
| `ShieldedPool.Pool.money` | for every asset, the pool holds exactly the value of the notes not spent |
| `ShieldedPool.Pool.no_double_spend` | no nullifier is marked twice |
| `ShieldedPool.Pool.queue_in_order` | the leaves inserted are a prefix of the leaves paid, in order |
| `ShieldedPool.Pool.at_most_four` | a subtree takes at most four queued leaves |
| `ShieldedPool.Pool.subtrees_in_range` | every subtree index is below `2^29` |
| `ShieldedPool.Pool.no_privilege` | no call depends on its caller |
| `ShieldedPool.Ring.push_full` | a push to a full ring of 4,096 slots is refused |

Each depends only on the Lean axioms `propext` and `Quot.sound`.

The Lean model still describes the ordered queue: a ring of 4,096 slots (`queue_in_order`,
`Ring.push_full`), and its remodel as the indexed map belongs to `formal/`. The queue of the
contract is the indexed map of [protocol.md](protocol.md#the-queue), with no order and no bound,
which the model does not describe; for it, the checks are
`contracts/test/test_queue.py` (each index inserted once, a repeated, unpaid or fifth index
refused, the leaves in the order named) and the conservation model of
`contracts/test/test_conservation.py`, which holds the pending notes as a set.

## Privacy, stated exactly

What an observer of the chain learns, and nothing more:

- **A pay** shows the paying account, the amount, the asset, the commitment and its queue index,
  and the hash of the payment ciphertext. It never shows the recipient.
- **An insert** shows which queue indices a transfer inserts, so the link from a pay to the
  transfer that inserts it is public. The inserting transfer itself hides its spender, the
  values of its notes and its recipients; its relay, tip, deposit or withdrawal are public as in
  every transfer.
- **A spend** shows a nullifier, unlinkable to the note it spends among all notes of its
  membership root. A transfer that spends a note against its own root R' (root index `n + 1`)
  is the exception: it reveals that its spender owns one of the notes it inserts, among at most
  four. The wallet never does it by default: it inserts its own pending note with up to three
  other pending notes as cover and spends it in a later transfer, against a root that every note
  inserted before that transfer shares (`core/src/transfer`). The same-transfer spend is the
  explicit `Speed::Fast`, whose documentation states the link.

## Liveness

Any recipient alone inserts its own pending note in one call, whatever else is pending: the
pool imposes no order between pending notes, so a transfer that names only its index inserts it
(`contracts/test/test_liveness.py`: 4,096 spam payments from another account delay a victim by
no transfer). Spam costs the attacker gas and locks its own funds in its own notes; it delays no
one, and no number of pending notes stops a `pay`. A transfer that names an index another
transfer inserted first is refused, as a stale transfer is; the note is then in the tree.

## No privilege

No contract has an owner, setter, pause, upgrade, self-destruct or delegate call.
`contracts/test/check_no_privilege.py` fails on any such name in the sources, and
`contracts/test/test_privilege.py` scans the bytecode of every compiled contract for state
writes in the verifier, caller checks and non-static calls. The one caller check is in
`validateUserOp`: `msg.sender == ENTRY_POINT`, which ERC-4337 requires.

## Privacy on the network

A transfer submitted through the public ERC-4337 mempool has the pool as its sender, so no
account of the user appears on chain. The wallet core opens no connection; the shell that sends
its requests chooses the route.
