# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
"""
@title The T1 transfer verifier's last layer (generated)
@notice Written by ci/gen_vyper_queries.py. Every last-layer coefficient below p,
        and each query's last fold equal to the last layer at its point. Offsets are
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
def last(last: Bytes[1544], pos: uint256[23], fs: uint256[69]) -> bool:
    tbl: uint256[256] = TBL
    # Bound: every value below p, so no unchecked sum or product of two
    # overflows.
    lc: uint256[192] = empty(uint256[192])
    for j: uint256 in range(64):
        t: uint256 = convert(extract32(last, unsafe_mul(24, j)), uint256)
        c0: uint256 = t >> 192
        c1: uint256 = (t >> 128) & M
        c2: uint256 = (t >> 64) & M
        assert c0 < P and c1 < P and c2 < P, "canonical"
        lc[unsafe_mul(3, j)] = c0
        lc[unsafe_add(unsafe_mul(3, j), 1)] = c1
        lc[unsafe_add(unsafe_mul(3, j), 2)] = c2
    for k: uint256 in range(23):
        # The last layer, its 64 coefficients at s w^i.
        ey: uint256 = (pos[k] & 8191) << 6
        y: uint256 = unsafe_mul(unsafe_mul(unsafe_mul(S3, tbl[ey & 63]) % P, tbl[unsafe_add(64, (ey >> 6) & 63)]) % P, tbl[unsafe_add(128, ey >> 12)]) % P
        h0: uint256 = lc[0]
        h1: uint256 = lc[1]
        h2: uint256 = lc[2]
        yj: uint256 = y
        h0 = unsafe_add(h0, unsafe_mul(lc[3], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[4], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[5], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[6], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[7], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[8], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[9], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[10], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[11], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[12], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[13], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[14], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[15], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[16], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[17], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[18], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[19], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[20], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[21], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[22], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[23], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[24], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[25], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[26], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[27], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[28], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[29], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[30], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[31], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[32], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[33], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[34], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[35], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[36], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[37], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[38], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[39], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[40], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[41], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[42], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[43], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[44], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[45], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[46], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[47], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[48], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[49], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[50], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[51], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[52], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[53], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[54], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[55], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[56], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[57], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[58], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[59], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[60], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[61], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[62], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[63], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[64], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[65], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[66], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[67], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[68], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[69], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[70], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[71], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[72], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[73], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[74], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[75], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[76], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[77], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[78], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[79], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[80], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[81], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[82], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[83], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[84], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[85], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[86], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[87], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[88], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[89], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[90], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[91], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[92], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[93], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[94], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[95], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[96], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[97], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[98], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[99], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[100], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[101], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[102], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[103], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[104], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[105], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[106], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[107], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[108], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[109], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[110], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[111], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[112], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[113], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[114], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[115], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[116], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[117], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[118], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[119], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[120], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[121], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[122], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[123], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[124], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[125], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[126], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[127], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[128], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[129], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[130], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[131], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[132], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[133], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[134], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[135], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[136], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[137], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[138], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[139], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[140], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[141], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[142], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[143], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[144], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[145], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[146], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[147], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[148], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[149], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[150], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[151], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[152], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[153], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[154], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[155], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[156], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[157], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[158], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[159], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[160], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[161], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[162], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[163], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[164], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[165], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[166], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[167], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[168], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[169], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[170], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[171], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[172], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[173], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[174], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[175], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[176], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[177], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[178], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[179], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[180], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[181], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[182], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[183], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[184], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[185], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[186], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[187], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[188], yj))
        yj = unsafe_mul(yj, y) % P
        h0 = unsafe_add(h0, unsafe_mul(lc[189], yj))
        h1 = unsafe_add(h1, unsafe_mul(lc[190], yj))
        h2 = unsafe_add(h2, unsafe_mul(lc[191], yj))
        h0 = h0 % P
        h1 = h1 % P
        h2 = h2 % P
        assert h0 == fs[unsafe_mul(3, k)] and h1 == fs[unsafe_add(unsafe_mul(3, k), 1)] and h2 == fs[unsafe_add(unsafe_mul(3, k), 2)], "last"
    return True
