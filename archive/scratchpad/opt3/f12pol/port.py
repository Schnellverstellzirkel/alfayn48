# data agent 2026-11-25: reference port of the free12 policy lookup (repr_freesolve4 FREE_DUMP), independent of the Rust code.
# Board: u64, cell i = nibble i (bits 4i..4i+3), row r = cells 4r..4r+3, exponent per cell (0 empty). Directions as Tables::mv:
# 0 left (towards the low cell of a row), 1 right, 2 up (towards the low row), 3 down.
# key(b): every cell with exponent >= 11 set to 15, then the least u64 over the 8 turns (g2048::blkt::fsym, k = 0..7).
# Policy record: (key u64, best u8, near u8), 10 bytes, sorted by key. Rank rule: the distinct keys of the afterstates of the legal
# moves, sorted ascending; bit r allows every legal move whose afterstate key is the r-th.
# usage: python3 f12pol_port.py POLICY.bin REF.txt   (checks every reference row)
import sys, numpy as np
def cells(b): return [(b >> (4 * i)) & 15 for i in range(16)]
def board(c): return sum(v << (4 * i) for i, v in enumerate(c))
def slide(row):
    t = [v for v in row if v]; out = []; i = 0
    while i < len(t):
        if i + 1 < len(t) and t[i] == t[i + 1] and t[i] != 15: out.append(t[i] + 1); i += 2
        else: out.append(t[i]); i += 1
    return out + [0] * (4 - len(out))
def mv(b, d):
    c = cells(b); g = [c[4 * r:4 * r + 4] for r in range(4)]
    if d >= 2: g = [list(x) for x in zip(*g)]
    g = [slide(r) if d % 2 == 0 else slide(r[::-1])[::-1] for r in g]
    if d >= 2: g = [list(x) for x in zip(*g)]
    return board(sum(g, []))
def fsym(b, k):  # g2048::blkt::fsym
    M = (1 << 64) - 1
    if k & 4:
        a = (b & 0xF0F00F0FF0F00F0F) | ((b & 0x0000F0F00000F0F0) << 12) | ((b & 0x0F0F00000F0F0000) >> 12); a &= M
        b = (a & 0xFF00FF0000FF00FF) | ((a & 0x00FF00FF00000000) >> 24) | ((a & 0x00000000FF00FF00) << 24); b &= M
    if k & 1: b = ((b & 0xF000F000F000F000) >> 12) | ((b & 0x0F000F000F000F00) >> 4) | ((b & 0x00F000F000F000F0) << 4) | ((b & 0x000F000F000F000F) << 12)
    if k & 2: b = (b >> 48) | ((b >> 16) & 0xFFFF0000) | ((b << 16) & 0xFFFF00000000) | ((b << 48) & M)
    return b & M
def mask(b): return board([15 if v >= 11 else v for v in cells(b)])
def key(b): m = mask(b); return min(fsym(m, k) for k in range(8))
def allowed(b, m):  # 4-bit mask over the real directions of b
    lg = [d for d in range(4) if mv(b, d) != b]; dk = sorted(set(key(mv(b, d)) for d in lg))
    return sum(1 << d for d in lg if m >> dk.index(key(mv(b, d))) & 1)
if __name__ == '__main__':
    pol = np.fromfile(sys.argv[1], dtype=np.dtype([('k', '<u8'), ('best', 'u1'), ('near', 'u1')]))
    assert (np.diff(pol['k'].astype(np.uint64)) > 0).all(), 'policy file must be sorted by key'
    bad = n = 0
    for l in open(sys.argv[2]):
        b, k, bd, nd = l.split(); b = int(b, 16); k = int(k, 16); n += 1
        if key(b) != k: bad += 1; print('key mismatch', l.strip()); continue
        j = np.searchsorted(pol['k'], np.uint64(k)); assert pol['k'][j] == k
        if allowed(b, int(pol['best'][j])) != int(bd) or allowed(b, int(pol['near'][j])) != int(nd): bad += 1; print('move mismatch', l.strip())
    print(n, 'reference rows,', bad, 'mismatches')
