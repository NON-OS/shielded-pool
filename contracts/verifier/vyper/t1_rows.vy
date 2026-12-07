# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
"""
@title The T1 transfer verifier's row sums (generated)
@notice Written by ci/gen_vyper_queries.py. Per query, its trace row's
        sums against the gammas of z and of gz, plus its composition chunks'
        against theirs, and its last column R; every value below p. Offsets are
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
def rows(trace: Bytes[9760], comp: Bytes[5344], offs: uint256[96], gammas: uint256[180]) -> uint256[207]:
    out: uint256[207] = empty(uint256[207])
    for k: uint256 in range(23):
        x0: uint256 = 0
        x1: uint256 = 0
        x2: uint256 = 0
        o: uint256 = unsafe_sub(offs[k], offs[92])
        r: uint256 = unsafe_mul(9, k)
        # Bound: 51 products below 2^128 each: sums below 2^134.
        w0: uint256 = convert(extract32(trace, unsafe_add(o, 16)), uint256)
        v0: uint256 = (w0 >> 192) & M
        assert v0 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[0], v0))
        x1 = unsafe_add(x1, unsafe_mul(gammas[1], v0))
        x2 = unsafe_add(x2, unsafe_mul(gammas[2], v0))
        v1: uint256 = (w0 >> 128) & M
        assert v1 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[3], v1))
        x1 = unsafe_add(x1, unsafe_mul(gammas[4], v1))
        x2 = unsafe_add(x2, unsafe_mul(gammas[5], v1))
        v2: uint256 = (w0 >> 64) & M
        assert v2 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[6], v2))
        x1 = unsafe_add(x1, unsafe_mul(gammas[7], v2))
        x2 = unsafe_add(x2, unsafe_mul(gammas[8], v2))
        v3: uint256 = (w0 >> 0) & M
        assert v3 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[9], v3))
        x1 = unsafe_add(x1, unsafe_mul(gammas[10], v3))
        x2 = unsafe_add(x2, unsafe_mul(gammas[11], v3))
        w1: uint256 = convert(extract32(trace, unsafe_add(o, 48)), uint256)
        v4: uint256 = (w1 >> 192) & M
        assert v4 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[12], v4))
        x1 = unsafe_add(x1, unsafe_mul(gammas[13], v4))
        x2 = unsafe_add(x2, unsafe_mul(gammas[14], v4))
        v5: uint256 = (w1 >> 128) & M
        assert v5 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[15], v5))
        x1 = unsafe_add(x1, unsafe_mul(gammas[16], v5))
        x2 = unsafe_add(x2, unsafe_mul(gammas[17], v5))
        v6: uint256 = (w1 >> 64) & M
        assert v6 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[18], v6))
        x1 = unsafe_add(x1, unsafe_mul(gammas[19], v6))
        x2 = unsafe_add(x2, unsafe_mul(gammas[20], v6))
        v7: uint256 = (w1 >> 0) & M
        assert v7 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[21], v7))
        x1 = unsafe_add(x1, unsafe_mul(gammas[22], v7))
        x2 = unsafe_add(x2, unsafe_mul(gammas[23], v7))
        w2: uint256 = convert(extract32(trace, unsafe_add(o, 80)), uint256)
        v8: uint256 = (w2 >> 192) & M
        assert v8 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[24], v8))
        x1 = unsafe_add(x1, unsafe_mul(gammas[25], v8))
        x2 = unsafe_add(x2, unsafe_mul(gammas[26], v8))
        v9: uint256 = (w2 >> 128) & M
        assert v9 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[27], v9))
        x1 = unsafe_add(x1, unsafe_mul(gammas[28], v9))
        x2 = unsafe_add(x2, unsafe_mul(gammas[29], v9))
        v10: uint256 = (w2 >> 64) & M
        assert v10 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[30], v10))
        x1 = unsafe_add(x1, unsafe_mul(gammas[31], v10))
        x2 = unsafe_add(x2, unsafe_mul(gammas[32], v10))
        v11: uint256 = (w2 >> 0) & M
        assert v11 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[33], v11))
        x1 = unsafe_add(x1, unsafe_mul(gammas[34], v11))
        x2 = unsafe_add(x2, unsafe_mul(gammas[35], v11))
        w3: uint256 = convert(extract32(trace, unsafe_add(o, 112)), uint256)
        v12: uint256 = (w3 >> 192) & M
        assert v12 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[36], v12))
        x1 = unsafe_add(x1, unsafe_mul(gammas[37], v12))
        x2 = unsafe_add(x2, unsafe_mul(gammas[38], v12))
        v13: uint256 = (w3 >> 128) & M
        assert v13 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[39], v13))
        x1 = unsafe_add(x1, unsafe_mul(gammas[40], v13))
        x2 = unsafe_add(x2, unsafe_mul(gammas[41], v13))
        v14: uint256 = (w3 >> 64) & M
        assert v14 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[42], v14))
        x1 = unsafe_add(x1, unsafe_mul(gammas[43], v14))
        x2 = unsafe_add(x2, unsafe_mul(gammas[44], v14))
        v15: uint256 = (w3 >> 0) & M
        assert v15 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[45], v15))
        x1 = unsafe_add(x1, unsafe_mul(gammas[46], v15))
        x2 = unsafe_add(x2, unsafe_mul(gammas[47], v15))
        w4: uint256 = convert(extract32(trace, unsafe_add(o, 144)), uint256)
        v16: uint256 = (w4 >> 192) & M
        assert v16 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[48], v16))
        x1 = unsafe_add(x1, unsafe_mul(gammas[49], v16))
        x2 = unsafe_add(x2, unsafe_mul(gammas[50], v16))
        v17: uint256 = (w4 >> 128) & M
        assert v17 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[51], v17))
        x1 = unsafe_add(x1, unsafe_mul(gammas[52], v17))
        x2 = unsafe_add(x2, unsafe_mul(gammas[53], v17))
        v18: uint256 = (w4 >> 64) & M
        assert v18 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[54], v18))
        x1 = unsafe_add(x1, unsafe_mul(gammas[55], v18))
        x2 = unsafe_add(x2, unsafe_mul(gammas[56], v18))
        v19: uint256 = (w4 >> 0) & M
        assert v19 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[57], v19))
        x1 = unsafe_add(x1, unsafe_mul(gammas[58], v19))
        x2 = unsafe_add(x2, unsafe_mul(gammas[59], v19))
        w5: uint256 = convert(extract32(trace, unsafe_add(o, 176)), uint256)
        v20: uint256 = (w5 >> 192) & M
        assert v20 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[60], v20))
        x1 = unsafe_add(x1, unsafe_mul(gammas[61], v20))
        x2 = unsafe_add(x2, unsafe_mul(gammas[62], v20))
        v21: uint256 = (w5 >> 128) & M
        assert v21 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[63], v21))
        x1 = unsafe_add(x1, unsafe_mul(gammas[64], v21))
        x2 = unsafe_add(x2, unsafe_mul(gammas[65], v21))
        v22: uint256 = (w5 >> 64) & M
        assert v22 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[66], v22))
        x1 = unsafe_add(x1, unsafe_mul(gammas[67], v22))
        x2 = unsafe_add(x2, unsafe_mul(gammas[68], v22))
        v23: uint256 = (w5 >> 0) & M
        assert v23 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[69], v23))
        x1 = unsafe_add(x1, unsafe_mul(gammas[70], v23))
        x2 = unsafe_add(x2, unsafe_mul(gammas[71], v23))
        w6: uint256 = convert(extract32(trace, unsafe_add(o, 208)), uint256)
        v24: uint256 = (w6 >> 192) & M
        assert v24 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[72], v24))
        x1 = unsafe_add(x1, unsafe_mul(gammas[73], v24))
        x2 = unsafe_add(x2, unsafe_mul(gammas[74], v24))
        v25: uint256 = (w6 >> 128) & M
        assert v25 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[75], v25))
        x1 = unsafe_add(x1, unsafe_mul(gammas[76], v25))
        x2 = unsafe_add(x2, unsafe_mul(gammas[77], v25))
        v26: uint256 = (w6 >> 64) & M
        assert v26 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[78], v26))
        x1 = unsafe_add(x1, unsafe_mul(gammas[79], v26))
        x2 = unsafe_add(x2, unsafe_mul(gammas[80], v26))
        v27: uint256 = (w6 >> 0) & M
        assert v27 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[81], v27))
        x1 = unsafe_add(x1, unsafe_mul(gammas[82], v27))
        x2 = unsafe_add(x2, unsafe_mul(gammas[83], v27))
        w7: uint256 = convert(extract32(trace, unsafe_add(o, 240)), uint256)
        v28: uint256 = (w7 >> 192) & M
        assert v28 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[84], v28))
        x1 = unsafe_add(x1, unsafe_mul(gammas[85], v28))
        x2 = unsafe_add(x2, unsafe_mul(gammas[86], v28))
        v29: uint256 = (w7 >> 128) & M
        assert v29 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[87], v29))
        x1 = unsafe_add(x1, unsafe_mul(gammas[88], v29))
        x2 = unsafe_add(x2, unsafe_mul(gammas[89], v29))
        v30: uint256 = (w7 >> 64) & M
        assert v30 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[90], v30))
        x1 = unsafe_add(x1, unsafe_mul(gammas[91], v30))
        x2 = unsafe_add(x2, unsafe_mul(gammas[92], v30))
        v31: uint256 = (w7 >> 0) & M
        assert v31 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[93], v31))
        x1 = unsafe_add(x1, unsafe_mul(gammas[94], v31))
        x2 = unsafe_add(x2, unsafe_mul(gammas[95], v31))
        w8: uint256 = convert(extract32(trace, unsafe_add(o, 272)), uint256)
        v32: uint256 = (w8 >> 192) & M
        assert v32 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[96], v32))
        x1 = unsafe_add(x1, unsafe_mul(gammas[97], v32))
        x2 = unsafe_add(x2, unsafe_mul(gammas[98], v32))
        v33: uint256 = (w8 >> 128) & M
        assert v33 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[99], v33))
        x1 = unsafe_add(x1, unsafe_mul(gammas[100], v33))
        x2 = unsafe_add(x2, unsafe_mul(gammas[101], v33))
        v34: uint256 = (w8 >> 64) & M
        assert v34 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[102], v34))
        x1 = unsafe_add(x1, unsafe_mul(gammas[103], v34))
        x2 = unsafe_add(x2, unsafe_mul(gammas[104], v34))
        v35: uint256 = (w8 >> 0) & M
        assert v35 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[105], v35))
        x1 = unsafe_add(x1, unsafe_mul(gammas[106], v35))
        x2 = unsafe_add(x2, unsafe_mul(gammas[107], v35))
        w9: uint256 = convert(extract32(trace, unsafe_add(o, 304)), uint256)
        v36: uint256 = (w9 >> 192) & M
        assert v36 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[108], v36))
        x1 = unsafe_add(x1, unsafe_mul(gammas[109], v36))
        x2 = unsafe_add(x2, unsafe_mul(gammas[110], v36))
        v37: uint256 = (w9 >> 128) & M
        assert v37 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[111], v37))
        x1 = unsafe_add(x1, unsafe_mul(gammas[112], v37))
        x2 = unsafe_add(x2, unsafe_mul(gammas[113], v37))
        v38: uint256 = (w9 >> 64) & M
        assert v38 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[114], v38))
        x1 = unsafe_add(x1, unsafe_mul(gammas[115], v38))
        x2 = unsafe_add(x2, unsafe_mul(gammas[116], v38))
        v39: uint256 = (w9 >> 0) & M
        assert v39 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[117], v39))
        x1 = unsafe_add(x1, unsafe_mul(gammas[118], v39))
        x2 = unsafe_add(x2, unsafe_mul(gammas[119], v39))
        w10: uint256 = convert(extract32(trace, unsafe_add(o, 336)), uint256)
        v40: uint256 = (w10 >> 192) & M
        assert v40 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[120], v40))
        x1 = unsafe_add(x1, unsafe_mul(gammas[121], v40))
        x2 = unsafe_add(x2, unsafe_mul(gammas[122], v40))
        v41: uint256 = (w10 >> 128) & M
        assert v41 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[123], v41))
        x1 = unsafe_add(x1, unsafe_mul(gammas[124], v41))
        x2 = unsafe_add(x2, unsafe_mul(gammas[125], v41))
        v42: uint256 = (w10 >> 64) & M
        assert v42 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[126], v42))
        x1 = unsafe_add(x1, unsafe_mul(gammas[127], v42))
        x2 = unsafe_add(x2, unsafe_mul(gammas[128], v42))
        v43: uint256 = (w10 >> 0) & M
        assert v43 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[129], v43))
        x1 = unsafe_add(x1, unsafe_mul(gammas[130], v43))
        x2 = unsafe_add(x2, unsafe_mul(gammas[131], v43))
        w11: uint256 = convert(extract32(trace, unsafe_add(o, 368)), uint256)
        v44: uint256 = (w11 >> 192) & M
        assert v44 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[132], v44))
        x1 = unsafe_add(x1, unsafe_mul(gammas[133], v44))
        x2 = unsafe_add(x2, unsafe_mul(gammas[134], v44))
        v45: uint256 = (w11 >> 128) & M
        assert v45 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[135], v45))
        x1 = unsafe_add(x1, unsafe_mul(gammas[136], v45))
        x2 = unsafe_add(x2, unsafe_mul(gammas[137], v45))
        v46: uint256 = (w11 >> 64) & M
        assert v46 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[138], v46))
        x1 = unsafe_add(x1, unsafe_mul(gammas[139], v46))
        x2 = unsafe_add(x2, unsafe_mul(gammas[140], v46))
        v47: uint256 = (w11 >> 0) & M
        assert v47 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[141], v47))
        x1 = unsafe_add(x1, unsafe_mul(gammas[142], v47))
        x2 = unsafe_add(x2, unsafe_mul(gammas[143], v47))
        w12: uint256 = convert(extract32(trace, unsafe_add(o, 400)), uint256)
        v48: uint256 = (w12 >> 192) & M
        assert v48 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[144], v48))
        x1 = unsafe_add(x1, unsafe_mul(gammas[145], v48))
        x2 = unsafe_add(x2, unsafe_mul(gammas[146], v48))
        v49: uint256 = (w12 >> 128) & M
        assert v49 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[147], v49))
        x1 = unsafe_add(x1, unsafe_mul(gammas[148], v49))
        x2 = unsafe_add(x2, unsafe_mul(gammas[149], v49))
        v50: uint256 = (w12 >> 64) & M
        assert v50 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_mul(gammas[150], v50))
        x1 = unsafe_add(x1, unsafe_mul(gammas[151], v50))
        x2 = unsafe_add(x2, unsafe_mul(gammas[152], v50))
        y0: uint256 = x0
        y1: uint256 = x1
        y2: uint256 = x2
        o = unsafe_sub(offs[unsafe_add(23, k)], offs[93])
        h0: uint256 = convert(extract32(comp, unsafe_add(o, 16)), uint256)
        c0: uint256 = (h0 >> 192) & M
        assert c0 < P, "canonical"
        c1: uint256 = (h0 >> 128) & M
        assert c1 < P, "canonical"
        c2: uint256 = (h0 >> 64) & M
        assert c2 < P, "canonical"
        c3: uint256 = (h0 >> 0) & M
        assert c3 < P, "canonical"
        h1: uint256 = convert(extract32(comp, unsafe_add(o, 48)), uint256)
        c4: uint256 = (h1 >> 192) & M
        assert c4 < P, "canonical"
        c5: uint256 = (h1 >> 128) & M
        assert c5 < P, "canonical"
        c6: uint256 = (h1 >> 64) & M
        assert c6 < P, "canonical"
        c7: uint256 = (h1 >> 0) & M
        assert c7 < P, "canonical"
        h2: uint256 = convert(extract32(comp, unsafe_add(o, 80)), uint256)
        c8: uint256 = (h2 >> 192) & M
        assert c8 < P, "canonical"
        c9: uint256 = (h2 >> 128) & M
        assert c9 < P, "canonical"
        c10: uint256 = (h2 >> 64) & M
        assert c10 < P, "canonical"
        c11: uint256 = (h2 >> 0) & M
        assert c11 < P, "canonical"
        h3: uint256 = convert(extract32(comp, unsafe_add(o, 112)), uint256)
        c12: uint256 = (h3 >> 192) & M
        assert c12 < P, "canonical"
        c13: uint256 = (h3 >> 128) & M
        assert c13 < P, "canonical"
        c14: uint256 = (h3 >> 64) & M
        assert c14 < P, "canonical"
        c15: uint256 = (h3 >> 0) & M
        assert c15 < P, "canonical"
        h4: uint256 = convert(extract32(comp, unsafe_add(o, 144)), uint256)
        c16: uint256 = (h4 >> 192) & M
        assert c16 < P, "canonical"
        c17: uint256 = (h4 >> 128) & M
        assert c17 < P, "canonical"
        c18: uint256 = (h4 >> 64) & M
        assert c18 < P, "canonical"
        c19: uint256 = (h4 >> 0) & M
        assert c19 < P, "canonical"
        h5: uint256 = convert(extract32(comp, unsafe_add(o, 176)), uint256)
        c20: uint256 = (h5 >> 192) & M
        assert c20 < P, "canonical"
        c21: uint256 = (h5 >> 128) & M
        assert c21 < P, "canonical"
        c22: uint256 = (h5 >> 64) & M
        assert c22 < P, "canonical"
        c23: uint256 = (h5 >> 0) & M
        assert c23 < P, "canonical"
        h6: uint256 = convert(extract32(comp, unsafe_add(o, 208)), uint256)
        c24: uint256 = (h6 >> 192) & M
        assert c24 < P, "canonical"
        c25: uint256 = (h6 >> 128) & M
        assert c25 < P, "canonical"
        c26: uint256 = (h6 >> 64) & M
        assert c26 < P, "canonical"
        x0 = unsafe_add(x0, unsafe_add(unsafe_mul(gammas[153], c0), unsafe_mul(2, unsafe_add(unsafe_mul(gammas[154], c2), unsafe_mul(gammas[155], c1)))))
        x1 = unsafe_add(x1, unsafe_add(unsafe_add(unsafe_mul(gammas[153], c1), unsafe_mul(gammas[154], c0)), unsafe_mul(2, unsafe_mul(gammas[155], c2))))
        x2 = unsafe_add(x2, unsafe_add(unsafe_add(unsafe_mul(gammas[153], c2), unsafe_mul(gammas[154], c1)), unsafe_mul(gammas[155], c0)))
        x0 = unsafe_add(x0, unsafe_add(unsafe_mul(gammas[156], c3), unsafe_mul(2, unsafe_add(unsafe_mul(gammas[157], c5), unsafe_mul(gammas[158], c4)))))
        x1 = unsafe_add(x1, unsafe_add(unsafe_add(unsafe_mul(gammas[156], c4), unsafe_mul(gammas[157], c3)), unsafe_mul(2, unsafe_mul(gammas[158], c5))))
        x2 = unsafe_add(x2, unsafe_add(unsafe_add(unsafe_mul(gammas[156], c5), unsafe_mul(gammas[157], c4)), unsafe_mul(gammas[158], c3)))
        x0 = unsafe_add(x0, unsafe_add(unsafe_mul(gammas[159], c6), unsafe_mul(2, unsafe_add(unsafe_mul(gammas[160], c8), unsafe_mul(gammas[161], c7)))))
        x1 = unsafe_add(x1, unsafe_add(unsafe_add(unsafe_mul(gammas[159], c7), unsafe_mul(gammas[160], c6)), unsafe_mul(2, unsafe_mul(gammas[161], c8))))
        x2 = unsafe_add(x2, unsafe_add(unsafe_add(unsafe_mul(gammas[159], c8), unsafe_mul(gammas[160], c7)), unsafe_mul(gammas[161], c6)))
        x0 = unsafe_add(x0, unsafe_add(unsafe_mul(gammas[162], c9), unsafe_mul(2, unsafe_add(unsafe_mul(gammas[163], c11), unsafe_mul(gammas[164], c10)))))
        x1 = unsafe_add(x1, unsafe_add(unsafe_add(unsafe_mul(gammas[162], c10), unsafe_mul(gammas[163], c9)), unsafe_mul(2, unsafe_mul(gammas[164], c11))))
        x2 = unsafe_add(x2, unsafe_add(unsafe_add(unsafe_mul(gammas[162], c11), unsafe_mul(gammas[163], c10)), unsafe_mul(gammas[164], c9)))
        x0 = unsafe_add(x0, unsafe_add(unsafe_mul(gammas[165], c12), unsafe_mul(2, unsafe_add(unsafe_mul(gammas[166], c14), unsafe_mul(gammas[167], c13)))))
        x1 = unsafe_add(x1, unsafe_add(unsafe_add(unsafe_mul(gammas[165], c13), unsafe_mul(gammas[166], c12)), unsafe_mul(2, unsafe_mul(gammas[167], c14))))
        x2 = unsafe_add(x2, unsafe_add(unsafe_add(unsafe_mul(gammas[165], c14), unsafe_mul(gammas[166], c13)), unsafe_mul(gammas[167], c12)))
        x0 = unsafe_add(x0, unsafe_add(unsafe_mul(gammas[168], c15), unsafe_mul(2, unsafe_add(unsafe_mul(gammas[169], c17), unsafe_mul(gammas[170], c16)))))
        x1 = unsafe_add(x1, unsafe_add(unsafe_add(unsafe_mul(gammas[168], c16), unsafe_mul(gammas[169], c15)), unsafe_mul(2, unsafe_mul(gammas[170], c17))))
        x2 = unsafe_add(x2, unsafe_add(unsafe_add(unsafe_mul(gammas[168], c17), unsafe_mul(gammas[169], c16)), unsafe_mul(gammas[170], c15)))
        x0 = unsafe_add(x0, unsafe_add(unsafe_mul(gammas[171], c18), unsafe_mul(2, unsafe_add(unsafe_mul(gammas[172], c20), unsafe_mul(gammas[173], c19)))))
        x1 = unsafe_add(x1, unsafe_add(unsafe_add(unsafe_mul(gammas[171], c19), unsafe_mul(gammas[172], c18)), unsafe_mul(2, unsafe_mul(gammas[173], c20))))
        x2 = unsafe_add(x2, unsafe_add(unsafe_add(unsafe_mul(gammas[171], c20), unsafe_mul(gammas[172], c19)), unsafe_mul(gammas[173], c18)))
        x0 = unsafe_add(x0, unsafe_add(unsafe_mul(gammas[174], c21), unsafe_mul(2, unsafe_add(unsafe_mul(gammas[175], c23), unsafe_mul(gammas[176], c22)))))
        x1 = unsafe_add(x1, unsafe_add(unsafe_add(unsafe_mul(gammas[174], c22), unsafe_mul(gammas[175], c21)), unsafe_mul(2, unsafe_mul(gammas[176], c23))))
        x2 = unsafe_add(x2, unsafe_add(unsafe_add(unsafe_mul(gammas[174], c23), unsafe_mul(gammas[175], c22)), unsafe_mul(gammas[176], c21)))
        out[unsafe_add(r, 0)] = x0 % P
        out[unsafe_add(r, 3)] = y0 % P
        out[unsafe_add(r, 6)] = c24
        out[unsafe_add(r, 1)] = x1 % P
        out[unsafe_add(r, 4)] = y1 % P
        out[unsafe_add(r, 7)] = c25
        out[unsafe_add(r, 2)] = x2 % P
        out[unsafe_add(r, 5)] = y2 % P
        out[unsafe_add(r, 8)] = c26
    return out
