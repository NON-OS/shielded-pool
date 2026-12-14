# Docs

Each document answers one question and links to the code, test or theorem that holds each
claim. An arrow points from a document to one it builds on.

```mermaid
flowchart TB
    FRONT["README.md<br/>what the pool is, guarantees, cost, status"]

    subgraph DESIGN["design"]
        PROTO["protocol.md<br/>notes, queue, tree, statement"]
        CONTR["contracts.md<br/>entries, modules, ERC-4337"]
        WALLET["wallet.md<br/>keys, scan, proving"]
    end
    subgraph ASSURANCE["assurance"]
        SEC["security.md<br/>threat model, assumptions, timing"]
        SPEC["spec/README.md<br/>the pinned statement and set"]
        FORMAL["formal/README.md<br/>the Lean model of the pool"]
        T2["formal/soundness/t2.md<br/>141.4 summed bits"]
    end
    subgraph OPERATIONS["measurement and operation"]
        GAS["gas.md<br/>every path, its command"]
        REPRO["reproducibility.md<br/>pins, hashes, CI"]
        DEPLOY["deployment.md<br/>devnet, forks, bundlers"]
        MAIN["contracts/deploy/MAINNET.md<br/>the mainnet procedure"]
        LIVE["mainnet.md<br/>the deployed pool, 20 addresses"]
    end

    FRONT --> PROTO & CONTR & WALLET & SEC & GAS
    CONTR --> PROTO
    WALLET --> PROTO
    SEC --> PROTO & FORMAL & T2
    SPEC --> T2
    PROTO --> SPEC
    GAS --> CONTR
    DEPLOY --> REPRO & MAIN
    LIVE --> MAIN
    FRONT --> LIVE
    REPRO --> SPEC
```

## Design

- [protocol.md](protocol.md): notes, commitments and nullifiers, the life of a note, the tree
  and its capacity, the queue, a transfer and its 80 public words, what an observer learns.
- [contracts.md](contracts.md): every external entry, view, event and immutable of the pool, its
  modules, a settlement step by step, payouts, ERC-4337 and the pinned verifier.
- [wallet.md](wallet.md): the key derivation tree, the payment format, discovery and recovery
  from the logs, the default insert-then-spend plan, proving, gasless submission.

## Assurance

- [security.md](security.md): the threat model, what a settled transfer guarantees, the
  assumptions stated exactly, the Lean theorems, privacy, liveness, no privilege, and timing on
  secret values with what each check covers.
- [../spec/README.md](../spec/README.md): the transfer statement and its proof parameters as this
  tree pins them; [../spec/vectors/README.md](../spec/vectors/README.md) lists the shared vectors.
- [../formal/README.md](../formal/README.md): the Lean 4 model of the pool, what it proves over
  every reachable state and what it assumes.
- [../formal/soundness/t2.md](../formal/soundness/t2.md): the summed soundness of the transfer
  proof at T2, term by term, and what the bound is conditional on;
  [../formal/soundness/t1.md](../formal/soundness/t1.md) keeps the previous set for reference.
- [../SECURITY.md](../SECURITY.md): how to report a vulnerability, the scope, and the findings
  fixed so far.

## Measurement and operation

- [gas.md](gas.md): the cost model of a transaction on Osaka, every path with its command, the
  parts of a transfer, and the regression bounds.
- [reproducibility.md](reproducibility.md): every pin and hash (Vyper, solc, the verifier, the
  prover, the vendored crates, Poseidon2, the EntryPoint), the real proofs, the CI workflows.
- [deployment.md](deployment.md): the devnet in one command, fork runs, a public bundler run
  locally, the deployment plan and the deploy package.
- [review.md](review.md): the adversarial review of December 2026, its 23 findings and what was
  done about each.
- [mainnet.md](mainnet.md): the pool on Ethereum mainnet, its 20 addresses, transactions and
  gas, and the command that checks them against this source.
- [../contracts/deploy/MAINNET.md](../contracts/deploy/MAINNET.md): what is deployed, in which
  order, with which code hashes and expected gas, and the checks after.
- [../vendor/README.md](../vendor/README.md): where each vendored crate comes from.
