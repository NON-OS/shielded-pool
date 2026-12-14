# Security

## Reporting a vulnerability

Report a vulnerability privately through the private vulnerability reporting of GitHub on this
repository (Security, Report a vulnerability). Include the affected file and commit, the steps
or inputs that show the issue, and its effect. Reports are acknowledged within three days.

Do not open a public issue, pull request or discussion for a suspected vulnerability.

## Scope

- `contracts/`: the pool, its modules, the verifier set and the deployment plan.
- `core/`: the wallet core: keys, note encryption, the tree, records, proving, the ERC-4337
  operation and scanning.
- `formal/`: a theorem whose statement does not say what its name or page claims.
- The transfer statement and its proof parameters, as pinned in `vendor/` and
  `contracts/verifier/`.

The threat model and every assumption the system rests on are in
[docs/security.md](docs/security.md).

## Review of December 2026

An adversarial review of the proof system, this pool and the LØNEWOLF wallet found 23 issues,
NS-01 to NS-23, none that let anyone take funds from the pool. [docs/review.md](docs/review.md)
lists each with its status. No external audit firm has reviewed the pool.

## Findings fixed

Reviewed and fixed before deployment; the identifiers are those of the NØNOS audit table. The
last two are of the vendored prover.

- **NKA-2026-172 (medium).** A 4337 withdrawal deposited the relay fee and tip to the EntryPoint
  instead of the amount the EntryPoint asked for, and the surplus stayed locked there. Validation
  now sends exactly the missing amount, refuses a tip on this path and credits the refund.
- **NKA-2026-173 (medium).** Once the commitment tree filled, every transfer, withdrawals included,
  was refused, so all unspent notes would freeze with no owner to migrate them. The last eighth of
  the tree is now kept for exits, so withdrawals stay possible after deposits stop. The reserve
  holds 2^20 exits; unspent notes beyond what it can serve still freeze at the limit, as
  protocol.md Capacity states, and a rollover is a later statement version.
- **NKA-2026-174 (low).** The wallet scan did more work for events that belong to the wallet, so
  its timing told an observer which ones did. The scan now does the same work for every transfer; a
  residual of a few thousand instructions remains in the seal open and is named.
- **NKA-2026-168 (medium).** The T1 prover masked 2q + 2 trace rows, but over the base field a
  column is seen at 2q + 6 values (q openings, q through the composition, and the out-of-domain
  pair in the cubic extension), so zero knowledge was unproven, short by four values. No linear
  leak of the witness was measured and no exploit is known. T1 now masks 2q + 7 rows, the margin is
  named in the set identity so a proof at another margin is refused, and a rank test pins the full
  view. Soundness is unchanged; every T1 proof and verifier constant was re-made.
- **NKA-2026-176 (low).** The prover cleared its trace buffers but not its zero-knowledge seed,
  salt seed, masks or the hash states that held the seeds, the eight-way salt draws included. They
  are now cleared when dropped. The trace height also counts the mask margin, which it did not.
