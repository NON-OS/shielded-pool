# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
"""
@title The T1 transfer verifier's DEEP values (generated)
@notice Written by ci/gen_vyper_queries.py. Every claim at z and gz and
        chunk, and every opened trace and composition value, below p; per
        query, DEEP's value a / (x - z) + b / (x - gz) + R, from its rows and
        the claims, for FRI's layer 0; and the claims at z and gz, checked. Offsets are
        t1_merkle.vy's, whose roots bind the rows.
"""

import f3
import t1_consts as C

P: constant(uint256) = 18446744069414584321
M: constant(uint256) = 18446744073709551615
SHIFT: constant(uint256) = 7
G_TRACE: constant(uint256) = 455906449640507599
S3: constant(uint256) = 11250886851934520606
# w^(d 64^t), w of order 2^18, d < 64 for t = 0, 1 and d < 2^6 for t = 2:
# w^e from the three base-64 digits of e.
TBL: constant(uint256[192]) = [1, 9306717745644682924, 12380578893860276750, 17281012580846139006, 6115771955107415310, 12687654034874795207, 12103559344407486379, 9545229478712263999, 17776499369601055404, 6600726831211384266, 14445062887364698470, 10113795093619591961, 8887890778356418594, 742357386438227972, 6993741972983075262, 6243461562242542626, 16207902636198568418, 2256595853584926736, 12476589635029253586, 3473919997582235372, 15893793146607301539, 14547801023392116010, 17394144819286919661, 9871521967515389117, 3736721163568631555, 2450377232595612657, 13611263531302588160, 2618088516567155702, 18380287029711674930, 1322314491510477580, 8896450059169887662, 10588978387823375152, 1532612707718625687, 5347611379376924937, 14657578906487854010, 4551332438677875716, 11843385883086786566, 9650885908679214179, 10623841833520992002, 4770948687875757480, 3333600369887534767, 13378231329662791026, 4341738444423317800, 7428102860801186385, 13419637342411329054, 10575919857144445438, 12389482590940141170, 8187108604538716305, 4070006390860377902, 3074773372225654686, 15288428400168100246, 5623491752533684863, 1443655403569851083, 1497175408492434448, 6906270239259750799, 4768520935846818547, 1735613568137834048, 6741902623141221104, 11079691723890597732, 16154911639713290478, 13607996973628958055, 9948346330258844481, 13131136460550468188, 11317569376173486184, 1, 17492915097719143606, 455906449640507599, 10689527585344587550, 11353340290879379826, 10974926054405199669, 7929139079472734785, 16183393328847243527, 1803076106186727246, 11269704827334556196, 8816101479115663336, 11734520540418511333, 6954937180696424269, 7268991050965080786, 17265430299226314567, 16159632031839892526, 13797081185216407910, 5305946335104800541, 4226351207866543317, 9060710150749164540, 4440654710286119610, 16857776515782462993, 12575777911021027989, 9911176334082456007, 13413385849078745835, 4614624900365733427, 507729239523085166, 6027541398786258401, 6113546424387384073, 5560598344166914554, 238070267178713150, 8160128829169061280, 17870292113338400769, 7064062288245824419, 3755182475706961191, 8899490059687033645, 16505347069079795072, 15394685131369165712, 7652235498811113389, 8430977948648930609, 14430643036723656017, 6123477314712868104, 7907960169056120377, 344532292565681231, 5454617847800030114, 11179163564897949390, 15943337823423308033, 7278166453903751465, 281721071064741919, 15498750236802220867, 18400617802943114059, 9614292125881625041, 6665967936588919331, 3212056938055313712, 8404812978224485596, 1922331621588403112, 10773575572760153082, 9509660359567906370, 13915062534942385413, 1825071948891500245, 4156731661302306550, 1868719290964750033, 11995771582505614226, 6252809993925484067, 1, 549755813888, 70368744161280, 18446744069412487169, 17293822564807737345, 8, 4398046511104, 562949953290240, 18446744069397807105, 9223372032559808513, 64, 35184372088832, 4503599626321920, 18446744069280366593, 18446744052234715141, 512, 281474976710656, 36028797010575360, 18446744068340842497, 18446743931975630881, 4096, 2251799813685248, 288230376084602880, 18446744060824649729, 18446742969902956801, 32768, 18014398509481984, 2305843008676823040, 18446744000695107585, 18446735273321564161, 262144, 144115188075855872, 18446744069414584320, 18446743519658770433, 18446673700670423041, 2097152, 1152921504606846976, 18446744069414584313, 18446739671368073217, 18446181119461294081, 16777216, 9223372036854775808, 18446744069414584257, 18446708885042495489, 18442240469788262401, 134217728, 17179869180, 18446744069414583809, 18446462594437873665, 18410715272404008961, 1073741824, 137438953440, 18446744069414580225, 18444492269600899073, 18158513693329981441, 8589934592, 1099511627520, 18446744069414551553, 18428729670905102337, 16140901060737761281, 68719476736, 8796093020160, 18446744069414322177, 18302628881338728449]
SINV: constant(uint256[2]) = [2635249152773512046, 12421013511830570338]
ONE: constant(uint256) = 1
NL: constant(uint256) = 262144




