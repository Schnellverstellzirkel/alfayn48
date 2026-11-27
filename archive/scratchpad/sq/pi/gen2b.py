# gen2b (Lean 2026-11-27, coordinator 10:50 addition 1): the two-branch plan inside our frame. From each of our real cascade
# arrangements (cas_us_arr.bin) with the top row 16384 8192 4096 1024 (turned so: cells 0..3), the lower chain tiles (64 to 512)
# are re-placed on two branches from the hub under the 1024 (cell 7): the row branch 6, 5, 4 and the column branch 11, 15, 14.
# The largest lower tile takes the hub; each other tile, largest first, takes the next cell of the branch it is given. Every
# assignment of tiles to branches is listed. Output: cas_2b_arr.bin = our real arrangements plus the new ones (u64 chain boards).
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
out = set(A); added = 0; framed = 0
ROW, COL = [6, 5, 4], [11, 15, 14]
for a in A:
    n = nb(a)
    for m in SY:
        v = [0] * 16
        for i in range(16): v[m[i]] = n[i]
        if v[0:4] == [14, 13, 12, 10]: break
    else: continue
    framed += 1; low = sorted([x for i, x in enumerate(v) if i >= 4 and x], reverse=True)
    if not low: continue
    hub, rest = low[0], low[1:]
    for asg in itertools.product((0, 1), repeat=len(rest)):
        w = [14, 13, 12, 10] + [0] * 12; w[7] = hub; ri = ci = 0; ok = True
        for x, br in zip(rest, asg):
            if br == 0:
                if ri >= 3: ok = False; break
                w[ROW[ri]] = x; ri += 1
            else:
                if ci >= 3: ok = False; break
                w[COL[ci]] = x; ci += 1
        if ok:
            p = pack(w)
            if p not in out: out.add(p); added += 1
np.array(sorted(out), dtype='<u8').tofile(f'{L}/cas_2b_arr.bin')
print(f"{len(A)} real arrangements, {framed} in the frame 16384 8192 4096 1024; {added} two-branch arrangements added; {len(out)} in all")
