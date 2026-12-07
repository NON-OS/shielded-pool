# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
"""
@title The T1 transfer verifier's FRI folds (generated)
@notice Written by ci/gen_vyper_queries.py. Every FRI value below p; per query,
        its DEEP value equals layer 0's value and each radix-8 fold the next
        layer's; the last fold is returned for t1_last.vy. Offsets are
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
def fri(layers: Bytes[9584], offs: uint256[96], pos: uint256[23], es: uint256[69], betas: uint256[6]) -> uint256[69]:
    tbl: uint256[256] = TBL
    sinv: uint256[2] = SINV
    # Bound, here and below: every index and offset is below 2^24, every
    # value below p, so no unchecked sum or product of two overflows.
    fs: uint256[69] = empty(uint256[69])
    for k: uint256 in range(23):
        e0: uint256 = es[unsafe_mul(3, k)]
        e1: uint256 = es[unsafe_add(unsafe_mul(3, k), 1)]
        e2: uint256 = es[unsafe_add(unsafe_mul(3, k), 2)]
        p: uint256 = pos[k]
        r0: uint256 = 0
        r1: uint256 = 0
        r2: uint256 = 0
        f0: uint256 = 0
        f1: uint256 = 0
        f2: uint256 = 0
        for l: uint256 in range(2):
            # The region of layer l starts at 4792 l in layers.
            o: uint256 = unsafe_add(unsafe_sub(offs[unsafe_add(unsafe_mul(23, unsafe_add(2, l)), k)], offs[unsafe_add(94, l)]), unsafe_mul(4792, l))
            sh: uint256 = unsafe_sub(16, unsafe_mul(3, l))
            t: uint256 = convert(extract32(layers, unsafe_add(unsafe_add(o, 16), unsafe_mul(24, (p >> sh) & 7))), uint256)
            assert t >> 192 == e0 and (t >> 128) & M == e1 and (t >> 64) & M == e2, "fold"
            # beta over the point of the leaf, s_l w^(i 8^l), by its inverse.
            msk: uint256 = unsafe_sub(ONE << sh, ONE)
            ex: uint256 = unsafe_sub(NL, (p & msk) << unsafe_mul(3, l)) & unsafe_sub(NL, ONE)
            xi: uint256 = unsafe_mul(unsafe_mul(unsafe_mul(sinv[l], tbl[ex & 63]) % P, tbl[unsafe_add(64, (ex >> 6) & 63)]) % P, tbl[unsafe_add(128, ex >> 12)]) % P
            r0 = unsafe_mul(betas[unsafe_mul(3, l)], xi) % P
            r1 = unsafe_mul(betas[unsafe_add(unsafe_mul(3, l), 1)], xi) % P
            r2 = unsafe_mul(betas[unsafe_add(unsafe_mul(3, l), 2)], xi) % P
            w0: uint256 = convert(extract32(layers, unsafe_add(o, 16)), uint256)
            v0: uint256 = (w0 >> 192) & M
            assert v0 < P, "canonical"
            v1: uint256 = (w0 >> 128) & M
            assert v1 < P, "canonical"
            v2: uint256 = (w0 >> 64) & M
            assert v2 < P, "canonical"
            v3: uint256 = (w0 >> 0) & M
            assert v3 < P, "canonical"
            w1: uint256 = convert(extract32(layers, unsafe_add(o, 48)), uint256)
            v4: uint256 = (w1 >> 192) & M
            assert v4 < P, "canonical"
            v5: uint256 = (w1 >> 128) & M
            assert v5 < P, "canonical"
            v6: uint256 = (w1 >> 64) & M
            assert v6 < P, "canonical"
            v7: uint256 = (w1 >> 0) & M
            assert v7 < P, "canonical"
            w2: uint256 = convert(extract32(layers, unsafe_add(o, 80)), uint256)
            v8: uint256 = (w2 >> 192) & M
            assert v8 < P, "canonical"
            v9: uint256 = (w2 >> 128) & M
            assert v9 < P, "canonical"
            v10: uint256 = (w2 >> 64) & M
            assert v10 < P, "canonical"
            v11: uint256 = (w2 >> 0) & M
            assert v11 < P, "canonical"
            w3: uint256 = convert(extract32(layers, unsafe_add(o, 112)), uint256)
            v12: uint256 = (w3 >> 192) & M
            assert v12 < P, "canonical"
            v13: uint256 = (w3 >> 128) & M
            assert v13 < P, "canonical"
            v14: uint256 = (w3 >> 64) & M
            assert v14 < P, "canonical"
            v15: uint256 = (w3 >> 0) & M
            assert v15 < P, "canonical"
            w4: uint256 = convert(extract32(layers, unsafe_add(o, 144)), uint256)
            v16: uint256 = (w4 >> 192) & M
            assert v16 < P, "canonical"
            v17: uint256 = (w4 >> 128) & M
            assert v17 < P, "canonical"
            v18: uint256 = (w4 >> 64) & M
            assert v18 < P, "canonical"
            v19: uint256 = (w4 >> 0) & M
            assert v19 < P, "canonical"
            w5: uint256 = convert(extract32(layers, unsafe_add(o, 176)), uint256)
            v20: uint256 = (w5 >> 192) & M
            assert v20 < P, "canonical"
            v21: uint256 = (w5 >> 128) & M
            assert v21 < P, "canonical"
            v22: uint256 = (w5 >> 64) & M
            assert v22 < P, "canonical"
            v23: uint256 = (w5 >> 0) & M
            assert v23 < P, "canonical"
            q0_ee0: uint256 = unsafe_add(v0, v12)
            q0_ee1: uint256 = unsafe_sub(unsafe_add(v0, 18446744069414584321), v12)
            q0_eo0: uint256 = unsafe_add(v6, v18)
            q0_eo1: uint256 = unsafe_sub(unsafe_add(v6, 18446744069414584321), v18)
            q0_e0: uint256 = unsafe_add(q0_ee0, q0_eo0)
            q0_e2: uint256 = unsafe_sub(unsafe_add(q0_ee0, 36893488138829168642), q0_eo0)
            q0_e1: uint256 = unsafe_add(q0_ee1, (unsafe_mul(q0_eo1, 18446462594437873665) % P))
            q0_e3: uint256 = unsafe_sub(unsafe_add(q0_ee1, 18446744069414584321), (unsafe_mul(q0_eo1, 18446462594437873665) % P))
            q0_oe0: uint256 = unsafe_add(v3, v15)
            q0_oe1: uint256 = unsafe_sub(unsafe_add(v3, 18446744069414584321), v15)
            q0_oo0: uint256 = unsafe_add(v9, v21)
            q0_oo1: uint256 = unsafe_sub(unsafe_add(v9, 18446744069414584321), v21)
            q0_o0: uint256 = unsafe_add(q0_oe0, q0_oo0)
            q0_o2: uint256 = unsafe_sub(unsafe_add(q0_oe0, 36893488138829168642), q0_oo0)
            q0_o1: uint256 = unsafe_add(q0_oe1, (unsafe_mul(q0_oo1, 18446462594437873665) % P))
            q0_o3: uint256 = unsafe_sub(unsafe_add(q0_oe1, 18446744069414584321), (unsafe_mul(q0_oo1, 18446462594437873665) % P))
            q0_0: uint256 = unsafe_add(q0_e0, q0_o0)
            q0_4: uint256 = unsafe_sub(unsafe_add(q0_e0, 73786976277658337284), q0_o0)
            q0_1: uint256 = unsafe_add(q0_e1, (unsafe_mul(q0_o1, 1099511627520) % P))
            q0_5: uint256 = unsafe_sub(unsafe_add(q0_e1, 18446744069414584321), (unsafe_mul(q0_o1, 1099511627520) % P))
            q0_2: uint256 = unsafe_add(q0_e2, (unsafe_mul(q0_o2, 18446462594437873665) % P))
            q0_6: uint256 = unsafe_sub(unsafe_add(q0_e2, 18446744069414584321), (unsafe_mul(q0_o2, 18446462594437873665) % P))
            q0_3: uint256 = unsafe_add(q0_e3, (unsafe_mul(q0_o3, 16777216) % P))
            q0_7: uint256 = unsafe_sub(unsafe_add(q0_e3, 18446744069414584321), (unsafe_mul(q0_o3, 16777216) % P))
            q1_ee0: uint256 = unsafe_add(v1, v13)
            q1_ee1: uint256 = unsafe_sub(unsafe_add(v1, 18446744069414584321), v13)
            q1_eo0: uint256 = unsafe_add(v7, v19)
            q1_eo1: uint256 = unsafe_sub(unsafe_add(v7, 18446744069414584321), v19)
            q1_e0: uint256 = unsafe_add(q1_ee0, q1_eo0)
            q1_e2: uint256 = unsafe_sub(unsafe_add(q1_ee0, 36893488138829168642), q1_eo0)
            q1_e1: uint256 = unsafe_add(q1_ee1, (unsafe_mul(q1_eo1, 18446462594437873665) % P))
            q1_e3: uint256 = unsafe_sub(unsafe_add(q1_ee1, 18446744069414584321), (unsafe_mul(q1_eo1, 18446462594437873665) % P))
            q1_oe0: uint256 = unsafe_add(v4, v16)
            q1_oe1: uint256 = unsafe_sub(unsafe_add(v4, 18446744069414584321), v16)
            q1_oo0: uint256 = unsafe_add(v10, v22)
            q1_oo1: uint256 = unsafe_sub(unsafe_add(v10, 18446744069414584321), v22)
            q1_o0: uint256 = unsafe_add(q1_oe0, q1_oo0)
            q1_o2: uint256 = unsafe_sub(unsafe_add(q1_oe0, 36893488138829168642), q1_oo0)
            q1_o1: uint256 = unsafe_add(q1_oe1, (unsafe_mul(q1_oo1, 18446462594437873665) % P))
            q1_o3: uint256 = unsafe_sub(unsafe_add(q1_oe1, 18446744069414584321), (unsafe_mul(q1_oo1, 18446462594437873665) % P))
            q1_0: uint256 = unsafe_add(q1_e0, q1_o0)
            q1_4: uint256 = unsafe_sub(unsafe_add(q1_e0, 73786976277658337284), q1_o0)
            q1_1: uint256 = unsafe_add(q1_e1, (unsafe_mul(q1_o1, 1099511627520) % P))
            q1_5: uint256 = unsafe_sub(unsafe_add(q1_e1, 18446744069414584321), (unsafe_mul(q1_o1, 1099511627520) % P))
            q1_2: uint256 = unsafe_add(q1_e2, (unsafe_mul(q1_o2, 18446462594437873665) % P))
            q1_6: uint256 = unsafe_sub(unsafe_add(q1_e2, 18446744069414584321), (unsafe_mul(q1_o2, 18446462594437873665) % P))
            q1_3: uint256 = unsafe_add(q1_e3, (unsafe_mul(q1_o3, 16777216) % P))
            q1_7: uint256 = unsafe_sub(unsafe_add(q1_e3, 18446744069414584321), (unsafe_mul(q1_o3, 16777216) % P))
            q2_ee0: uint256 = unsafe_add(v2, v14)
            q2_ee1: uint256 = unsafe_sub(unsafe_add(v2, 18446744069414584321), v14)
            q2_eo0: uint256 = unsafe_add(v8, v20)
            q2_eo1: uint256 = unsafe_sub(unsafe_add(v8, 18446744069414584321), v20)
            q2_e0: uint256 = unsafe_add(q2_ee0, q2_eo0)
            q2_e2: uint256 = unsafe_sub(unsafe_add(q2_ee0, 36893488138829168642), q2_eo0)
            q2_e1: uint256 = unsafe_add(q2_ee1, (unsafe_mul(q2_eo1, 18446462594437873665) % P))
            q2_e3: uint256 = unsafe_sub(unsafe_add(q2_ee1, 18446744069414584321), (unsafe_mul(q2_eo1, 18446462594437873665) % P))
            q2_oe0: uint256 = unsafe_add(v5, v17)
            q2_oe1: uint256 = unsafe_sub(unsafe_add(v5, 18446744069414584321), v17)
            q2_oo0: uint256 = unsafe_add(v11, v23)
            q2_oo1: uint256 = unsafe_sub(unsafe_add(v11, 18446744069414584321), v23)
            q2_o0: uint256 = unsafe_add(q2_oe0, q2_oo0)
            q2_o2: uint256 = unsafe_sub(unsafe_add(q2_oe0, 36893488138829168642), q2_oo0)
            q2_o1: uint256 = unsafe_add(q2_oe1, (unsafe_mul(q2_oo1, 18446462594437873665) % P))
            q2_o3: uint256 = unsafe_sub(unsafe_add(q2_oe1, 18446744069414584321), (unsafe_mul(q2_oo1, 18446462594437873665) % P))
            q2_0: uint256 = unsafe_add(q2_e0, q2_o0)
            q2_4: uint256 = unsafe_sub(unsafe_add(q2_e0, 73786976277658337284), q2_o0)
            q2_1: uint256 = unsafe_add(q2_e1, (unsafe_mul(q2_o1, 1099511627520) % P))
            q2_5: uint256 = unsafe_sub(unsafe_add(q2_e1, 18446744069414584321), (unsafe_mul(q2_o1, 1099511627520) % P))
            q2_2: uint256 = unsafe_add(q2_e2, (unsafe_mul(q2_o2, 18446462594437873665) % P))
            q2_6: uint256 = unsafe_sub(unsafe_add(q2_e2, 18446744069414584321), (unsafe_mul(q2_o2, 18446462594437873665) % P))
            q2_3: uint256 = unsafe_add(q2_e3, (unsafe_mul(q2_o3, 16777216) % P))
            q2_7: uint256 = unsafe_sub(unsafe_add(q2_e3, 18446744069414584321), (unsafe_mul(q2_o3, 16777216) % P))
            f0 = q0_7
            f1 = q1_7
            f2 = q2_7
            h6_0: uint256 = unsafe_add(unsafe_mul(f0, r0), unsafe_mul(2, unsafe_add(unsafe_mul(f1, r2), unsafe_mul(f2, r1)))) % P
            h6_1: uint256 = unsafe_add(unsafe_add(unsafe_mul(f0, r1), unsafe_mul(f1, r0)), unsafe_mul(2, unsafe_mul(f2, r2))) % P
            h6_2: uint256 = unsafe_add(unsafe_add(unsafe_mul(f0, r2), unsafe_mul(f1, r1)), unsafe_mul(f2, r0)) % P
            f0 = unsafe_add(h6_0, q0_6)
            f1 = unsafe_add(h6_1, q1_6)
            f2 = unsafe_add(h6_2, q2_6)
            h5_0: uint256 = unsafe_add(unsafe_mul(f0, r0), unsafe_mul(2, unsafe_add(unsafe_mul(f1, r2), unsafe_mul(f2, r1)))) % P
            h5_1: uint256 = unsafe_add(unsafe_add(unsafe_mul(f0, r1), unsafe_mul(f1, r0)), unsafe_mul(2, unsafe_mul(f2, r2))) % P
            h5_2: uint256 = unsafe_add(unsafe_add(unsafe_mul(f0, r2), unsafe_mul(f1, r1)), unsafe_mul(f2, r0)) % P
            f0 = unsafe_add(h5_0, q0_5)
            f1 = unsafe_add(h5_1, q1_5)
            f2 = unsafe_add(h5_2, q2_5)
            h4_0: uint256 = unsafe_add(unsafe_mul(f0, r0), unsafe_mul(2, unsafe_add(unsafe_mul(f1, r2), unsafe_mul(f2, r1)))) % P
            h4_1: uint256 = unsafe_add(unsafe_add(unsafe_mul(f0, r1), unsafe_mul(f1, r0)), unsafe_mul(2, unsafe_mul(f2, r2))) % P
            h4_2: uint256 = unsafe_add(unsafe_add(unsafe_mul(f0, r2), unsafe_mul(f1, r1)), unsafe_mul(f2, r0)) % P
            f0 = unsafe_add(h4_0, q0_4)
            f1 = unsafe_add(h4_1, q1_4)
            f2 = unsafe_add(h4_2, q2_4)
            h3_0: uint256 = unsafe_add(unsafe_mul(f0, r0), unsafe_mul(2, unsafe_add(unsafe_mul(f1, r2), unsafe_mul(f2, r1)))) % P
            h3_1: uint256 = unsafe_add(unsafe_add(unsafe_mul(f0, r1), unsafe_mul(f1, r0)), unsafe_mul(2, unsafe_mul(f2, r2))) % P
            h3_2: uint256 = unsafe_add(unsafe_add(unsafe_mul(f0, r2), unsafe_mul(f1, r1)), unsafe_mul(f2, r0)) % P
            f0 = unsafe_add(h3_0, q0_3)
            f1 = unsafe_add(h3_1, q1_3)
            f2 = unsafe_add(h3_2, q2_3)
            h2_0: uint256 = unsafe_add(unsafe_mul(f0, r0), unsafe_mul(2, unsafe_add(unsafe_mul(f1, r2), unsafe_mul(f2, r1)))) % P
            h2_1: uint256 = unsafe_add(unsafe_add(unsafe_mul(f0, r1), unsafe_mul(f1, r0)), unsafe_mul(2, unsafe_mul(f2, r2))) % P
            h2_2: uint256 = unsafe_add(unsafe_add(unsafe_mul(f0, r2), unsafe_mul(f1, r1)), unsafe_mul(f2, r0)) % P
            f0 = unsafe_add(h2_0, q0_2)
            f1 = unsafe_add(h2_1, q1_2)
            f2 = unsafe_add(h2_2, q2_2)
            h1_0: uint256 = unsafe_add(unsafe_mul(f0, r0), unsafe_mul(2, unsafe_add(unsafe_mul(f1, r2), unsafe_mul(f2, r1)))) % P
            h1_1: uint256 = unsafe_add(unsafe_add(unsafe_mul(f0, r1), unsafe_mul(f1, r0)), unsafe_mul(2, unsafe_mul(f2, r2))) % P
            h1_2: uint256 = unsafe_add(unsafe_add(unsafe_mul(f0, r2), unsafe_mul(f1, r1)), unsafe_mul(f2, r0)) % P
            f0 = unsafe_add(h1_0, q0_1)
            f1 = unsafe_add(h1_1, q1_1)
            f2 = unsafe_add(h1_2, q2_1)
            h0_0: uint256 = unsafe_add(unsafe_mul(f0, r0), unsafe_mul(2, unsafe_add(unsafe_mul(f1, r2), unsafe_mul(f2, r1)))) % P
            h0_1: uint256 = unsafe_add(unsafe_add(unsafe_mul(f0, r1), unsafe_mul(f1, r0)), unsafe_mul(2, unsafe_mul(f2, r2))) % P
            h0_2: uint256 = unsafe_add(unsafe_add(unsafe_mul(f0, r2), unsafe_mul(f1, r1)), unsafe_mul(f2, r0)) % P
            f0 = unsafe_add(h0_0, q0_0)
            f1 = unsafe_add(h0_1, q1_0)
            f2 = unsafe_add(h0_2, q2_0)
            f0 = unsafe_mul(f0, 16140901060737761281) % P
            f1 = unsafe_mul(f1, 16140901060737761281) % P
            f2 = unsafe_mul(f2, 16140901060737761281) % P
            e0 = f0
            e1 = f1
            e2 = f2
        fs[unsafe_mul(3, k)] = e0
        fs[unsafe_add(unsafe_mul(3, k), 1)] = e1
        fs[unsafe_add(unsafe_mul(3, k), 2)] = e2
    return fs
