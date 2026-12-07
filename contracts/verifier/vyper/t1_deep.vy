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
G12: constant(uint256) = 17492915097719143606
S3: constant(uint256) = 11250886851934520606
# w^(d 64^t), w of order 2^19, d < 64 for t = 0, 1 and d < 2^7 for t = 2:
# w^e from the three base-64 digits of e.
TBL: constant(uint256[256]) = [1, 18146160046829613826, 9306717745644682924, 7608806113260947493, 12380578893860276750, 4998280027294208343, 17281012580846139006, 8690239928605026353, 6115771955107415310, 1671967565991412557, 12687654034874795207, 5906986447115122413, 12103559344407486379, 876629917895907387, 9545229478712263999, 16260458752643962695, 17776499369601055404, 16087467763231153320, 6600726831211384266, 4165853610676623653, 14445062887364698470, 11166040183459769108, 10113795093619591961, 5325620069248821924, 8887890778356418594, 141526797686318209, 742357386438227972, 5305002462363297880, 6993741972983075262, 14848966309221191382, 6243461562242542626, 5961090861503307177, 16207902636198568418, 14353283827427960514, 2256595853584926736, 9260867847051441864, 12476589635029253586, 12473000289055684462, 3473919997582235372, 12376620553300861914, 15893793146607301539, 9773462493598853871, 14547801023392116010, 3227271811931683428, 17394144819286919661, 2454106569591253503, 9871521967515389117, 15155171500982079855, 3736721163568631555, 11096333375546330622, 2450377232595612657, 15608478352592616120, 13611263531302588160, 12643692492203297811, 2618088516567155702, 7427739150056187330, 18380287029711674930, 2723262740852587166, 1322314491510477580, 11258207739104672325, 8896450059169887662, 993654054413061252, 10588978387823375152, 13399790814817028840, 1, 1532612707718625687, 17492915097719143606, 17438041681765031418, 455906449640507599, 1206500561358145487, 10689527585344587550, 13849926591026981559, 11353340290879379826, 14282915811791550780, 10974926054405199669, 9122192712482883546, 7929139079472734785, 12027568416013557427, 16183393328847243527, 3213938271397808276, 1803076106186727246, 18199395091462198657, 11269704827334556196, 3719849115786648558, 8816101479115663336, 178558417077474531, 11734520540418511333, 16303108404175910229, 6954937180696424269, 10871244069977513187, 7268991050965080786, 8160509177639196242, 17265430299226314567, 15321944861906242845, 16159632031839892526, 14416969040710282630, 13797081185216407910, 12541695210132283685, 5305946335104800541, 12058156892542744739, 4226351207866543317, 13045984396188557918, 9060710150749164540, 7787024390588049430, 4440654710286119610, 1795647164191924098, 16857776515782462993, 1446265204405253615, 12575777911021027989, 14476787347921560594, 9911176334082456007, 9328550069043482858, 13413385849078745835, 1293104827873507039, 4614624900365733427, 2718667237806841515, 507729239523085166, 2713330425988425915, 6027541398786258401, 4309983020985094988, 6113546424387384073, 16312498511397559956, 5560598344166914554, 4271821563534658837, 238070267178713150, 897786837510714454, 8160128829169061280, 14342786951297143517, 1, 17870292113338400769, 549755813888, 1125917086449664, 70368744161280, 2198989700608, 18446744069412487169, 18446744065119551490, 17293822564807737345, 18410715272395620481, 8, 13835128420805115905, 4398046511104, 9007336691597312, 562949953290240, 17591917604864, 18446744069397807105, 18446744035054321673, 9223372032559808513, 18158513693262873601, 64, 562949953421314, 35184372088832, 72058693532778496, 4503599626321920, 140735340838912, 18446744069280366593, 18446743794532483137, 18446744052234715141, 16140901060200898561, 512, 4503599627370512, 281474976710656, 576469548262227968, 36028797010575360, 1125882726711296, 18446744068340842497, 18446741870357774849, 18446743931975630881, 18446744065119682562, 4096, 36028797018964096, 2251799813685248, 4611756386097823744, 288230376084602880, 9007061813690368, 18446744060824649729, 18446726476960108545, 18446742969902956801, 18446744035055370249, 32768, 288230376151712768, 18014398509481984, 562949953421310, 2305843008676823040, 72056494509522944, 18446744000695107585, 18446603329778778113, 18446735273321564161, 18446743794540871745, 262144, 2305843009213702144, 144115188075855872, 4503599627370480, 18446744069414584320, 576451956076183552, 18446743519658770433, 18445618152328134657, 18446673700670423041, 18446741870424883713, 2097152, 4295032831, 1152921504606846976, 36028797018963840, 18446744069414584313, 4611615648609468416, 18446739671368073217, 18437736732722987009, 18446181119461294081, 18446726477496979457, 16777216, 34360262648, 9223372036854775808, 288230376151710720, 18446744069414584257, 18446181119461163007, 18446708885042495489, 18374685375881805825, 18442240469788262401, 18446603334073745409, 134217728, 274882101184, 17179869180, 2305843009213685760, 18446744069414583809, 18442240469787213809, 18446462594437873665, 17870274521152356353, 18410715272404008961, 18445618186687873025, 1073741824, 2199056809472, 137438953440, 4294901759, 18446744069414580225, 18410715272395620225, 18444492269600899073, 13834987683316760577, 18158513693329981441, 18437737007600893953, 8589934592, 17592454475776, 1099511627520, 34359214072, 18446744069414551553, 18158513693262871553, 18428729670905102337, 18446181119461163011, 16140901060737761281, 18374687574905061377, 68719476736, 140739635806208, 8796093020160, 274873712576, 18446744069414322177, 16140901060200882177, 18302628881338728449, 18442240469787213841]
SINV: constant(uint256[2]) = [2635249152773512046, 12421013511830570338]
ONE: constant(uint256) = 1
NL: constant(uint256) = 524288




@external
@view
def deep(proof: Bytes[4313], pos: uint256[23], z: uint256[3], gammas: uint256[180], rows: uint256[207]) -> (uint256[69], uint256[153], uint256[153]):
    tbl: uint256[256] = TBL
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
    ys: uint256[6] = [z[0], z[1], z[2], unsafe_mul(z[0], G12) % P, unsafe_mul(z[1], G12) % P, unsafe_mul(z[2], G12) % P]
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
