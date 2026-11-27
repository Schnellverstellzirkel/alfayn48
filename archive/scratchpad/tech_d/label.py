# techniques agent D, 2026-11-20: label every board to move of a trace with its formation.
# Canonical frame: of the 8 symmetries, those that put the largest tile in cell 0 (corner), else 1 (edge), else 5 (centre); among them the one with the
# smallest bit mask of the top-4 cells, then top-6, then top-8 (ties of value broken by cell index in that frame).
# Out: npz with per board: game, t (move index), tile sum, empty cells, max exponent, corner flag,
# mask4/6/8 (canonical), pos8 (canonical cell of rank 1..8 as 8 nibbles), exps of the top 8 (8 nibbles).
import sys, numpy as np
src, out = sys.argv[1], sys.argv[2]
d = np.fromfile(src, dtype='<u8')
z = np.flatnonzero(d == 0)
if len(sys.argv) > 3: z = z[:int(sys.argv[3])]; d = d[:z[-1] + 1]
starts = np.concatenate(([0], z[:-1] + 1)); ends = z
# boards to move: even offsets inside each game (b0 x0 b1 x1 ... bT xT b_last)
gid_l, t_l, b_l, win = [], [], [], []
for g, (s, e) in enumerate(zip(starts, ends)):
    seg = d[s:e:2]; b_l.append(seg); gid_l.append(np.full(len(seg), g, np.int16)); t_l.append(np.arange(len(seg), dtype=np.int32))
    last = int(d[e - 1]); win.append(max((last >> (4 * i)) & 15 for i in range(16)) >= 15)
B = np.concatenate(b_l); G = np.concatenate(gid_l); T = np.concatenate(t_l); win = np.array(win)
print(len(win), "games,", win.sum(), "won,", len(B), "boards", flush=True)
# symmetries as permutations: new[i] = old[P[i]]
def perm(o):
    P = []
    for i in range(16):
        r, k = divmod(i, 4)
        if o & 4: r, k = k, r
        if o & 2: r = 3 - r
        if o & 1: k = 3 - k
        P.append(r * 4 + k)
    return np.array(P)
PS = [perm(o) for o in range(8)]
sh = np.arange(16, dtype=np.uint64) * np.uint64(4)
N = len(B); CH = 1 << 18; del d, b_l
res = {k: np.zeros(N, dt) for k, dt in (('sum', np.int32), ('emp', np.int8), ('mx', np.int8), ('corner', np.bool_),
                                         ('m4', np.uint16), ('m6', np.uint16), ('m8', np.uint16), ('pos8', np.uint32), ('ex8', np.uint32))}
w8 = (np.uint32(1) << (np.arange(8, dtype=np.uint32) * np.uint32(4)))
for a in range(0, N, CH):
    b = B[a:a + CH]; n = len(b)
    c = ((b[:, None] >> sh[None, :]) & np.uint64(15)).astype(np.int16)
    res['sum'][a:a + n] = np.where(c > 0, 1 << c, 0).sum(1)
    res['emp'][a:a + n] = (c == 0).sum(1)
    m = c.max(1); res['mx'][a:a + n] = m
    res['corner'][a:a + n] = (c[:, [0, 3, 12, 15]] == m[:, None]).any(1)
    best = np.full(n, np.iinfo(np.int64).max, np.int64); bp = np.zeros((n, 8), np.int64); bm = np.zeros((n, 3), np.int64)
    for P in PS:
        cc = c[:, P]
        key = cc.astype(np.int64) * 16 + (15 - np.arange(16))[None, :]
        o = np.argsort(-key, axis=1)[:, :8]
        # the largest tile goes to cell 0 (corner), 1 (edge) or 5 (centre), whichever this symmetry allows
        ok = np.isin(o[:, 0], (0, 1, 5))
        bits = (1 << o).astype(np.int64)
        m4 = bits[:, :4].sum(1); m6 = bits[:, :6].sum(1); m8 = bits.sum(1)
        k = (o[:, 0] << 48) | (m4 << 32) | (m6 << 16) | m8
        k = np.where(ok, k, np.iinfo(np.int64).max)
        sel = k < best
        best = np.where(sel, k, best); bp[sel] = o[sel]; bm[sel, 0] = m4[sel]; bm[sel, 1] = m6[sel]; bm[sel, 2] = m8[sel]
    res['m4'][a:a + n] = bm[:, 0]; res['m6'][a:a + n] = bm[:, 1]; res['m8'][a:a + n] = bm[:, 2]
    res['pos8'][a:a + n] = (bp.astype(np.uint32) * w8[None, :]).sum(1)
    ex = np.sort(c, axis=1)[:, ::-1][:, :8].astype(np.uint32)
    res['ex8'][a:a + n] = (ex * w8[None, :]).sum(1)
    print(a + n, flush=True)
np.savez(out, G=G, T=T, win=win, **res)
print("saved", out)
