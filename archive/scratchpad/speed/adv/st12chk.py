# architecture agent 2026-11-26: st12chk.py ARM_TR CTL_TR RECDIR GAMES OUTDIR: the byte check of the st12i_c0.99 arm.
# Each arm game must equal the control game, or leave it first on a board that st12i (table 5) locates. Writes OUTDIR/div.bin
# (the boards where a game leaves the control, in game order) and OUTDIR/vis.bin (every distinct table-5 board the arm played).
import sys, glob, numpy as np
at, ct, rd, G, od = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4]), sys.argv[5]
def games(f, n):
    t = np.fromfile(f, dtype="<u8"); z = np.flatnonzero(t == 0)[:n]; s = np.concatenate([[0], z[:-1] + 1]); return [t[a:b] for a, b in zip(s, z)]
A, C = games(at, G), games(ct, G); assert len(A) == G and len(C) == G
r = np.concatenate([np.fromfile(f, dtype=np.dtype([("b", "<u8"), ("m", "u1"), ("d", "u1"), ("s", "u1"), ("t", "u1"), ("g", "<u4")])) for f in glob.glob(rd + "/u6_*.bin")])
print(f"st12chk: {len(r)} table-5 records in {len(np.unique(r['g']))} games, {len(np.unique(r['b']))} distinct boards")
loc = {}
for g in np.unique(r["g"]): loc[int(g)] = set(r["b"][r["g"] == g].tolist())
same = 0; div = []; bad = []
for g in range(G):
    a, c = A[g], C[g]; n = min(len(a), len(c)); k = np.flatnonzero(a[:n] != c[:n])
    if len(k) == 0:
        if len(a) == len(c): same += 1; continue
        bad.append((g, "same boards, other length")); continue
    k = int(k[0]); assert k > 0, "first board differs"; b = int(a[k - 1])
    if b in loc.get(g, set()): div.append((g, b, int(a[k]), int(c[k])))
    else: bad.append((g, f"leaves the control on {b:016x}, not a table-5 board"))
print(f"st12chk: {G} games: {same} equal the control, {len(div)} leave it on a table-5 board, {len(bad)} leave it elsewhere")
for x in bad[:10]: print("st12chk: BAD", x)
np.array([d[1] for d in div], dtype="<u8").tofile(od + "/div.bin")
np.save(od + "/div.npy", np.array(div, dtype=np.uint64)); np.unique(r["b"]).astype("<u8").tofile(od + "/vis.bin")
