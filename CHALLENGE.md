# The 8,000,000 NOX challenge

The pool at `0xaFd32F7b0E40844257853473602F8Cb6570E21E2` on Ethereum mainnet holds a note of
8,000,000 NOX that the project deposits and does not spend while the challenge runs. The pool has
no owner, no admin, no pause and no upgrade. If you can take that NOX out, it is yours.

The challenge opens with that deposit, whose transaction is added here when it is made, and runs
until an end the project announces here at least 30 days ahead.

## How you win

Either of these wins:

1. **On mainnet.** At any block while the challenge runs, the pool holds less than 8,000,000
   NOX:

   ```bash
   cast call 0x0a26c80be4e060e688d7c23addb92cbb5d2c9eca "balanceOf(address)(uint256)" 0xaFd32F7b0E40844257853473602F8Cb6570E21E2
   ```

   prints a number below `8000000000000000000000000`. Honest withdrawals cannot do this: every
   other note is backed by its own deposit, so only a break of the pool can reach the challenge
   note.

2. **Without touching funds.** A script that, on `anvil --fork-url <mainnet node>` on your own
   machine, ends with that same call printing less than 8,000,000 NOX, without any transaction
   from the account that made the challenge deposit and without changing any code or storage by
   cheat codes (no `anvil_setCode`, `anvil_setStorageAt`, `anvil_setBalance` of the pool or the
   token, no impersonation of the depositor). Send it through the private reporting of GitHub on
   this repository (Security, Report a vulnerability). The project runs it, and if it holds, pays
   8,000,000 NOX to the address you name.

## What counts

Anything that makes the pool give out NOX it does not owe: a proof the verifier accepts for a
false statement, a nullifier spent twice, a note opened by someone other than its owner, an
amount that grows in the pool, a payout to the wrong address, an accounting error between notes
and balance, a reentrancy, a flaw in the ERC-4337 path. The code is all public:

| part | where |
|---|---|
| the pool and its modules | `contracts/src/` in this repository |
| the verifier, its generators, the reference and the soundness proof in Lean | NON-OS/STARKs |
| the wallet core | `core/` in this repository |
| a terminal wallet that uses it all | NON-OS/lonewolf-wallet |

[docs/review.md](docs/review.md) lists the 23 findings of the adversarial review of December 2026
and why none of them takes funds. They do not win as they stand.

## What does not count

- Known and stated, nothing taken: the verifier alone accepting one note spent twice (NS-01, the
  pool refuses it), making pending transfers stale (NS-19), front-running a queue slot (NS-20),
  a future gas repricing (NS-21), gasless withdrawals that wait for one another (P2-03), a token
  you made yourself that returns false while it pays (P2-04), and the end of the exit reserve
  (P2-05).
- Anything outside the code: the keys or machines of people, phishing, social engineering, a
  compromised node or wallet machine, the NOX market or its trading pair.
- An attack on Ethereum itself, its consensus or its clients.
- Denial of service that takes nothing.

## Rules

- No transaction that harms users other than the challenge note. A break that would also take
  their notes is reported privately first (path 2), and wins the same.
- The first valid report by time of receipt wins, on mainnet or through private reporting.
- No contract is changed for the challenge; nothing can be. The pool, the verifier, the entry,
  Poseidon2 and the EntryPoint are those listed in [docs/mainnet.md](docs/mainnet.md), and
  `contracts/deploy/deploy.py --verify` checks them against this repository.

## Check the challenge yourself

```bash
python3 contracts/deploy/deploy.py --rpc <mainnet node> --state contracts/deploy/mainnet.json --verify --no-stake
```

rebuilds every contract from this repository and checks that the chain holds exactly that code.
The token at `0x0a26c80be4e060e688d7c23addb92cbb5d2c9eca` cannot be upgraded, paused or frozen,
and a pool deposit or withdrawal pays no tax (NS-22 in [docs/review.md](docs/review.md)).
