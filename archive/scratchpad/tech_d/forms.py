# techniques agent D: formation names from the canonical labels of label.py
import numpy as np
ROW, BLOCK = 0x000F, 0x0033
def bits(*c): return sum(1 << i for i in c)
F4 = {  # top-4 shapes with the largest tile in the corner (cell 0)
    bits(0, 1, 2, 3): 'row', bits(0, 1, 4, 5): 'block', bits(0, 1, 2, 4): 'L', bits(0, 1, 2, 5): 'row3+5', bits(0, 1, 2, 6): 'row3+6',
    bits(0, 1, 2, 7): 'row3+7', bits(0, 1, 5, 6): 'zig'}
NAMES4 = ['row', 'block', 'L', 'row3+5', 'row3+6', 'row3+7', 'zig', 'corner-other', 'edge', 'centre']
F6row = {bits(0, 1, 2, 3, 4, 5): 'R+head', bits(0, 1, 2, 3, 5, 6): 'R+mid', bits(0, 1, 2, 3, 6, 7): 'R+tail'}
def label4(L):
    m4 = L['m4'].astype(np.int64); p0 = (L['pos8'] & 15).astype(np.int64)
    out = np.full(len(m4), 7, np.int8)
    for m, n in F4.items(): out[m4 == m] = NAMES4.index(n)
    out[p0 == 1] = 8; out[p0 == 5] = 9
    return out
NAMES6 = ['R+head', 'R+mid', 'R+tail', 'R+other', 'block+rect', 'block+edge', 'block+other', 'notrow']
def label6(L, l4):
    m6 = L['m6'].astype(np.int64); out = np.full(len(m6), 7, np.int8)
    isr = l4 == 0
    out[isr] = 3
    for m, n in F6row.items(): out[isr & (m6 == m)] = NAMES6.index(n)
    isb = l4 == 1
    out[isb] = 6
    # 2x2 block plus the next two: as a 2x3 rectangle (cells 2 and 6 in the canonical frame), or along the edge (cells 2 and 3)
    out[isb & (m6 == bits(0, 1, 4, 5, 2, 6))] = 4
    out[isb & (m6 == bits(0, 1, 4, 5, 2, 3))] = 5
    return out
def pos(L, r): return ((L['pos8'] >> np.uint32(4 * r)) & np.uint32(15)).astype(np.int8)
def ex(L, r): return ((L['ex8'] >> np.uint32(4 * r)) & np.uint32(15)).astype(np.int8)
