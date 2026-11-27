# genvar3 (a copy of genvar2.py: lower tiles anywhere in rows 0 to 2 outside the plan's top; genvar2's 5-cell lists gave 0.41 on ref; Lean 2026-11-27, coordinator 11:10): cascade plans inside our frame, each a fixed top and a cell order for the rest.
# ref: 16384 8192 4096 1024 on the top row (our snake); a: the 1024 under the 4096; b: the 1024 under the 8192; c: 16384 8192 on top,
# the 4096 under the 8192 and the 1024 under the 16384 (d8's block, turned, inside our frame); d: the 1024 under the free top-row cell
# at the far end (one spare safe move: up). Arrangement list of a plan: its top fixed, and the lower chain tile sets seen in our real
# arrangements (64 to 512) in every placement on the first 5 cells of its order. Entries, the same construction for every plan: each
# of our real entries in the frame with its chain tiles laid on the plan's cells (the top, then the lower chain tiles largest first along
# the order); its small tiles stay where they are, and those on a plan chain cell move to the freed real chain cells in cell order (the
# empty cells and the small tiles are kept). Genvar.py laid the real cells along the order and left 286 entries off the 5-cell lists.
import numpy as np, itertools
L = '/mnt/steamlibrary/g2048math/lean_sq'
PLANS = {  # top cells {cell: exponent}, order of the other 12 cells (the chain starts next to the 1024)
    'ref': ({0: 14, 1: 13, 2: 12, 3: 10}, [7, 6, 5, 4, 8, 9, 10, 11, 15, 14, 13, 12]),
    'a':   ({0: 14, 1: 13, 2: 12, 6: 10}, [5, 4, 8, 9, 10, 11, 7, 3, 15, 14, 13, 12]),
    'b':   ({0: 14, 1: 13, 2: 12, 5: 10}, [4, 8, 9, 10, 6, 7, 3, 11, 15, 14, 13, 12]),
    'c':   ({0: 14, 1: 13, 5: 12, 4: 10}, [8, 9, 10, 11, 7, 6, 2, 3, 15, 14, 13, 12]),
    'd':   ({0: 14, 1: 13, 2: 12, 7: 10}, [6, 5, 4, 8, 9, 10, 11, 3, 15, 14, 13, 12]),
}
SY = []
for t in range(8):
    def f(r, c, t=t):
        if t & 1: c = 3 - c
        if t & 2: r = 3 - r
        if t & 4: r, c = c, r
        return r * 4 + c
    SY.append([f(i // 4, i % 4) for i in range(16)])
def nb(b): return [(b >> (4 * i)) & 15 for i in range(16)]
def pack(v): return sum(int(x) << (4 * i) for i, x in enumerate(v))
def frame(b):
    n = nb(b)
    for m in SY:
        v = [0] * 16
        for i in range(16): v[m[i]] = n[i]
        if v[0:4] == [14, 13, 12, 10]: return v
    return None
A = [int(x) for x in np.fromfile(f'{L}/cas_us_arr.bin', '<u8')]
ms = set()
for a in A:
    v = frame(a)
    if v: ms.add(tuple(sorted([x for x in v[4:] if x], reverse=True)))
E = [int(x) for x in np.fromfile(f'{L}/cas_us_ent.bin', '<u8')]
REF = PLANS['ref'][1]
for name, (top, order) in PLANS.items():
    arr = set(); R = sorted(c for c in range(12) if c not in top)
    for low in ms:
        if len(low) > len(R): continue
        for pl in set(itertools.permutations(list(low) + [0] * (len(R) - len(low)))):
            w = [0] * 16
            for c, x in top.items(): w[c] = x
            for c, x in zip(R, pl): w[c] = x
            arr.add(pack(w))
    ent = []; skip = 0
    for b in E:
        v = frame(b)
        if v is None: skip += 1; continue
        cr = [c for c in range(16) if v[c] >= 6]; lowt = sorted([v[c] for c in range(4, 16) if v[c] >= 6], reverse=True)
        cp = list(top) + order[:len(lowt)]; w = [0] * 16
        for c, x in top.items(): w[c] = x
        for c, x in zip(order, lowt): w[c] = x
        free = [c for c in cr if c not in cp]; mv = [c for c in range(16) if 0 < v[c] < 6 and c in cp]
        assert len(mv) <= len(free)
        for c in range(16):
            if 0 < v[c] < 6 and c not in cp: w[c] = v[c]
        for c, f in zip(mv, free): w[f] = v[c]
        assert sorted(x for x in w if x) == sorted(x for x in v if x)
        ent.append(pack(w))
    np.array(sorted(arr), dtype='<u8').tofile(f'{L}/cas_w{name}_arr.bin'); np.array(ent, dtype='<u8').tofile(f'{L}/cas_w{name}_ent.bin')
    print(f"{name}: {len(ms)} lower tile sets, {len(arr)} arrangements, {len(ent)} entries ({skip} real entries not in the frame)")
