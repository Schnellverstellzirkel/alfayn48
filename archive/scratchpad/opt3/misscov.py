# data agent 2026-11-25: which mask cuts hold architecture's store misses from empty (msplay files: TABLE GAME MOVE SUM BOARD MASK INSET),
# keyed by the least of the 8 turns; reference path = at or before the game's first difference in trcmp_all.txt (or the game is absent).
import numpy as np, glob, sys, re
A = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/adv'; S = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3'
def fsym(b, k):
    if k & 4:
        a = (b & np.uint64(0xF0F00F0FF0F00F0F)) | ((b & np.uint64(0x0000F0F00000F0F0)) << np.uint64(12)) | ((b & np.uint64(0x0F0F00000F0F0000)) >> np.uint64(12))
        b = (a & np.uint64(0xFF00FF0000FF00FF)) | ((a & np.uint64(0x00FF00FF00000000)) >> np.uint64(24)) | ((a & np.uint64(0x00000000FF00FF00)) << np.uint64(24))
    if k & 1: b = ((b & np.uint64(0xF000F000F000F000)) >> np.uint64(12)) | ((b & np.uint64(0x0F000F000F000F00)) >> np.uint64(4)) | ((b & np.uint64(0x00F000F000F000F0)) << np.uint64(4)) | ((b & np.uint64(0x000F000F000F000F)) << np.uint64(12))
    if k & 2: b = (b >> np.uint64(48)) | ((b >> np.uint64(16)) & np.uint64(0xFFFF0000)) | ((b << np.uint64(16)) & np.uint64(0xFFFF00000000)) | (b << np.uint64(48))
    return b
def canon(x): c = x.copy(); [np.minimum(c, fsym(x, k), out=c) for k in range(1, 8)]; return c
rows = []
for f in sorted(glob.glob(A + '/msplay_c*.txt')):
    for l in open(f):
        p = l.split()
        if p[0] != 'msplay': continue
        rows.append((int(p[1]), int(p[2]), int(p[3]), int(p[4]), int(p[5], 16), int(p[7])))
first = {}
for l in open(A + '/trcmp_all.txt'):
    m = re.match(r'game (\d+) .* move (\d+) sum (\d+) table (\d+) board ([0-9a-f]+)', l)
    if m: first[int(m.group(1))] = (int(m.group(2)), int(m.group(4)), int(m.group(5), 16))
tab = np.array([r[0] for r in rows]); game = np.array([r[1] for r in rows]); mv = np.array([r[2] for r in rows]); sm = np.array([r[3] for r in rows])
key = canon(np.array([r[4] for r in rows], dtype=np.uint64)); ref = np.array([(g not in first) or (m <= first[g][0]) for g, m in zip(game, mv)])
fd = {g: v for g, v in first.items()}; fk = canon(np.array([v[2] for v in fd.values()], dtype=np.uint64)); ft = np.array([v[1] for v in fd.values()])
print(len(rows), 'miss lines,', len(np.unique(game)), 'games; on the reference path', int(ref.sum()), '; first differences', len(fd))
def load(path): d = np.memmap(path, dtype=np.dtype([('b', '<u8'), ('m', 'u1')]), mode='r'); return np.array(d['b'])
def held(st, q): i = np.searchsorted(st, q); i[i >= len(st)] = len(st) - 1; return st[i] == q
for t, names in ((1, ['u8m_Call.mask9', 'u8m_D.mask9']), (3, ['u6m_A9999.mask9', 'u6m_D.mask9'])):
    s = tab == t; hs = []
    for nm in names:
        st = load(S + '/' + nm); h = held(st, key[s]); hs.append(h); hf = held(st, fk[ft == t])
        line = f'table {t} {nm} ({len(st)} boards): holds {h.sum()} of {s.sum()} miss lines ({100*h.mean():.1f}%), reference path {h[ref[s]].sum()} of {ref[s].sum()}, own path {h[~ref[s]].sum()} of {(~ref[s]).sum()}; first differences {hf.sum()} of {len(hf)}'
        if nm.endswith('_D.mask9'):
            w = np.fromfile(S + '/' + nm + '.w', dtype='<f4'); i = np.searchsorted(st, key[s][h]); lw = -np.log2(w[i]); line += '; held visit 2^-x, x quartiles ' + ' '.join(f'{q:.1f}' for q in np.percentile(lw, [25, 50, 75, 100])) if h.any() else ''
        print(line); del st
    u = hs[0] | hs[1]; print(f'table {t} union: holds {u.sum()} of {s.sum()} ({100*u.mean():.1f}%), reference path {u[ref[s]].sum()} of {ref[s].sum()}')
    # by tile sum above the stage entry
    e = 31744 if t == 1 else 30720; d = sm[s] - e
    for lo, hi in ((0, 16), (16, 256), (256, 100000)):
        z = (d >= lo) & (d < hi); print(f'   sum entry+{lo}..{hi}: {z.sum()} lines, D holds {hs[1][z].sum()}, union {u[z].sum()}')
