# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
"""
@title The 27 query keys sorted ascending (generated)
@notice Written by ci/gen_vyper_sort.py: Batcher's odd-even merge sort on
        32 slots, 191 compare-exchanges on scalar locals, the spare 5
        slots holding the largest key.
"""


@internal
@pure
def sort_keys(v: uint256[27]) -> uint256[27]:
    s0: uint256 = v[0]
    s1: uint256 = v[1]
    s2: uint256 = v[2]
    s3: uint256 = v[3]
    s4: uint256 = v[4]
    s5: uint256 = v[5]
    s6: uint256 = v[6]
    s7: uint256 = v[7]
    s8: uint256 = v[8]
    s9: uint256 = v[9]
    s10: uint256 = v[10]
    s11: uint256 = v[11]
    s12: uint256 = v[12]
    s13: uint256 = v[13]
    s14: uint256 = v[14]
    s15: uint256 = v[15]
    s16: uint256 = v[16]
    s17: uint256 = v[17]
    s18: uint256 = v[18]
    s19: uint256 = v[19]
    s20: uint256 = v[20]
    s21: uint256 = v[21]
    s22: uint256 = v[22]
    s23: uint256 = v[23]
    s24: uint256 = v[24]
    s25: uint256 = v[25]
    s26: uint256 = v[26]
    s27: uint256 = max_value(uint256)
    s28: uint256 = max_value(uint256)
    s29: uint256 = max_value(uint256)
    s30: uint256 = max_value(uint256)
    s31: uint256 = max_value(uint256)
    t: uint256 = 0
    if s0 > s1:
        t = s0
        s0 = s1
        s1 = t
    if s2 > s3:
        t = s2
        s2 = s3
        s3 = t
    if s4 > s5:
        t = s4
        s4 = s5
        s5 = t
    if s6 > s7:
        t = s6
        s6 = s7
        s7 = t
    if s8 > s9:
        t = s8
        s8 = s9
        s9 = t
    if s10 > s11:
        t = s10
        s10 = s11
        s11 = t
    if s12 > s13:
        t = s12
        s12 = s13
        s13 = t
    if s14 > s15:
        t = s14
        s14 = s15
        s15 = t
    if s16 > s17:
        t = s16
        s16 = s17
        s17 = t
    if s18 > s19:
        t = s18
        s18 = s19
        s19 = t
    if s20 > s21:
        t = s20
        s20 = s21
        s21 = t
    if s22 > s23:
        t = s22
        s22 = s23
        s23 = t
    if s24 > s25:
        t = s24
        s24 = s25
        s25 = t
    if s26 > s27:
        t = s26
        s26 = s27
        s27 = t
    if s0 > s2:
        t = s0
        s0 = s2
        s2 = t
    if s1 > s3:
        t = s1
        s1 = s3
        s3 = t
    if s4 > s6:
        t = s4
        s4 = s6
        s6 = t
    if s5 > s7:
        t = s5
        s5 = s7
        s7 = t
    if s8 > s10:
        t = s8
        s8 = s10
        s10 = t
    if s9 > s11:
        t = s9
        s9 = s11
        s11 = t
    if s12 > s14:
        t = s12
        s12 = s14
        s14 = t
    if s13 > s15:
        t = s13
        s13 = s15
        s15 = t
    if s16 > s18:
        t = s16
        s16 = s18
        s18 = t
    if s17 > s19:
        t = s17
        s17 = s19
        s19 = t
    if s20 > s22:
        t = s20
        s20 = s22
        s22 = t
    if s21 > s23:
        t = s21
        s21 = s23
        s23 = t
    if s24 > s26:
        t = s24
        s24 = s26
        s26 = t
    if s25 > s27:
        t = s25
        s25 = s27
        s27 = t
    if s1 > s2:
        t = s1
        s1 = s2
        s2 = t
    if s5 > s6:
        t = s5
        s5 = s6
        s6 = t
    if s9 > s10:
        t = s9
        s9 = s10
        s10 = t
    if s13 > s14:
        t = s13
        s13 = s14
        s14 = t
    if s17 > s18:
        t = s17
        s17 = s18
        s18 = t
    if s21 > s22:
        t = s21
        s21 = s22
        s22 = t
    if s25 > s26:
        t = s25
        s25 = s26
        s26 = t
    if s0 > s4:
        t = s0
        s0 = s4
        s4 = t
    if s1 > s5:
        t = s1
        s1 = s5
        s5 = t
    if s2 > s6:
        t = s2
        s2 = s6
        s6 = t
    if s3 > s7:
        t = s3
        s3 = s7
        s7 = t
    if s8 > s12:
        t = s8
        s8 = s12
        s12 = t
    if s9 > s13:
        t = s9
        s9 = s13
        s13 = t
    if s10 > s14:
        t = s10
        s10 = s14
        s14 = t
    if s11 > s15:
        t = s11
        s11 = s15
        s15 = t
    if s16 > s20:
        t = s16
        s16 = s20
        s20 = t
    if s17 > s21:
        t = s17
        s17 = s21
        s21 = t
    if s18 > s22:
        t = s18
        s18 = s22
        s22 = t
    if s19 > s23:
        t = s19
        s19 = s23
        s23 = t
    if s24 > s28:
        t = s24
        s24 = s28
        s28 = t
    if s25 > s29:
        t = s25
        s25 = s29
        s29 = t
    if s26 > s30:
        t = s26
        s26 = s30
        s30 = t
    if s2 > s4:
        t = s2
        s2 = s4
        s4 = t
    if s3 > s5:
        t = s3
        s3 = s5
        s5 = t
    if s10 > s12:
        t = s10
        s10 = s12
        s12 = t
    if s11 > s13:
        t = s11
        s11 = s13
        s13 = t
    if s18 > s20:
        t = s18
        s18 = s20
        s20 = t
    if s19 > s21:
        t = s19
        s19 = s21
        s21 = t
    if s26 > s28:
        t = s26
        s26 = s28
        s28 = t
    if s1 > s2:
        t = s1
        s1 = s2
        s2 = t
    if s3 > s4:
        t = s3
        s3 = s4
        s4 = t
    if s5 > s6:
        t = s5
        s5 = s6
        s6 = t
    if s9 > s10:
        t = s9
        s9 = s10
        s10 = t
    if s11 > s12:
        t = s11
        s11 = s12
        s12 = t
    if s13 > s14:
        t = s13
        s13 = s14
        s14 = t
    if s17 > s18:
        t = s17
        s17 = s18
        s18 = t
    if s19 > s20:
        t = s19
        s19 = s20
        s20 = t
    if s21 > s22:
        t = s21
        s21 = s22
        s22 = t
    if s25 > s26:
        t = s25
        s25 = s26
        s26 = t
    if s0 > s8:
        t = s0
        s0 = s8
        s8 = t
    if s1 > s9:
        t = s1
        s1 = s9
        s9 = t
    if s2 > s10:
        t = s2
        s2 = s10
        s10 = t
    if s3 > s11:
        t = s3
        s3 = s11
        s11 = t
    if s4 > s12:
        t = s4
        s4 = s12
        s12 = t
    if s5 > s13:
        t = s5
        s5 = s13
        s13 = t
    if s6 > s14:
        t = s6
        s6 = s14
        s14 = t
    if s7 > s15:
        t = s7
        s7 = s15
        s15 = t
    if s16 > s24:
        t = s16
        s16 = s24
        s24 = t
    if s17 > s25:
        t = s17
        s17 = s25
        s25 = t
    if s18 > s26:
        t = s18
        s18 = s26
        s26 = t
    if s19 > s27:
        t = s19
        s19 = s27
        s27 = t
    if s20 > s28:
        t = s20
        s20 = s28
        s28 = t
    if s21 > s29:
        t = s21
        s21 = s29
        s29 = t
    if s22 > s30:
        t = s22
        s22 = s30
        s30 = t
    if s23 > s31:
        t = s23
        s23 = s31
        s31 = t
    if s4 > s8:
        t = s4
        s4 = s8
        s8 = t
    if s5 > s9:
        t = s5
        s5 = s9
        s9 = t
    if s6 > s10:
        t = s6
        s6 = s10
        s10 = t
    if s7 > s11:
        t = s7
        s7 = s11
        s11 = t
    if s20 > s24:
        t = s20
        s20 = s24
        s24 = t
    if s21 > s25:
        t = s21
        s21 = s25
        s25 = t
    if s22 > s26:
        t = s22
        s22 = s26
        s26 = t
    if s23 > s27:
        t = s23
        s23 = s27
        s27 = t
    if s2 > s4:
        t = s2
        s2 = s4
        s4 = t
    if s3 > s5:
        t = s3
        s3 = s5
        s5 = t
    if s6 > s8:
        t = s6
        s6 = s8
        s8 = t
    if s7 > s9:
        t = s7
        s7 = s9
        s9 = t
    if s10 > s12:
        t = s10
        s10 = s12
        s12 = t
    if s11 > s13:
        t = s11
        s11 = s13
        s13 = t
    if s18 > s20:
        t = s18
        s18 = s20
        s20 = t
    if s19 > s21:
        t = s19
        s19 = s21
        s21 = t
    if s22 > s24:
        t = s22
        s22 = s24
        s24 = t
    if s23 > s25:
        t = s23
        s23 = s25
        s25 = t
    if s26 > s28:
        t = s26
        s26 = s28
        s28 = t
    if s1 > s2:
        t = s1
        s1 = s2
        s2 = t
    if s3 > s4:
        t = s3
        s3 = s4
        s4 = t
    if s5 > s6:
        t = s5
        s5 = s6
        s6 = t
    if s7 > s8:
        t = s7
        s7 = s8
        s8 = t
    if s9 > s10:
        t = s9
        s9 = s10
        s10 = t
    if s11 > s12:
        t = s11
        s11 = s12
        s12 = t
    if s13 > s14:
        t = s13
        s13 = s14
        s14 = t
    if s17 > s18:
        t = s17
        s17 = s18
        s18 = t
    if s19 > s20:
        t = s19
        s19 = s20
        s20 = t
    if s21 > s22:
        t = s21
        s21 = s22
        s22 = t
    if s23 > s24:
        t = s23
        s23 = s24
        s24 = t
    if s25 > s26:
        t = s25
        s25 = s26
        s26 = t
    if s0 > s16:
        t = s0
        s0 = s16
        s16 = t
    if s1 > s17:
        t = s1
        s1 = s17
        s17 = t
    if s2 > s18:
        t = s2
        s2 = s18
        s18 = t
    if s3 > s19:
        t = s3
        s3 = s19
        s19 = t
    if s4 > s20:
        t = s4
        s4 = s20
        s20 = t
    if s5 > s21:
        t = s5
        s5 = s21
        s21 = t
    if s6 > s22:
        t = s6
        s6 = s22
        s22 = t
    if s7 > s23:
        t = s7
        s7 = s23
        s23 = t
    if s8 > s24:
        t = s8
        s8 = s24
        s24 = t
    if s9 > s25:
        t = s9
        s9 = s25
        s25 = t
    if s10 > s26:
        t = s10
        s10 = s26
        s26 = t
    if s11 > s27:
        t = s11
        s11 = s27
        s27 = t
    if s12 > s28:
        t = s12
        s12 = s28
        s28 = t
    if s13 > s29:
        t = s13
        s13 = s29
        s29 = t
    if s14 > s30:
        t = s14
        s14 = s30
        s30 = t
    if s15 > s31:
        t = s15
        s15 = s31
        s31 = t
    if s8 > s16:
        t = s8
        s8 = s16
        s16 = t
    if s9 > s17:
        t = s9
        s9 = s17
        s17 = t
    if s10 > s18:
        t = s10
        s10 = s18
        s18 = t
    if s11 > s19:
        t = s11
        s11 = s19
        s19 = t
    if s12 > s20:
        t = s12
        s12 = s20
        s20 = t
    if s13 > s21:
        t = s13
        s13 = s21
        s21 = t
    if s14 > s22:
        t = s14
        s14 = s22
        s22 = t
    if s15 > s23:
        t = s15
        s15 = s23
        s23 = t
    if s4 > s8:
        t = s4
        s4 = s8
        s8 = t
    if s5 > s9:
        t = s5
        s5 = s9
        s9 = t
    if s6 > s10:
        t = s6
        s6 = s10
        s10 = t
    if s7 > s11:
        t = s7
        s7 = s11
        s11 = t
    if s12 > s16:
        t = s12
        s12 = s16
        s16 = t
    if s13 > s17:
        t = s13
        s13 = s17
        s17 = t
    if s14 > s18:
        t = s14
        s14 = s18
        s18 = t
    if s15 > s19:
        t = s15
        s15 = s19
        s19 = t
    if s20 > s24:
        t = s20
        s20 = s24
        s24 = t
    if s21 > s25:
        t = s21
        s21 = s25
        s25 = t
    if s22 > s26:
        t = s22
        s22 = s26
        s26 = t
    if s23 > s27:
        t = s23
        s23 = s27
        s27 = t
    if s2 > s4:
        t = s2
        s2 = s4
        s4 = t
    if s3 > s5:
        t = s3
        s3 = s5
        s5 = t
    if s6 > s8:
        t = s6
        s6 = s8
        s8 = t
    if s7 > s9:
        t = s7
        s7 = s9
        s9 = t
    if s10 > s12:
        t = s10
        s10 = s12
        s12 = t
    if s11 > s13:
        t = s11
        s11 = s13
        s13 = t
    if s14 > s16:
        t = s14
        s14 = s16
        s16 = t
    if s15 > s17:
        t = s15
        s15 = s17
        s17 = t
    if s18 > s20:
        t = s18
        s18 = s20
        s20 = t
    if s19 > s21:
        t = s19
        s19 = s21
        s21 = t
    if s22 > s24:
        t = s22
        s22 = s24
        s24 = t
    if s23 > s25:
        t = s23
        s23 = s25
        s25 = t
    if s26 > s28:
        t = s26
        s26 = s28
        s28 = t
    if s1 > s2:
        t = s1
        s1 = s2
        s2 = t
    if s3 > s4:
        t = s3
        s3 = s4
        s4 = t
    if s5 > s6:
        t = s5
        s5 = s6
        s6 = t
    if s7 > s8:
        t = s7
        s7 = s8
        s8 = t
    if s9 > s10:
        t = s9
        s9 = s10
        s10 = t
    if s11 > s12:
        t = s11
        s11 = s12
        s12 = t
    if s13 > s14:
        t = s13
        s13 = s14
        s14 = t
    if s15 > s16:
        t = s15
        s15 = s16
        s16 = t
    if s17 > s18:
        t = s17
        s17 = s18
        s18 = t
    if s19 > s20:
        t = s19
        s19 = s20
        s20 = t
    if s21 > s22:
        t = s21
        s21 = s22
        s22 = t
    if s23 > s24:
        t = s23
        s23 = s24
        s24 = t
    if s25 > s26:
        t = s25
        s25 = s26
        s26 = t
    return [s0, s1, s2, s3, s4, s5, s6, s7, s8, s9, s10, s11, s12, s13, s14, s15, s16, s17, s18, s19, s20, s21, s22, s23, s24, s25, s26]