@external
@view
def deep(proof: Bytes[3545], pos: uint256[23], z: uint256[3], gammas: uint256[180], rows: uint256[207]) -> (uint256[69], uint256[153], uint256[153]):
    tbl: uint256[192] = TBL
    # Bound, here and below: every index below 2^16, every value below p;
    # a sum of at most 110 values below p, or a product of two, never
    # overflows unchecked.
    # The claims canonical; A = sum gamma_i tz_i + sum gamma_(w+j) cz_j and
    # B = sum gamma_i tgz_i: z and gz share the columns' gammas (docs/01, section 1.4).
    a0: uint256 = 0
    a1: uint256 = 0
    a2: uint256 = 0
    b0: uint256 = 0
    b1: uint256 = 0
    b2: uint256 = 0
    u0: uint256 = 0
    u1: uint256 = 0
    u2: uint256 = 0
    tz: uint256[153] = empty(uint256[153])
    tgz: uint256[153] = empty(uint256[153])
    for i: uint256 in range(110):
        t: uint256 = convert(extract32(proof, unsafe_add(C.AT_TRACE_Z, unsafe_mul(24, i))), uint256)
        c0: uint256 = t >> 192
        c1: uint256 = (t >> 128) & M
        c2: uint256 = (t >> 64) & M
        assert c0 < P and c1 < P and c2 < P, "canonical"
        j: uint256 = unsafe_mul(3, i)
        # The claim's gamma: the column's at z and at gz, then the chunk's.
        g: uint256 = j
        if i >= 51:
            g = unsafe_mul(3, unsafe_sub(i, 51))
        # gamma times the claim, inline and unreduced: each coordinate below
        # 2^131, and the 110 of them below 2^138.
        g0: uint256 = gammas[g]
        g1: uint256 = gammas[unsafe_add(g, 1)]
        g2: uint256 = gammas[unsafe_add(g, 2)]
        u0 = unsafe_add(unsafe_mul(g0, c0), unsafe_mul(2, unsafe_add(unsafe_mul(g1, c2), unsafe_mul(g2, c1))))
        u1 = unsafe_add(unsafe_add(unsafe_mul(g0, c1), unsafe_mul(g1, c0)), unsafe_mul(2, unsafe_mul(g2, c2)))
        u2 = unsafe_add(unsafe_add(unsafe_mul(g0, c2), unsafe_mul(g1, c1)), unsafe_mul(g2, c0))
        if i < 51:
            tz[j] = c0
            tz[unsafe_add(j, 1)] = c1
            tz[unsafe_add(j, 2)] = c2
        elif i < 102:
            tgz[unsafe_sub(j, 153)] = c0
            tgz[unsafe_sub(j, 152)] = c1
            tgz[unsafe_sub(j, 151)] = c2
        if i < 51 or i >= 102:
            a0 = unsafe_add(a0, u0)
            a1 = unsafe_add(a1, u1)
            a2 = unsafe_add(a2, u2)
        else:
            b0 = unsafe_add(b0, u0)
            b1 = unsafe_add(b1, u1)
            b2 = unsafe_add(b2, u2)
    a0 = a0 % P
    a1 = a1 % P
    a2 = a2 % P
    b0 = b0 % P
    b1 = b1 % P
    b2 = b2 % P
    # 1 / (x - y) for y = z and gz is adj(x - y) / N(x - y): with d = x - y0,
    # adj = (d^2 - 2 y1 y2, 2 y2^2 + d y1, y1^2 + d y2) and N = d adj0 - 2 (y1
    # adj2 + y2 adj1), nonzero as y is off the domain. The norms invert in
    # one batch over F_p.
    ys: uint256[6] = [z[0], z[1], z[2], unsafe_mul(z[0], G_TRACE) % P, unsafe_mul(z[1], G_TRACE) % P, unsafe_mul(z[2], G_TRACE) % P]
    ns: uint256[46] = empty(uint256[46])
    cs: uint256[138] = empty(uint256[138])
    pre: uint256[46] = empty(uint256[46])
    run: uint256 = 1
    for k: uint256 in range(23):
        p: uint256 = pos[k]
        x: uint256 = unsafe_mul(unsafe_mul(unsafe_mul(SHIFT, tbl[p & 63]) % P, tbl[unsafe_add(64, (p >> 6) & 63)]) % P, tbl[unsafe_add(128, p >> 12)]) % P
        for h: uint256 in range(2):
            y0: uint256 = ys[unsafe_mul(3, h)]
            y1: uint256 = ys[unsafe_add(unsafe_mul(3, h), 1)]
            y2: uint256 = ys[unsafe_add(unsafe_mul(3, h), 2)]
            d: uint256 = unsafe_sub(unsafe_add(x, P), y0) % P
            e0: uint256 = unsafe_sub(unsafe_add(unsafe_mul(d, d) % P, P), unsafe_mul(2, unsafe_mul(y1, y2) % P) % P) % P
            e1: uint256 = unsafe_add(unsafe_mul(2, unsafe_mul(y2, y2) % P), unsafe_mul(d, y1)) % P
            e2: uint256 = unsafe_add(unsafe_mul(y1, y1) % P, unsafe_mul(d, y2)) % P
            n: uint256 = unsafe_sub(unsafe_add(unsafe_mul(d, e0) % P, P), unsafe_mul(2, unsafe_add(unsafe_mul(y1, e2), unsafe_mul(y2, e1)) % P) % P) % P
            i: uint256 = unsafe_add(unsafe_mul(2, k), h)
            ns[i] = n
            pre[i] = run
            run = unsafe_mul(run, n) % P
            cs[unsafe_mul(3, i)] = e0
            cs[unsafe_add(unsafe_mul(3, i), 1)] = e1
            cs[unsafe_add(unsafe_mul(3, i), 2)] = e2
    inv: uint256 = f3.pow_p(run, P - 2)
    for j: uint256 in range(46):
        i: uint256 = unsafe_sub(45, j)
        n: uint256 = ns[i]
        ns[i] = unsafe_mul(pre[i], inv) % P
        inv = unsafe_mul(inv, n) % P
    es: uint256[69] = empty(uint256[69])
    for k: uint256 in range(23):
        # DEEP: (S_z - A) / (x - z) + delta (S_gz - B) / (x - gz) + R,
        # layer 0's value at the query.
        r: uint256 = unsafe_mul(9, k)
        c: uint256 = unsafe_mul(6, k)
        n1: uint256 = ns[unsafe_mul(2, k)]
        n2: uint256 = ns[unsafe_add(unsafe_mul(2, k), 1)]
        e0: uint256 = 0
        e1: uint256 = 0
        e2: uint256 = 0
        e0, e1, e2 = f3.mul3(unsafe_sub(unsafe_add(rows[r], P), a0) % P, unsafe_sub(unsafe_add(rows[unsafe_add(r, 1)], P), a1) % P, unsafe_sub(unsafe_add(rows[unsafe_add(r, 2)], P), a2) % P, unsafe_mul(cs[c], n1) % P, unsafe_mul(cs[unsafe_add(c, 1)], n1) % P, unsafe_mul(cs[unsafe_add(c, 2)], n1) % P)
        u0, u1, u2 = f3.mul3(unsafe_sub(unsafe_add(rows[unsafe_add(r, 3)], P), b0) % P, unsafe_sub(unsafe_add(rows[unsafe_add(r, 4)], P), b1) % P, unsafe_sub(unsafe_add(rows[unsafe_add(r, 5)], P), b2) % P, unsafe_mul(cs[unsafe_add(c, 3)], n2) % P, unsafe_mul(cs[unsafe_add(c, 4)], n2) % P, unsafe_mul(cs[unsafe_add(c, 5)], n2) % P)
        u0, u1, u2 = f3.mul3(u0, u1, u2, gammas[177], gammas[178], gammas[179])
        o: uint256 = unsafe_mul(3, k)
        es[o] = unsafe_add(unsafe_add(e0, u0), rows[unsafe_add(r, 6)]) % P
        es[unsafe_add(o, 1)] = unsafe_add(unsafe_add(e1, u1), rows[unsafe_add(r, 7)]) % P
        es[unsafe_add(o, 2)] = unsafe_add(unsafe_add(e2, u2), rows[unsafe_add(r, 8)]) % P
    return es, tz, tgz
