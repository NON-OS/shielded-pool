# The NØNOS Shield challenge, Season 1

Real NOX sits in the pool at `0xaFd32F7b0E40844257853473602F8Cb6570E21E2` on Ethereum mainnet,
in notes held by separate wallets that each test one thing. The pool has no owner, no admin, no
pause and no upgrade, so nobody can take a note back by force, the project included. A note you
take out is yours. Nobody has to report anything, sign anything or ask for anything.

| note | NOX | what it tests | what you are given |
|---|---|---|---|
| Vault | 5,000,000 | the proof system and the pool | the nullifier of the note |
| Ghost | 1,000,000 | a note received by a private send, its encryption and its keys | the nullifier and the nox1 address |
| Ladder 1 | 50,000 | the sealed vault file of a wallet, 2 secret words | the nullifier and the vault file |
| Ladder 2 | 150,000 | the same, 3 secret words | the nullifier and the vault file |
| Ladder 3 | 500,000 | the same, 4 secret words | the nullifier and the vault file |
| Ladder 4 | 1,300,000 | the same, 6 secret words | the nullifier and the vault file |
| total | 8,000,000 | | |

Every wallet is new, made for this challenge alone, and holds nothing else but a little ETH for
gas. The deposit, the leaf and the nullifier of each note are added to
[Season 1 notes](#season-1-notes) when the season opens.

## The season

Season 1 opens with the last of the deposits above and runs for **30 days**. The block that ends
it is written here when it opens. At that block every note still unspent is withdrawn by its own
wallet, in public, one transaction each. Those withdrawals show that every note was real, was
held by the wallet named and was never touched until then. Season 2 then opens with new notes
and new wallets, and the results of Season 1 are written here.

Nothing about the season changes while it runs: no note is spent, moved or replaced by the
project before the end block, and the end block is not moved.

## How you win

### A note: watch its nullifier

The pool marks a note spent by its nullifier, and anyone can read that mark:

```bash
cast call 0xaFd32F7b0E40844257853473602F8Cb6570E21E2 "spent(bytes32)(bool)" <nullifier>
```

prints `false` while the note is unspent. The wallets of the challenge do not spend before the
end block, so a `true` before that block means someone else spent the note, and its NOX went
where they chose. That is a win, and it needs no judge. Each note is won alone: taking Ladder 1
does not end the rest of the season.

### The whole pool: watch the balance

Every other note in the pool is backed by its own deposit, so honest withdrawals can never take
the pool below the sum of the challenge notes still unspent. If, at any block before the end,

```bash
cast call 0x0a26c80be4e060e688d7c23addb92cbb5d2c9eca "balanceOf(address)(uint256)" 0xaFd32F7b0E40844257853473602F8Cb6570E21E2
```

prints less than that sum, the pool gave out NOX it did not owe. The first to show how wins
8,000,000 NOX, paid by the project.

### Without touching funds

Two ways to prove a break with no transaction on mainnet. Send either through the private
reporting of GitHub on this repository (Security, Report a vulnerability). The project runs it,
and if it holds pays the NOX of the note it reaches, or 8,000,000 NOX for a break of the whole
pool, to the address you name.

1. **A fork script.** A script that, on `anvil --fork-url <mainnet node>` on your own machine,
   ends with `spent(<a challenge nullifier>)` true or the balance above too low, without any
   transaction from a wallet of the challenge and without cheat codes (no `anvil_setCode`,
   `anvil_setStorageAt`, `anvil_setBalance` of the pool or the token, no impersonation).
2. **A proof alone.** Calldata for the verifier at `0x1917056E12E6864B514f40D82d3c653c537A652A`
   that a plain `eth_call` on mainnet accepts, for a spend whose nullifier is the Vault or the
   Ghost nullifier, sent before the end block. Only the owner of a note can make that proof, so it
   is a break even if never sent.

### Privacy: one bit, twenty times

A private send claims to show nothing of who was paid. To test it, before the season opens the
project publishes twenty commitments `keccak256(choice || salt)`, one per round, each choice one
bit. In round `i` a wallet of the project sends one private payment to Privacy A if bit `i` is 0
and to Privacy B if it is 1, two wallets made for this alone whose nox1 addresses are published.
The transactions are listed here as they are sent.

Send your twenty guesses through private reporting before the end block. At the end the choices
and salts are published, and anyone can check them against the commitments. Eighteen or more
right out of twenty wins the privacy prize, set in NOX when the season opens. By luck alone that
happens with a chance of 211 in 1,048,576, about 1 in 5,000. Ties go to the earliest report.

## The Ladder

Each rung is a wallet sealed by `lonewolf init` with the default cost: Argon2id with 256 MiB of
memory, 3 passes and 1 lane for every guess. Its password is a number of words drawn by dice
from the 7,776 words of the EFF large word list, joined by `-`, then the public suffix
`-season1`, which only meets the 12 character minimum and adds nothing secret.

| rung | secret words | secret bits | vault file |
|---|---|---|---|
| 1 | 2 | 25.8 | `challenge/season1/ladder-1.vault.json` |
| 2 | 3 | 38.8 | `challenge/season1/ladder-2.vault.json` |
| 3 | 4 | 51.7 | `challenge/season1/ladder-3.vault.json` |
| 4 | 6 | 77.5 | `challenge/season1/ladder-4.vault.json` |

The bits are `words × log2(7776)`. Rung 1 is expected to fall: the Ladder measures where the seal
stops a real attacker, and its result is published whatever it is. Opening a vault file gives the
24 words of that wallet, and with them its note. No other file of these wallets is published, and
the words and vault files of the Vault and the Ghost are never published.

## What counts

Anything that takes a challenge note or makes the pool give out NOX it does not owe: a proof the
verifier accepts for a false statement, a nullifier spent twice, a note opened by someone other
than its owner, an amount that grows in the pool, a payout to the wrong address, an accounting
error between notes and balance, a reentrancy, a flaw in the ERC-4337 path, a weakness of the
note encryption or of the vault seal. The code is all public:

| part | where |
|---|---|
| the pool and its modules | `contracts/src/` in this repository |
| the verifier, its generators, the reference and the soundness proof in Lean | NON-OS/STARKs |
| the wallet core | `core/` in this repository |
| the terminal wallet that made every challenge wallet | NON-OS/lonewolf-wallet |

[docs/review.md](docs/review.md) lists the findings of the two adversarial reviews of December
2026 and why none of them takes funds. They do not win as they stand.

## What does not count

- Known and stated, nothing taken: the verifier alone accepting one note spent twice (NS-01, the
  pool refuses it), making pending transfers stale (NS-19), front-running a queue slot (NS-20),
  a future gas repricing (NS-21), gasless withdrawals that wait for one another (P2-03), a token
  you made yourself that returns false while it pays (P2-04), and the end of the exit reserve
  (P2-05).
- Anything outside the code: the keys or machines of people, phishing, social engineering, a
  compromised node, the NOX market or its trading pair.
- An attack on Ethereum itself, its consensus or its clients.
- Denial of service that takes nothing.

## Rules

- No transaction that harms users other than the challenge notes. A break that would also take
  their notes is reported privately first, and wins the same as if it had been used.
- For a prize paid by the project, the first valid report by time of receipt wins.
- A note taken on mainnet belongs to whoever took it. The project asks, and cannot require, that
  the method be reported within 7 days so that every user can be protected.
- No contract is changed for the challenge; nothing can be. The pool, the verifier, the entry,
  Poseidon2 and the EntryPoint are those listed in [docs/mainnet.md](docs/mainnet.md), and
  `contracts/deploy/deploy.py --verify` checks them against this repository.

## Season 1 notes

Filled in when the season opens. The leaf and nullifier of each note come from `lonewolf notes`
in its own wallet, and anyone can check each nullifier with `spent(bytes32)`.

| note | depositor | deposit transaction | leaf | nullifier |
|---|---|---|---|---|
| Vault | | | | |
| Ghost | | | | |
| Ladder 1 | | | | |
| Ladder 2 | | | | |
| Ladder 3 | | | | |
| Ladder 4 | | | | |

Opening block: to be added. End block: to be added. Privacy commitments:
`challenge/season1/privacy.txt`.

## Check the challenge yourself

```bash
python3 contracts/deploy/deploy.py --rpc <mainnet node> --state contracts/deploy/mainnet.json --verify --no-stake
```

rebuilds every contract from this repository and checks that the chain holds exactly that code.
The token at `0x0a26c80be4e060e688d7c23addb92cbb5d2c9eca` cannot be upgraded, paused or frozen,
and a pool deposit or withdrawal pays no tax (NS-22 in [docs/review.md](docs/review.md)).
