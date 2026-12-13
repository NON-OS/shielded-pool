# The pool on Ethereum mainnet

| | |
|---|---|
| Pool | [`0x5a9f8258047e7A328A11B324f7B8f990FC6249DF`](https://etherscan.io/address/0x5a9f8258047e7A328A11B324f7B8f990FC6249DF) |
| Source | this repository at `41fa982` (tag `v1.0.0`) |
| Verifier | NON-OS/STARKs at `ab04a9d` (tag `v1.0.0`), the T2 set, 141.4 proven bits |
| EntryPoint | v0.7, `0x0000000071727De22E5E9d8BAf0edAc6f37da032` |
| Deployer | `0xb5B3caF2A2d9fDBDAb76437fC4AC342D4552c9ee`, nonces 21 to 40 |
| Blocks | 26,623,074 to 26,623,094 |
| Gas | 63,060,371 in 20 transactions, 0.00930387 ETH paid |
| Stake | none at the EntryPoint (see below) |

The deployer holds no power over any of these contracts. None of them has an owner, admin,
pause, upgrade or proxy, and none of them can be changed.

## The 20 contracts

| Nonce | Contract | Address | Block | Gas | |
|---|---|---|---|---|---|
| 21 | `T2Merkle` | [`0xD48dBd4F71831Bf61A41DC4F47a6B84298550863`](https://etherscan.io/address/0xD48dBd4F71831Bf61A41DC4F47a6B84298550863) | 26,623,074 | 4,371,008 | [tx](https://etherscan.io/tx/0xe9c9dd000c016a639cdabe629885dc26265edb0efd9fd814a26d05da648af3e3) |
| 22 | `T2Deep` | [`0xcA4fC767406436A65c9Ac00a19BEdca20D2f42A5`](https://etherscan.io/address/0xcA4fC767406436A65c9Ac00a19BEdca20D2f42A5) | 26,623,075 | 4,034,636 | [tx](https://etherscan.io/tx/0xfde9f083dfaea986c3c36c5376b5c217beb226b76a98d3f4434837bb5be094d1) |
| 23 | `T2Fri` | [`0x0A800020f696A28543d904DB14E9243FA045E5FF`](https://etherscan.io/address/0x0A800020f696A28543d904DB14E9243FA045E5FF) | 26,623,076 | 1,869,787 | [tx](https://etherscan.io/tx/0x0d97204aba3b3eee3a67989b497baef09c2f4f3b2d52a36fc69da5571f5fbbde) |
| 24 | `T2Periodic` | [`0x324F910d96314c2c7c8694Ff172bE528E082EB12`](https://etherscan.io/address/0x324F910d96314c2c7c8694Ff172bE528E082EB12) | 26,623,077 | 5,282,663 | [tx](https://etherscan.io/tx/0x61e47b6554a90cdb0ebf38ce3edcb7c605a3a8d815be7f1c71253fdf8eb071ad) |
| 25 | `T2Lane0` | [`0x9993352c4F8B74C0D8bfE8465a7c95fdbf74d978`](https://etherscan.io/address/0x9993352c4F8B74C0D8bfE8465a7c95fdbf74d978) | 26,623,078 | 3,152,182 | [tx](https://etherscan.io/tx/0xf5d3d264e88cb65f31339af8b82ecb2734e53ad38fd8c63aa40b6b245894eab5) |
| 26 | `T2Lane1` | [`0x8ecAc2582Bb127C73CD6687b71827c2e84f4a7c5`](https://etherscan.io/address/0x8ecAc2582Bb127C73CD6687b71827c2e84f4a7c5) | 26,623,079 | 3,163,630 | [tx](https://etherscan.io/tx/0x73a9d554cab533a23760af247a5e4248e25278ed9b4b544e7005b1039dd34cff) |
| 27 | `T2Transitions` | [`0x24b9d05127Bb147B6cDc07DC426DCBA77fC2c5cD`](https://etherscan.io/address/0x24b9d05127Bb147B6cDc07DC426DCBA77fC2c5cD) | 26,623,080 | 2,662,035 | [tx](https://etherscan.io/tx/0x2027a3bd2c3a1ec508381275c5cbbd9ed6e27f72e3b1db4b5586ece6cbb3ba48) |
| 28 | `T2Rules1` | [`0x5b50ceA3aE74eC2bd06C59fE215D8D87E6398974`](https://etherscan.io/address/0x5b50ceA3aE74eC2bd06C59fE215D8D87E6398974) | 26,623,081 | 4,334,266 | [tx](https://etherscan.io/tx/0x348a9490b22f7472c3ff9ee930c573c44a360fd3f024b0a7ea92b071c59f2a24) |
| 29 | `T2Rules2` | [`0x260f25785950DC6ccBa618cb4F67489256F4Ff31`](https://etherscan.io/address/0x260f25785950DC6ccBa618cb4F67489256F4Ff31) | 26,623,082 | 4,354,997 | [tx](https://etherscan.io/tx/0x02e715936e64dc86ad6ff1ab629b52de655e308e9ed71baf4004be0fae77e250) |
| 30 | `T2Rules3` | [`0x210E55DBff65991b85fA84dd0b99AE0405cafE52`](https://etherscan.io/address/0x210E55DBff65991b85fA84dd0b99AE0405cafE52) | 26,623,083 | 3,578,199 | [tx](https://etherscan.io/tx/0xaa32ce4c23f72da28f632784562205a097f63c056a75f87b85903296446b57db) |
| 31 | `T2Rules4` | [`0xc7130396140E0DE960f4649F11389C1113A79844`](https://etherscan.io/address/0xc7130396140E0DE960f4649F11389C1113A79844) | 26,623,084 | 4,475,532 | [tx](https://etherscan.io/tx/0xa8b4d7c26c2c461c09c6a80f25db3c879273e7c73647573bb8b9b39371d8824c) |
| 32 | `T2Inverses1` | [`0x87F6f7b81277BF19a100d1aeC089A81c93EAf4d9`](https://etherscan.io/address/0x87F6f7b81277BF19a100d1aeC089A81c93EAf4d9) | 26,623,085 | 4,488,287 | [tx](https://etherscan.io/tx/0xe82249a3a691a631c962d6f5f4f52b4862b2822dec7fa44dd6053b9cc6f33308) |
| 33 | `T2Inverses2` | [`0x800aAd38f4e67a590DE5fCacbB523611FdC22D3a`](https://etherscan.io/address/0x800aAd38f4e67a590DE5fCacbB523611FdC22D3a) | 26,623,086 | 3,761,960 | [tx](https://etherscan.io/tx/0x471ac2565140af4343b2de5e86b8a069c7311312a1fb1b72d68fe8ea968a2c59) |
| 34 | `T2Rest` | [`0x0Ae37e4c6eeED084c3C42F75F2b7e24075A57d59`](https://etherscan.io/address/0x0Ae37e4c6eeED084c3C42F75F2b7e24075A57d59) | 26,623,087 | 3,637,367 | [tx](https://etherscan.io/tx/0x050e5a1c9c967155d0e7b5f3b9b8334d0a502af884e18f2769c6a6906d43a368) |
| 35 | `T2Last1` | [`0xd88Db1ec8A0425b44C95f6A41bedD8a83DBEAF0B`](https://etherscan.io/address/0xd88Db1ec8A0425b44C95f6A41bedD8a83DBEAF0B) | 26,623,088 | 909,695 | [tx](https://etherscan.io/tx/0xd0cd8c109ecb383a3e62abd3f4836bb87e2dbb696601392532d2556d4667f266) |
| 36 | `T2Last2` | [`0x3a48097Db1AB60BB2a913ef5A1E47f08314F14b7`](https://etherscan.io/address/0x3a48097Db1AB60BB2a913ef5A1E47f08314F14b7) | 26,623,089 | 928,722 | [tx](https://etherscan.io/tx/0xab622d6b5c46986598130aa5ab5b8174f550a5ad0b66e62915363a0effcb20ab) |
| 37 | `T2VerifierYul` | [`0x6D2C2E0B61232Dd9644059eB21Ce077c946c1B77`](https://etherscan.io/address/0x6D2C2E0B61232Dd9644059eB21Ce077c946c1B77) | 26,623,091 | 1,805,618 | [tx](https://etherscan.io/tx/0x6c619db26198805082a3bbf956d89053f23c7a4441771fe92823225929138313) |
| 38 | `entry` | [`0xf21d0e31DE45e3163eb9e886190bF54943CF3B44`](https://etherscan.io/address/0xf21d0e31DE45e3163eb9e886190bF54943CF3B44) | 26,623,092 | 416,296 | [tx](https://etherscan.io/tx/0xad23c901ddbdb49b548c2778245ad9539e91fa0e455074c3d38fd97dfee75f72) |
| 39 | `Poseidon2` | [`0x4941544Ed9CA4Ecaa5847B052ae7d22C26a15491`](https://etherscan.io/address/0x4941544Ed9CA4Ecaa5847B052ae7d22C26a15491) | 26,623,093 | 2,225,686 | [tx](https://etherscan.io/tx/0x815df051c7b8be56bda97b141a98a734f2170dfec335504f7281ec8f4bf11461) |
| 40 | `ShieldedPool` | [`0x5a9f8258047e7A328A11B324f7B8f990FC6249DF`](https://etherscan.io/address/0x5a9f8258047e7A328A11B324f7B8f990FC6249DF) | 26,623,094 | 3,607,805 | [tx](https://etherscan.io/tx/0x3e43d0c71e74e94aa2c952afae23a9ad2f6e6eb6889496ac46bde36ddd756ba8) |

The gas and the blocks are read back from the 20 receipts, each with status 1. Every address
equals `keccak(rlp(deployer, nonce))` for its nonce.

## Source verification

Verified: Etherscan 19 of 19 source contracts, Sourcify 19 of 19 exact_match (Poseidon2 is raw
bytecode with no source, pinned by the pool by code hash and checked by `hashes.py` and
`--verify`). The check after finality passed at finalized block 26,623,112: DEPLOYED AND
CHECKED.

## Check it yourself

From a clean clone at tag `v1.0.0`, with no key and sending nothing. Save the deployer and its
first nonce as `mainnet.json` (the same file is `contracts/deploy/mainnet.json` on main):

```
{"chain_id": 1, "deployer": "0xb5B3caF2A2d9fDBDAb76437fC4AC342D4552c9ee", "nonce": 21,
 "sent": {"ShieldedPool": {"block": 26623094}}}
```

Then:

```
python3 contracts/verifier/yul/build.py --check
python3 contracts/deploy/hashes.py
python3 contracts/deploy/deploy.py --rpc <mainnet rpc> --state mainnet.json --verify --no-stake
```

The last command rebuilds all 20 creation codes from the tree, plans the deployment again from
the deployer and nonce 21, and checks on chain that each address holds exactly the planned
runtime code, that the pool names the planned verifier, Poseidon2 and EntryPoint, and that the
deployed verifier accepts the pinned proof (70,116 bytes) and refuses it under one changed
public word. It prints `DEPLOYED AND CHECKED`.

## The stake

The pool was deployed without the optional EntryPoint stake. Nothing in the pool depends on it:
`pay`, `settle` and a withdrawal by `handleOps` work the same. Public bundlers apply the
mempool rules of ERC-7562, which let an unstaked sender keep fewer operations pending at once;
every gasless withdrawal has the pool as its sender, so under load they wait their turn.
Any account can call `stake()` at any time with 1 ETH; the pool can never unlock it.

## Before this pool

An earlier pool at the T1 set, `0x266F9E0225530F2069c2BeF4F217DEF6f54d154C` (nonce 17 of
the same deployer), remains on chain and is not used by any wallet of
this repository.
