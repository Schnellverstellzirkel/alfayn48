# genfree (Lean 2026-11-27): two free-placement variants of our cascade frame, each unioned with our real arrangements (cas_us_arr.bin).
# F1: the top row 16384 8192 4096 1024 fixed (cells 0..3), the lower chain tiles (64 to 512) of each real arrangement in every placement
#     on row 1 (cells 4..7). F2: only 16384 8192 4096 fixed (cells 0..2); the 1024 and the lower chain tiles in every placement on
#     cell 3 and row 1 (cells 3..7), so the 1024 may leave the top row and leave it a free cell.
import numpy as np, itertools
L = '/mnt/steamlibrary/g2048math/lean_sq'
SY = []
for t in range(8):
    def f(r, c, t=t):
        if t & 1: c = 3 - c
        if t & 2: r = 3 - r
        if t & 4: r, c = c, r
        return r * 4 + c
    SY.append([f(i // 4, i % 4) for i in range(16)])
def nb(b): return [(b >> (4 * i)) & 15 for i in range(16)]
def pack(v): return sum(x << (4 * i) for i, x in enumerate(v))
A = [int(x) for x in np.fromfile(f'{L}/cas_us_arr.bin', '<u8')]
for name, top, cells in (('F1', [14, 13, 12, 10], [4, 5, 6, 7]), ('F2', [14, 13, 12], [3, 4, 5, 6, 7])):
    out = set(A); ms = set()
    for a in A:
        n = nb(a)
        for m in SY:
            v = [0] * 16
            for i in range(16): v[m[i]] = n[i]
            if v[0:4] == [14, 13, 12, 10]: break
        else: continue
        low = tuple(sorted([x for i, x in enumerate(v) if i >= 4 and x], reverse=True))
        if name == 'F2': low = tuple(sorted(low + (10,), reverse=True))
        if len(low) <= len(cells): ms.add(low)
    for low in ms:
        for pl in set(itertools.permutations(list(low) + [0] * (len(cells) - len(low)))):
            w = top + [0] * (16 - len(top))
            for c, x in zip(cells, pl): w[c] = x
            out.add(pack(w))
    np.array(sorted(out), dtype='<u8').tofile(f'{L}/cas_{name}_arr.bin'); print(name, len(ms), 'tile sets,', len(out), 'arrangements with the real ones')
