# st12chk3.py OUTDIR CTL_TR GAMES: the causal form of the byte check. The search keeps per-game tables (T1, T2), so a board where
# the two st12i masks differ changes what later searches find even where the masks agree. Each game must stay equal to the control
# up to its first board where the live st12i mask and the c0.99 mask differ.
import sys, re, glob, numpy as np
od, ct, G = sys.argv[1], sys.argv[2], int(sys.argv[3])
def games(f, n):
    t = np.fromfile(f, dtype="<u8"); z = np.flatnonzero(t == 0)[:n]; s = np.concatenate([[0], z[:-1] + 1]); return [t[a:b] for a, b in zip(s, z)]
A, C = games(od + "/arm.tr", G), games(ct, G)
V = {x[2]: x for x in (m.split() for m in re.findall(r"blist \d+ [0-9a-f]{16} \d \d+ [01] \d+ \d+", open(od + "/vis_live.log").read()))}
r = np.concatenate([np.fromfile(f, dtype=np.dtype([("b", "<u8"), ("m", "u1"), ("d", "u1"), ("s", "u1"), ("t", "u1"), ("g", "<u4")])) for f in glob.glob(od + "/rec/u6_*.bin")])
ok = bad = 0; gap = []
for g in range(G):
    a, c = A[g], C[g]; n = min(len(a), len(c)); k = np.flatnonzero(a[:n] != c[:n]); k = int(k[0]) if len(k) else n
    rg = r[r["g"] == g]; diff = [int(b) for b, m in zip(rg["b"].tolist(), rg["m"].tolist()) if int(V[f"{b:016x}"][4]) != m]
    if not diff: bad += 1; print(f"st12chk3: game {g} leaves the control at move {k} with no board of differing masks"); continue
    pos = {int(b): i for i, b in enumerate(a.tolist()[::-1])}; pos = {b: len(a) - 1 - i for b, i in pos.items()}
    p = min(pos[b] for b in diff)
    if k - 1 >= p: ok += 1; gap.append(k - 1 - p)
    else: bad += 1; print(f"st12chk3: game {g} leaves the control at move {k}, before its first board of differing masks (move {p})")
gap = np.array(gap); print(f"st12chk3: {G} games: {ok} stay equal to the control up to their first board of differing st12i masks, {bad} do not; "
  f"the game leaves the control on that board in {(gap == 0).sum()}, later in {(gap > 0).sum()} (median {int(np.median(gap)) if len(gap) else 0} moves later)")
