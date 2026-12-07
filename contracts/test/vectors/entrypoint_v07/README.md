# ERC-4337 EntryPoint v0.7, runtime code

`runtime.hex` is the runtime code of the canonical EntryPoint v0.7 at
`0x0000000071727De22E5E9d8BAf0edAc6f37da032` on Ethereum mainnet, read with `eth_getCode` at
block 26574529. Its keccak256 is
`0x8db5ff695839d655407cc8490bb7a5d82337a86a6b39c3f0258aa6c3b582fc58`, the code hash the pool pins
at construction (`ENTRY_POINT` in `contracts/src/ShieldedPool.vy`). The tests install it at the
same address on the local EVM, so every ERC-4337 test runs against the exact code of the
deployed EntryPoint. The source is eth-infinitism/account-abstraction v0.7.0, GPL-3.0.
