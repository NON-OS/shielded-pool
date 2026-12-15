# The pool on Ethereum mainnet

| | |
|---|---|
| Pool | [`0xaFd32F7b0E40844257853473602F8Cb6570E21E2`](https://etherscan.io/address/0xaFd32F7b0E40844257853473602F8Cb6570E21E2) |
| Source | this repository at `714ac3c` |
| Verifier | NON-OS/STARKs at `875988c`, the T2 set, 141.4 proven bits over the rounds, 139.5 with the hash |
| EntryPoint | v0.7, `0x0000000071727De22E5E9d8BAf0edAc6f37da032` |
| Deployer | `0xb5B3caF2A2d9fDBDAb76437fC4AC342D4552c9ee`, nonces 44 to 63 |
| Blocks | 26,627,829 to 26,627,896 |
| Gas | 63,884,567 in 20 transactions, 0.00323634 ETH paid |
| Stake | none at the EntryPoint (see below) |

The deployer holds no power over any of these contracts. None of them has an owner, admin,
pause, upgrade or proxy, and none of them can be changed.

## The 20 contracts

| Nonce | Contract | Address | Block | Gas | |
|---|---|---|---|---|---|
| 44 | `T2Merkle` | [`0x310b2Fce941b1fa4e547eC87733223FBE35816EF`](https://etherscan.io/address/0x310b2Fce941b1fa4e547eC87733223FBE35816EF) | 26,627,829 | 4,397,054 | [tx](https://etherscan.io/tx/0x530bb75e6ed38dc8a658d5efe5ddc3109df4687f57605f8a973848e2c5dc9aa8) |
| 45 | `T2Deep` | [`0x7A3429bd0AaCF672d1F9627FcF2f309e2b0E0Df2`](https://etherscan.io/address/0x7A3429bd0AaCF672d1F9627FcF2f309e2b0E0Df2) | 26,627,831 | 4,535,461 | [tx](https://etherscan.io/tx/0x9f255b027ef540eaef9e11ca7da52ed62882f32082b2fb1c35b91d5f756124bc) |
| 46 | `T2Fri` | [`0xb7d80973af0d7259CfCaCDFaDceC2230046A8A56`](https://etherscan.io/address/0xb7d80973af0d7259CfCaCDFaDceC2230046A8A56) | 26,627,848 | 1,869,787 | [tx](https://etherscan.io/tx/0xadede0977167c7d8d1322081a5947846c38e5c8e326aef7b323d0a2f7e4a97fc) |
| 47 | `T2Periodic` | [`0x0157f2a401DECbdAFC973fb7B61FC5947bcEFe90`](https://etherscan.io/address/0x0157f2a401DECbdAFC973fb7B61FC5947bcEFe90) | 26,627,849 | 5,282,663 | [tx](https://etherscan.io/tx/0xd07f679a63da90c8d18683ca62917b0ae2f2789dd538696344abc432e2981949) |
| 48 | `T2Lane0` | [`0x7993b461F054cF37F6CDa557B5956CEE345043A3`](https://etherscan.io/address/0x7993b461F054cF37F6CDa557B5956CEE345043A3) | 26,627,850 | 3,152,182 | [tx](https://etherscan.io/tx/0x75f5dbec2f4934ac181ba9a21296414395f23734b673b0675bb499a1c9c52b51) |
| 49 | `T2Lane1` | [`0xEc0aC4c901A6A941d68EA586Da9359bfF8f3c140`](https://etherscan.io/address/0xEc0aC4c901A6A941d68EA586Da9359bfF8f3c140) | 26,627,854 | 3,163,630 | [tx](https://etherscan.io/tx/0x2b2f7d42318a9a8c713ad86bc9298dbb26be2ddef6e4e423ab2bcd77cb03156a) |
| 50 | `T2Transitions` | [`0xA02747D43D4407E3362e13397592dc0739e4520B`](https://etherscan.io/address/0xA02747D43D4407E3362e13397592dc0739e4520B) | 26,627,856 | 2,662,035 | [tx](https://etherscan.io/tx/0x2860c9d26c78d942df7ab47644404fc3ac02da10a277ea1d6255b4e82bb861aa) |
| 51 | `T2Rules1` | [`0xdd6193a93D29C418F924D4c52c8B935d87761c36`](https://etherscan.io/address/0xdd6193a93D29C418F924D4c52c8B935d87761c36) | 26,627,857 | 4,334,266 | [tx](https://etherscan.io/tx/0x0032ac5f05e49f2e56458575813808b9de7e5444fe570e0bc8a1ffad936c0415) |
| 52 | `T2Rules2` | [`0x3815537c8F54511af3921f2B2Dc31Ccd03dfEbaD`](https://etherscan.io/address/0x3815537c8F54511af3921f2B2Dc31Ccd03dfEbaD) | 26,627,878 | 4,354,997 | [tx](https://etherscan.io/tx/0x4374209461837ff6fb14c35553451440b94972cbd42995312509a9a08470a154) |
| 53 | `T2Rules3` | [`0x9fD64127a62c48C0A9c737F16B28c33b845c6B87`](https://etherscan.io/address/0x9fD64127a62c48C0A9c737F16B28c33b845c6B87) | 26,627,879 | 3,578,199 | [tx](https://etherscan.io/tx/0x436de891dc18a5ab7cb16b35ee538701a86c885dcebf2fc6525cefe502bb8c5f) |
| 54 | `T2Rules4` | [`0x8A45CDB6527D895D0b59D8e6ac97e3277627FbA7`](https://etherscan.io/address/0x8A45CDB6527D895D0b59D8e6ac97e3277627FbA7) | 26,627,880 | 4,475,532 | [tx](https://etherscan.io/tx/0x0cbdf99e2d966c8b9a406d07759bddf0308ecf39b988028890afb3ff00ab1bdf) |
| 55 | `T2Inverses1` | [`0x16aCFa8236f7e3F31F0695D8Dda408Ee13501718`](https://etherscan.io/address/0x16aCFa8236f7e3F31F0695D8Dda408Ee13501718) | 26,627,881 | 4,488,287 | [tx](https://etherscan.io/tx/0xd7e22245c532f83a02a7e370757c81f3481eb0328da69bb8f5b1b840cf6a9a3e) |
| 56 | `T2Inverses2` | [`0xacc6e124cB474f08A43D8067Df56cb9be3625103`](https://etherscan.io/address/0xacc6e124cB474f08A43D8067Df56cb9be3625103) | 26,627,884 | 3,761,960 | [tx](https://etherscan.io/tx/0x87b9e68cfaa8c9b83beabc046d3870967f7d30ab2266b92c3c258dce3080a9a4) |
| 57 | `T2Rest` | [`0x5Aa7ec43A99a890b1fBb6643D9D8256F37294c1c`](https://etherscan.io/address/0x5Aa7ec43A99a890b1fBb6643D9D8256F37294c1c) | 26,627,886 | 3,637,367 | [tx](https://etherscan.io/tx/0xa7ad99139e84351e0dfc201ad91d9b13b31f652333d208c9b1290792612bca45) |
| 58 | `T2Last1` | [`0xafF76e1ba9Fa81227581e28287001652D423Ad07`](https://etherscan.io/address/0xafF76e1ba9Fa81227581e28287001652D423Ad07) | 26,627,887 | 909,695 | [tx](https://etherscan.io/tx/0x1b8c42a3d11883863c389d0b10664ea47a9076c974b3614d34066c51561cbcb4) |
| 59 | `T2Last2` | [`0x0c588AB82f67571Ff5d3C93aa625D2B7803ff336`](https://etherscan.io/address/0x0c588AB82f67571Ff5d3C93aa625D2B7803ff336) | 26,627,892 | 928,722 | [tx](https://etherscan.io/tx/0xf1ea15739db3fa2c8adb74ad71045cb467f0283e2d1e5cd9fe54280848f5e2ad) |
| 60 | `T2VerifierYul` | [`0x1917056E12E6864B514f40D82d3c653c537A652A`](https://etherscan.io/address/0x1917056E12E6864B514f40D82d3c653c537A652A) | 26,627,893 | 1,805,558 | [tx](https://etherscan.io/tx/0x471619d6f74d469900a6d749bb419facff236a215ef969ca9a1f5e8147108cc9) |
| 61 | `entry` | [`0x171be851f1652eCC627DB861daB590aA8a140b4A`](https://etherscan.io/address/0x171be851f1652eCC627DB861daB590aA8a140b4A) | 26,627,894 | 416,308 | [tx](https://etherscan.io/tx/0xbc7e457d26b795fc02ba641765270497e430a2979c57d5c2cdd97f3110340e6e) |
| 62 | `Poseidon2` | [`0xBf260534dDfeE40b146E4962980fBC2CC58c1d3F`](https://etherscan.io/address/0xBf260534dDfeE40b146E4962980fBC2CC58c1d3F) | 26,627,895 | 2,225,686 | [tx](https://etherscan.io/tx/0x444d7b1a20d0d61b7bdc6037db43c912bbd9aa08666cb30f79bf14a4a4714915) |
| 63 | `ShieldedPool` | [`0xaFd32F7b0E40844257853473602F8Cb6570E21E2`](https://etherscan.io/address/0xaFd32F7b0E40844257853473602F8Cb6570E21E2) | 26,627,896 | 3,905,178 | [tx](https://etherscan.io/tx/0xcadc670861180ec87b56f93ca92116d859cd137741f51e45353868268457744d) |

The gas and the blocks are read back from the 20 receipts, each with status 1. Every address
equals `keccak(rlp(deployer, nonce))` for its nonce. `deploy.py --verify --no-stake` printed
`DEPLOYED AND CHECKED` against two providers after the last block.

## Source verification

Verified: Etherscan 19 of 19 source contracts; Sourcify 19 of 19, with a partial runtime match
for `entry` and `ShieldedPool` (the creation code matches exactly; the runtime differs only in
the metadata section, as for the pool before). Poseidon2 is raw bytecode with no source, pinned
by the pool by code hash and checked by `hashes.py` and `--verify`. The check after finality
passed at finalized block 26,627,896 against two providers: DEPLOYED AND CHECKED.

## Check it yourself

From a clean clone of this repository at its latest commit, with no key and sending nothing, with
`contracts/deploy/mainnet.json`, which holds the deployer and its first nonce:

```
python3 contracts/verifier/yul/build.py --check
python3 contracts/deploy/hashes.py
python3 contracts/deploy/deploy.py --rpc <mainnet rpc> --state contracts/deploy/mainnet.json --verify --no-stake
```

The last command rebuilds all 20 creation codes from the tree, plans the deployment again from
the deployer and nonce 44, and checks on chain that each address holds exactly the planned
runtime code, that the pool names the planned verifier, Poseidon2 and EntryPoint, and that the
deployed verifier accepts the pinned proof (70,536 bytes) and refuses it under one changed
public word. It prints `DEPLOYED AND CHECKED`. At `714ac3c` it also asked the pool to hold no
transfer yet, and so aborted once the pool was used; that check now runs only right after a
deployment (NS-06 in [review.md](review.md)). Run read only against mainnet, it printed
`DEPLOYED AND CHECKED` at block 26,630,407.

## First use

On 14 December 2026 the LØNEWOLF wallet ran one full cycle against this pool over Tor, on
camera: two deposits, an insert, two private payments and two withdrawals, in ETH and NOX.
Every receipt has status 1. The run shows that the pool works on mainnet, not a private
withdrawal: its accounts were funded by the deployer in nearby blocks and both withdrawals were
direct `settle` calls paid by the withdrawing account, so the chain links them (NS-04 in
[review.md](review.md)).

| Step | Block | Gas | Fee, ETH | |
|---|---:|---:|---:|---|
| deposit 0.005 ETH | 26,628,473 | 120,838 | 0.00001074 | [tx](https://etherscan.io/tx/0xfd2291f92115f5071f562f8885008367849b3cb9c5c23bdd9979ad9827d27ea4) |
| NOX approve (to the token) | 26,628,485 | 51,080 | 0.00000454 | [tx](https://etherscan.io/tx/0xfdff9abc467d06b4c9b5812195a9ecf0f603adc9be92656b510f746ce744799d) |
| deposit 1,000 NOX | 26,628,488 | 194,456 | 0.00001634 | [tx](https://etherscan.io/tx/0x7df21e899785c0a8662945a96920c0e2aa6aa785395c98138ef69e492e406e9d) |
| insert | 26,628,497 | 3,562,686 | 0.00029518 | [tx](https://etherscan.io/tx/0xaabc4c1997f8f13ac348e90bad838bfbad1511d118bafc4358493209ed7aa7a1) |
| private payment, 0.003 ETH | 26,628,514 | 3,523,373 | 0.00027965 | [tx](https://etherscan.io/tx/0xb4c6bf4dcfecfc178f38b7430568b2f24a036f65465c06f5421a6a41c2acd4b4) |
| private payment, 400 NOX | 26,628,528 | 3,555,193 | 0.00040137 | [tx](https://etherscan.io/tx/0x7a56559630343ca2e822da4dccad402ed20ff55e24e285ac83de71868ea95612) |
| withdrawal, 0.002 ETH | 26,628,556 | 3,599,631 | 0.00031243 | [tx](https://etherscan.io/tx/0xf6d3eff944b3b3f7608fbb61d4432ffb29d25ecaf26396c6e39f02df3ba15c2c) |
| withdrawal, 150 NOX | 26,628,562 | 3,577,285 | 0.00029993 | [tx](https://etherscan.io/tx/0xdab336ed55ac4d7132a7da9785e5b5569e049d46ec5dce6c03b0d4f3a942cbb0) |

Fees: 0.00162018 ETH in all. The five proofs were 69,626 to 71,096 bytes, as the
wallet printed them; the five calls 74,052 to 75,524 bytes of calldata. After the
cycle the pool reads `count()` 5 and `tail()` 2. The gas, fees and call sizes are read back
from the receipts and the calldata of these eight transactions; the proof sizes are those the
wallet printed in the filmed run.

## The stake

The pool was deployed without the optional EntryPoint stake. Nothing in the pool depends on it:
`pay`, `settle` and a withdrawal by `handleOps` work the same. Public bundlers apply the
mempool rules of ERC-7562, which let an unstaked sender keep fewer operations pending at once;
every gasless withdrawal has the pool as its sender, so under load they wait their turn.
Any account can call `stake()` at any time with 1 ETH; the pool can never unlock it.

## Before this pool

The pool before this one, `0x5a9f8258047e7A328A11B324f7B8f990FC6249DF` (nonces 21 to 40, block
26,623,094, tag `v1.0.0`), ran the code before the fixes of 2026-12-13 and 2026-12-14: a gasless
withdrawal copied by another sender could burn its relay, and a token whose balance shrinks in
the pool was not counted. It remains on chain; no wallet of this repository uses it. At the review of December 2026 it
still held 0.0015 ETH and 850 NOX: anyone with notes there should withdraw them with LØNEWOLF
`v1.0.0`, and no one should deposit there (NS-11).

An earlier pool at the T1 set, `0x266F9E0225530F2069c2BeF4F217DEF6f54d154C` (nonce 17 of
the same deployer), remains on chain and is not used by any wallet of
this repository.
