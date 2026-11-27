# st12chk4.py OUTDIR CTL_TR GAMES (architecture agent 2026-11-26): the byte check of the st12i_c0.99 arm, read right. The control
# trace is a --tracex trace (b0 x0 b1 x1 ... bT xT b_last 0), so its boards are the even entries and x is the control's afterstate.
# Each game must equal the control up to a board st12i locates where the live mask and the c0.99 mask differ; there the control
# plays a move of the live mask and the arm a move of the c0.99 mask. Live masks: the board-list run (vis_live.log) on the arm's boards.
import sys, re, glob, numpy as np; sys.path.insert(0, "/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/adv"); from trmv import mv
od, ct, G = sys.argv[1], sys.argv[2], int(sys.argv[3])
def games(f, n):
    t = np.fromfile(f, dtype="<u8"); z = np.flatnonzero(t == 0)[:n]; s = np.concatenate([[0], z[:-1] + 1]); return [t[a:b] for a, b in zip(s, z)]
A, CX = games(od + "/arm.tr", G), games(ct, G)
V = {int(x[2], 16): int(x[4]) for x in (m.split() for m in re.findall(r"blist \d+ [0-9a-f]{16} \d \d+ [01] \d+ \d+", open(od + "/vis_live.log").read()))}
r = np.concatenate([np.fromfile(f, dtype=np.dtype([("b", "<u8"), ("m", "u1"), ("d", "u1"), ("s", "u1"), ("t", "u1"), ("g", "<u4")])) for f in glob.glob(od + "/rec/u6_*.bin")])
same = ok = 0; bad = []; outside = 0; widen = 0; nd = 0; empty = 0
for g in range(G):
    a, cx = A[g], CX[g]; c = cx[0::2]; n = min(len(a), len(c)); k = np.flatnonzero(a[:n] != c[:n])
    rg = r[r["g"] == g]; R = {}
    for b, m, d in zip(rg["b"].tolist(), rg["m"].tolist(), rg["d"].tolist()): R.setdefault(int(b), (m, d))
    if len(k) == 0: same += 1; continue
    k = int(k[0]); b = int(a[k - 1]); xc = int(cx[2 * (k - 1) + 1])
    dc = [d for d in range(4) if mv(b, d) == xc and mv(b, d) != b]
    if b not in R: bad.append((g, k, f"{b:016x}", "not a table-5 board")); continue
    ma, da = R[b]; ml = V.get(b, -1)
    first = next((i for i, x in enumerate(a[:k].tolist()) if int(x) in R and V.get(int(x), -1) != R[int(x)][0]), None)
    if ml == ma: bad.append((g, k, f"{b:016x}", f"masks agree ({ml}); first board of differing masks at move {first}")); continue
    # 2026-11-26 15:10: a table without advice there (mask 0) leaves the move to the search, so a move outside an empty mask is consistent
    if len(dc) != 1 or not (ml == 0 or ml >> dc[0] & 1) or not (ma == 0 or ma >> da & 1) or dc[0] == da or ml < 0: bad.append((g, k, f"{b:016x}", f"live mask {ml} control move {dc}, c0.99 mask {ma} arm move {da}")); continue
    ok += 1; nd += 1; empty += (ml == 0 or ma == 0); outside += not (ml >> da & 1); widen += (ma & ml) == ml and ma != ml
print(f"st12chk4: {G} games: {same} equal the control, {ok} leave it on an st12i board of differing masks (the control's move in the live mask, "
  f"the arm's in the c0.99 mask; the c0.99 set widens the live set on {widen}, the arm's move is outside the live set on {outside}; one of the two masks empty on {empty}), {len(bad)} otherwise")
for x in bad[:12]: print("st12chk4: BAD", x)
