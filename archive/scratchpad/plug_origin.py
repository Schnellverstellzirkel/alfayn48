# Lean agent 2026-11-23: origin of the row-1 plug (a 2 or 4 in the 2048's slot) from tile sum 31744 on the rung-4 traces.
# For each game: the first board to move with tile sum 31744 to 32767, a 16384 in a corner, row 1 = the three largest
# tiles and then a 2 or 4. Walk back to the onset (the first board of the run where the plug holds in that frame).
# The transition into the onset: spawn into an empty slot (forced or not, slot opened by the move or open before) or a
# move that pushes the small tile in. Then the exact avoidance probability over 1 to 3 own moves before the onset.
import numpy as np, glob, sys, pickle, collections, functools
sh = np.arange(16, dtype=np.uint64) * np.uint64(4)
idx = np.arange(16).reshape(4, 4); SY = []
for k in range(4):
    r = np.rot90(idx, k); SY.append(r.flatten()); SY.append(r.T.flatten())
def row_left(r):
    t = [x for x in r if x]; o = []; i = 0
    while i < len(t):
        if i + 1 < len(t) and t[i] == t[i + 1]: o.append(t[i] + 1); i += 2
        else: o.append(t[i]); i += 1
    return o + [0] * (4 - len(o))
def mv(b, d):
    g = [list(b[r * 4:r * 4 + 4]) for r in range(4)]
    if d == 0: g = [row_left(r) for r in g]
    elif d == 1: g = [row_left(r[::-1])[::-1] for r in g]
    else:
        cols = [[g[r][c] for r in range(4)] for c in range(4)]
        cols = [row_left(c) if d == 2 else row_left(c[::-1])[::-1] for c in cols]
        g = [[cols[c][r] for c in range(4)] for r in range(4)]
    return tuple(x for r in g for x in r)
def top3(b): return sorted(b, reverse=True)[:3]
def plugged(b, P):   # b: tuple of 16 exponents (raw); P: frame (permutation)
    o = [b[i] for i in P]
    return o[0] == max(b) and o[0:3] == top3(b) and o[3] in (1, 2)
def frame_ok(b, P):  # the three largest stay in row 1 of the frame
    o = [b[i] for i in P]
    return o[0] == max(b) and o[0:3] == top3(b)
@functools.lru_cache(maxsize=None)
def avoid(b, P, k):
    """min over moves that keep the frame of the probability that a plug appears within k moves (spawns 2 at 0.9, 4 at
    0.1). Moves that break the frame count as plug-free but are reported apart. Returns (prob, any frame-keeping move)."""
    best = None
    for d in range(4):
        a = mv(b, d)
        if a == b or not frame_ok(a, P): continue
        emp = [i for i in range(16) if a[i] == 0]; q = 0.0
        for i in emp:
            for v, pv in ((1, 0.9), (2, 0.1)):
                n = list(a); n[i] = v; n = tuple(n)
                if plugged(n, P): q += pv / len(emp)
                elif k > 1: q += pv / len(emp) * avoid(n, P, k - 1)[0]
        best = q if best is None else min(best, q)
    return (1.0 if best is None else best, best is not None)
recs = []
for fi, f in enumerate(sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin'))):
    d = np.fromfile(f, '<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]
    for gi, (a0, e0) in enumerate(zip(st, z)):
        g = d[a0:e0]
        if len(g) < 6: continue
        c = ((g[:, None] >> sh) & np.uint64(15)).astype(np.int64)
        B = c[0::2]; A = c[1::2]; s = np.where(B > 0, 1 << B, 0).sum(1); won = bool(c.max() >= 15)
        cand = np.flatnonzero((s >= 31744) & (s < 32768) & (B.max(1) == 14))
        if len(cand) == 0: continue
        Bc = B[cand]; srt = -np.sort(-Bc, 1)
        hit = None
        for P in SY:
            O = Bc[:, P]
            ok = (O[:, 0] == 14) & (O[:, 1] == srt[:, 1]) & (O[:, 2] == srt[:, 2]) & ((O[:, 3] == 1) | (O[:, 3] == 2))
            if ok.any():
                j = int(np.flatnonzero(ok)[0])
                if hit is None or j < hit[0]: hit = (j, P)
        if hit is None: continue
        t = int(cand[hit[0]]); P = list(hit[1])
        j0 = t
        while j0 > 0 and plugged(tuple(B[j0 - 1]), P): j0 -= 1
        rec = dict(file=fi, game=gi, won=won, t=t, j0=j0, sum_t=int(s[t]), sum0=int(s[j0]), P=P, dur=t - j0)
        if j0 > 0:
            bp = tuple(B[j0 - 1]); ap = tuple(A[j0 - 1]); bn = tuple(B[j0]); slot = P[3]
            rec['prev_slot'] = bp[slot]; rec['aft_slot'] = ap[slot]; rec['aft_emp'] = sum(1 for x in ap if x == 0)
            rec['prev_emp'] = sum(1 for x in bp if x == 0); rec['prev_frame'] = frame_ok(bp, P)
            rec['move'] = [dd for dd in range(4) if mv(bp, dd) == ap]
            # the move direction in the frame: toward the corner along row 1, toward row 1, away along row 1, away from row 1
            o_b = [bp[i] for i in P]
            rec['boards'] = [tuple(B[j]) for j in range(max(0, j0 - 3), j0 + 1)]
            rec['afters'] = [tuple(A[j]) for j in range(max(0, j0 - 3), j0)]
        recs.append(rec)
print(len(recs), "games with a plug from 31744")
pickle.dump(recs, open(sys.argv[1], 'wb'))
