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
| total | 6,700,000 | | |

Every wallet is new, made for this challenge alone, and holds nothing else but a little ETH for
gas. The deposit, the leaf and the nullifier of each note are in
[Season 1 notes](#season-1-notes).

## The season

Season 1 opened at block 26,631,597, the last of the deposits above, and runs to block
26,847,597, about 30 days. At that block every note still unspent is withdrawn by its own wallet,
in public, one transaction each. Those withdrawals show that every note was real, was held by the
wallet named and was never touched until then. The results of Season 1 are written here.

Nothing about the season changes while it runs: no note is spent, moved or replaced by the
project before the end block, and the end block is not moved.

## How you win

### A note: watch its nullifier

The pool marks a note spent by its nullifier, and anyone can read that mark:

```bash
cast call 0xaFd32F7b0E40844257853473602F8Cb6570E21E2 "spent(bytes32)(bool)" <nullifier> --rpc-url https://ethereum-rpc.publicnode.com
```

prints `false` while the note is unspent. The wallets of the challenge do not spend before the
end block, so a `true` before that block means someone else spent the note, and its NOX went
where they chose. That is a win, and it needs no judge. Each note is won alone: taking Ladder 1
does not end the rest of the season.

### The whole pool: watch the balance

Every other note in the pool is backed by its own deposit, so honest withdrawals can never take
the pool below the sum of the challenge notes still unspent. If, at any block before the end,

```bash
cast call 0x0a26c80be4e060e688d7c23addb92cbb5d2c9eca "balanceOf(address)(uint256)" 0xaFd32F7b0E40844257853473602F8Cb6570E21E2 --rpc-url https://ethereum-rpc.publicnode.com
```

prints less than that sum, the pool gave out NOX it did not owe. The first to show how wins
6,700,000 NOX, paid by the project.

### Without touching funds

Two ways to prove a break with no transaction on mainnet. Send either through the private
reporting of GitHub on this repository (Security, Report a vulnerability), or by email to
team@nonos.systems and ek@nonos.systems. The project runs it, and if it holds pays the NOX of
the note it reaches, or 6,700,000 NOX for a break of the whole pool, to the address you name.

1. **A fork script.** A script that, on `anvil --fork-url <mainnet node>` on your own machine,
   ends with `spent(<a challenge nullifier>)` true or the balance above too low, without any
   transaction from a wallet of the challenge and without cheat codes (no `anvil_setCode`,
   `anvil_setStorageAt`, `anvil_setBalance` of the pool or the token, no impersonation).
2. **A proof alone.** Calldata for the verifier at `0x1917056E12E6864B514f40D82d3c653c537A652A`
   that a plain `eth_call` on mainnet accepts, for a spend whose nullifier is the Vault or the
   Ghost nullifier, sent before the end block. Only the owner of a note can make that proof, so it
   is a break even if never sent.

## The Ladder

Each rung is a wallet sealed by `lonewolf init` with the default cost: Argon2id with 256 MiB of
memory, 3 passes and 1 lane for every guess. Its password is a number of words drawn by dice from
the 7,776 words of the EFF large word list, in lower case and run together with no separator and
no suffix, for example `wordword`. The wallet rejects a password under 12 characters, so a short
pair that falls below that was never set and can be skipped.

| rung | secret words | secret bits | vault file |
|---|---|---|---|
| 1 | 2 | 25.8 | `challenge/season1/ladder-1.vault.json` |
| 2 | 3 | 38.8 | `challenge/season1/ladder-2.vault.json` |
| 3 | 4 | 51.7 | `challenge/season1/ladder-3.vault.json` |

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
| the verifier, its generators, the reference and the Lean proof of its security bounds | NON-OS/STARKs |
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

The leaf and nullifier of each note come from `lonewolf notes` in its own wallet, and anyone can
check each nullifier with `spent(bytes32)`.

| note | depositor | deposit transaction | leaf | nullifier |
|---|---|---|---|---|
| Vault | `0x6F45755034639C9da2042086278E7B67498F7A6F` | `0x5722eabed3960dee5c8a75ec26a2bc27bb74de456bae3262711e35f9c4b3f577` | 40 | `0x8f0ac2886d7844aaa70f663981b4fe8adc55515255deab68952be543bb96060c` |
| Ghost | received by a private send | none, by design | 60 | `0xb55527eae9a2cacb78b217c239705477a3fcb36bb269b3488180acd1243e2e0b` |
| Ladder 1 | `0xe845C85232f8bbB1825C8150f47BfdF6Acaf87A4` | `0xe689d3345ef49c7174e2b2c00be393f5c86db70e51338cb72bbe5c8383c48872` | 64 | `0xd1224ca4f593934cbd9ef4ef3b58bb208f4783796e0897606066652347659b8f` |
| Ladder 2 | `0x086cCfC01c862650a194822892597C827B8CCedB` | `0xc7d66c5236e67807b137d13a5a97e6389cfe6e3529d9c1fbd24e0b4a911ded24` | 72 | `0xed022a142289f6c6e255bce5853a63ab08512e0e3a83211cac5bf040d4f9f052` |
| Ladder 3 | `0xFf7F693251454776650Eee62a93B542DEd9C37C3` | `0xcc19bf3be05621c13847452c85a743fef33b118709619d876a987287a3fe9b05` | 80 | `0xdf55a6320c0356c2ecb925a2d617dd081fd91eda9fc93452dc0afaa367959058` |

The Ghost is paid at the nox1 address
`nox1af7bsdlq7h5gz6d3avfari4omyxymdkapqqyrfunhbpsa6man5doy322dav6lnfh6nfmpi4mtqdgodp2ngxzsmupbr2fb4eztuuuixi4hy27njljreidmj4zgrqjcztlfl63ckqd42gvw6rgbbfaaiqfwh5gs3dd6b6gvg5vygbsvu4mopptlqn3lrhatejgjn3lj2v4rlidq2dbueh26sjbqmv3rtvvd6kyhc7wczwwvnaxmhurytqlezcfvbou25m52fcwojyba4nuu75ljjmklf5pgck6n46hbu2rhte3uze4ck5ktinvte2akvfzocsobm4yekitfwz3r2ijbviqyslwue46yjsvogqgot2w76d2ktc3vippc6zo64v2gqoctthejroqhg6qirygozudjfvyuwnyizfilot6bkrepjruz4aemc2krlb5hergskoblqexj2ucgkoivy66oknumej7dkdfshezf7sjstx2tilttc46r43o46qi7nrzepcqvivrabz27cwbwsevidyjehccmx6eq2ganwzygwaqap6ryudyyu2pcmtmwfzvecqdqkwavavfnp3huleoqndwg7yensrch4uakymo2iw2ma6h3hewr33sfoaehlev6xb7turxfpggeaxqikzbgocqavn7qqofmevcs2syhjygtkjs3jn7snvkslujvbe3bauweyjtwn6zljvsoxthalcijztdjtklgong2xenkqvs5mj4ahlobm5weq6cf3asxpdtlol4aoanusprc2smzanj6neifvubmr3os2yly4jdd2nasvitopmkfr26gqpuzjbgbxc44xgimxguggfkokvhxg7rfydilgt2wlx3a4qhvms76bfxsrqup5ca3ltgd4ztkziwvs335mn6ei6dvgatwugtknwqaqs3zijs762mykz2mpdna4ycc67jvijzbslwwccqbqphysj4fje3loa5574lw65hz2dkahl46mffwzn4qmlaealsrckkrnk4pjcp6gnkhiysca4wtk7cgooves4k7r4crw4cabsvz5h5jnuqzsyema5ijo2ml2rtxrpsjjo2yxdmu7gcaojedbgcq56rbnu4xjnmk4cn2wzcn3dxbmrcwvqcqegovnwdx2eenvxddktkvdy4gddoa64ijjusqgitqafoyidwwoym7k2mpv2iowdudjtrva3ezitwvizvw56epex2zamfq2ipyqx5bkuem4yxohbrxmpwssc2igweasydzpuvpsrizuh4mxnnw4yfbgrxjxdbu6ovbzyqmson6bwlf3ftpylvoijeu3t3e76e6exhfktek7536fjfzerte6oiej63hdfflflylw3tri3isqpoxqzu7msqrr5xegr2xokaofbtcqqhkym2cg4sxvnefv6kxted2rst6zlxi3rmwrjsmbeig3oczklptqfmoxivlan2sdagiyz6kjmka5c2lo2l6dtvg5hympijcoi2ebsym6njo6ukar2atocrw5zongofdlcx7ojensy7sb2lydcgla42cquimlfefmactlqo3i6mqzfhxtlas3a4bequqytuikos26lncvd3eyrfapvyiuhvoao4xi54yflc4drasx2zahydevx54qcaiuywema3flyefefpqyuiwgul4oz3lt3chdcvifgsqj5viutppy4hfvewbzdnk5lkzadwlsiw5ej4vdtirhfcwvi7qrgyi6mur5m2ak4vcbnorf7dsaglpibev5bfiu23jigrdhknxiktre2xrwmztyitj3hjjnjdkjszjr4hwm2monw4mqfnssu3dosuundo2ucmbjwbdb75el7vue654bunppfujvzmgxaxje2zu45raykwuwripgd74ua6f7dvful6y2qb3lvdelsad47aryjjnhe6446jezcjncmg3mopgkhwa25r2omvld4oj2cc23jtftcntlxm4lcduhqfc64zoqfn6`.

Opening block: 26,631,597. End block: 26,847,597 (about 30 days).

## Check the challenge yourself

```bash
python3 contracts/deploy/deploy.py --rpc https://ethereum-rpc.publicnode.com --state contracts/deploy/mainnet.json --verify --no-stake
```

rebuilds every contract from this repository and checks that the chain holds exactly that code.
The token at `0x0a26c80be4e060e688d7c23addb92cbb5d2c9eca` cannot be upgraded, paused or frozen,
and a pool deposit or withdrawal pays no tax (NS-22 in [docs/review.md](docs/review.md)).
