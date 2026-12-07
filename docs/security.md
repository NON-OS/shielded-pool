# Security

## Threat model

The pool holds funds against anyone: every caller, every bundler, every block builder. Nothing in
the contracts answers to an account. A user's privacy holds against anyone who reads the chain;
against the network, it holds to the extent the user's connection hides their address.

## What a settled transfer guarantees

A transfer settles only if the verifier accepts its proof for the 80 words the pool computes
([protocol.md](protocol.md)). Then:

- each input is a note of the tree, owned by the spender's key, or a dummy of value zero;
- each nullifier is the input's own and is marked spent; a second use is refused;
- the values balance in the transfer's asset and in ETH, and every value is below `2^61`, so no
  sum wraps;
- the new root is the old root with exactly this subtree inserted at index `n`, the pool's count;
- the queued leaves inserted are the next `k` in the pool's queue, in order;
- a deposit comes from its counterparty, with the 0.3% fee, in exactly the amount bound.

## Assumptions, stated exactly

- **Soundness of the proof.** 100.24 summed bits at the T1 parameters (rate `2^-7`, 23
  queries, 20-bit grinds), proved in Lean with no axioms (`Shield.T1.t1_summed_bits` at
  NON-OS/STARKs `4d61402`, between `2^-100.3` and `2^-100.2`): proven bits only, no conjecture,
  conditional on the Johnson-radius proximity gaps of BCIKS20 for Reed-Solomon codes and on
  Keccak as a random oracle for Fiat-Shamir ([formal/soundness/t1.md](../formal/soundness/t1.md)).
- **Poseidon2 over Goldilocks**, width 8, is collision resistant at the 2^128 level the tree and
  the commitments use.
- **X-Wing** (ML-KEM-768 with X25519) keeps a payment's opening private; ChaCha20-Poly1305 keeps
  the notes block private.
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

Each depends only on Lean's `propext` and `Quot.sound`.

## No privilege

No contract has an owner, setter, pause, upgrade, self-destruct or delegate call.
`contracts/test/check_no_privilege.py` fails on any such name in the sources, and
`contracts/test/test_privilege.py` scans every compiled contract's bytecode for state writes in
the verifier, caller checks and non-static calls. The one caller check is `validateUserOp`'s
`msg.sender == ENTRY_POINT`, which ERC-4337 requires.

## Privacy on the network

A transfer submitted through the public ERC-4337 mempool has the pool as its sender, so no
account of the user appears on chain. The wallet core opens no connection; the shell that sends
its requests chooses the route.
