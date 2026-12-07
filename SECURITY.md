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
