# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title The shape of the note tree
@notice The one place the depth of the note tree is set. Every number that
        follows from it is derived here: the subtree index bound, the bound
        on the number of transfers, and the empty root, read from the table of
        zero nodes. The depth is the one of the transfer statement the
        verifier checks (air8 shield::layout::DEPTH); the wallet core takes it
        from there, and its tests hold this value to it.
@dev Constants only: no storage, no code. Vyper folds each use to a literal.
"""

# The height of the note tree: its leaves are 2**DEPTH.
DEPTH: constant(uint256) = 26
# The height of the subtree each transfer inserts: 8 leaves.
SUB_HEIGHT: constant(uint256) = 3
# Subtrees in the tree: every subtree index, and so every transfer count, is
# below it.
INDEX_LIMIT: constant(uint256) = 2 ** (DEPTH - SUB_HEIGHT)
# The reserve: the last eighth of the subtrees (2^20 at depth 26). Once the
# count reaches INDEX_LIMIT - RESERVE, the pool takes no payment and settles
# only withdrawals to an outside account, so the subtrees left serve exits:
# at INDEX_LIMIT nothing settles, and a note unspent then stays there.
RESERVE: constant(uint256) = INDEX_LIMIT // 8
# The entries of ZEROS: heights 0 to ZERO_TOP, the tallest tree it serves.
ZERO_TOP: constant(uint256) = 32
# ZEROS[h], the empty node at height h: the zero leaf [0, 0, 0, 0] at 0, then
# node(z, z) of the height below, Poseidon2 over Goldilocks, width 8, x^7,
# node(l, r) the first four lanes of perm(l || r), each word BE64(l3) ..
# BE64(l0) (NON-OS/STARKs spec/poseidon2, 2320fd7).
ZEROS: constant(bytes32[ZERO_TOP + 1]) = [
    0x0000000000000000000000000000000000000000000000000000000000000000,  # 0
    0x023c96b32c07981ddee0e2ae356628025ff55b96baa2f47b4411ec57c44145f5,  # 1
    0x44ae73bd8dc1c4ac152a6052f7b1e253b18f4d531f4e426a8e69afbff5166c00,  # 2
    0x4ae1a613b2cd89dad0ff20a446a2bef80fe693dc64174c4756caa205ab30c282,  # 3
    0x94837f13171a800fe59c893e5452a023b63611394446ea5d316921e4fb1741ab,  # 4
    0xe30be8f42bd3e959ee17ec1297da3d63561bd994ca346b49b2bf58189e99f949,  # 5
    0xc31bbbcffb720357ab187d61a3444b164ec30cd5ab64e08067046b36b2ccc902,  # 6
    0xc07e3ef45d8a64a4e5f27fdf8354b7250a720a4b4f48333c2267a724b2c5db6a,  # 7
    0x0323617faea652609dbeca5c1416c45c5f37d3cb76a647a92604e536d0c03494,  # 8
    0xccdaed70418918a9eadf5a003de1d9ffbb53fcf2e86a12d6d6ec2a8356c15490,  # 9
    0x1369e596bc70a14cc491f0aceec50d5b1ad715cd125ee8c5df3c02d258dbf909,  # 10
    0xba347be0b93871a545427ee03137e89f05f58c9f8db24d7d33daa8dee672f1e7,  # 11
    0x0ab6ab9db2d8ed4341f10a854e0827088f4e116a5e515b8b727dbd297bca1cad,  # 12
    0x7b13724453f0392175189749e87c7a4b5a15c9bd590aa90508bb66d865bc10fc,  # 13
    0x1898e4ebb364d2dd20f3abdcda315f28201edab272e3432a9577601445da4004,  # 14
    0xa0005ba2f949566d1e6e94036bffccdf562fb706175c0ec2e92909e1e08d459b,  # 15
    0xe21e84210713e960ced1800b1e8a05bc74296c58782bc996f59ca9aa3b6c6080,  # 16
    0x9a0e8ecfc7fcf176bafdac8e6d05829f7c03c2b767447d458df57dec353dddd0,  # 17
    0x866f4b4671a70606608bbc72a99d81e58f50e0b70aef4d1c1c25516b44bf1f39,  # 18
    0xadb70a2b061d564c0ba8bd8c7607d4925ac9209d9f1bfef5daad6a84d2572b8a,  # 19
    0xda299dd3452934a2b50bdfacf3a27acbad7027043e6fa306a63270db3dd34ccf,  # 20
    0x0530a00fdc67d21f72bb6797b8ec39060afc35b67a3dfdb97a6d454c4793998f,  # 21
    0x023ca01abf5ea6d74a467b5228421adb7edcd2ca990eaa1c1dc5ef1233fabe11,  # 22
    0x8388ff631046e0262e20652aacdea4471a650502aca3e087e05ff326aa5f7ff0,  # 23
    0xfcdf4e0277e58b4e827260404833d6f3d98e61344d15acab060ce8d8b1fc19cf,  # 24
    0x471847c3e71262b8dcd4b0349447d8d491a001539e244e835c9b065754c6dfee,  # 25
    0x0a20974d92799973f6cc1400b912444a022bf6f44a35002634d503eccc221251,  # 26
    0xe0c9f132912d0e100d23ea6f53783c0339365cf6e6316b2dfeb940d5846a9a97,  # 27
    0xd0a0fcfb4df77eb34b66c3af7b7e230dce442821287d509b97eb448ec5e04b4c,  # 28
    0xc96a4f01f37ab1ad13e59098f80b3b4392dda011f7da52e53cafa0e4c3901dd8,  # 29
    0x0f4e24d038cabf694dd74ad39d7746124ebb8cfba13385fdbae21420c8004ee1,  # 30
    0x5ac1b06df379d9b1d552991bd19f76785884a4e9848c3bd2ad195f32b8d68248,  # 31
    0x199a78e0a50830836086c538cf06dc58d2af4010fc7b735abf8a09a5d8c129d0,  # 32
]
# The root of the empty tree.
EMPTY_ROOT: constant(bytes32) = ZEROS[DEPTH]
