# onset (Lean 2026-11-27): the move that first breaks the structure in rank 1-2 games, against controls (decs.txt, 30208..32640).
# defect(board): the 16384 off its corner, or the 8192 not next to it along its edge, or a stranded big tile (256+, not the largest,
# with no neighbour as large as itself). Onset = a move from a board with no defect to an afterstate with one.
import collections, numpy as np
L = '/mnt/steamlibrary/g2048math/lean_sq'
grp = dict(l.split() for l in open(f'{L}/decs_groups.txt')); grp = {int(k): v for k, v in grp.items()}
ho = [list(map(int, l.split())) for l in open(f'{L}/handoff.txt')]
exs = {}
for r in ho:
    if r[2] in (0, 1) and r[4] == 1 and r[6] > 0 and r[7] == 0 and r[0] not in exs: exs[r[0]] = r[6]
G, K, S, SRC, LG, Bb, Yy, W = [], [], [], [], [], [], [], []
for l in open(f'{L}/decs.txt'):
    p = l.split(); G.append(int(p[0])); W.append(int(p[1])); K.append(int(p[2])); S.append(int(p[3])); SRC.append(int(p[4])); LG.append(int(p[5])); Bb.append(int(p[6], 16)); Yy.append(int(p[7], 16))
G, K, S, SRC, LG, W = map(np.array, (G, K, S, SRC, LG, W)); Bb = np.array(Bb, np.uint64); Yy = np.array(Yy, np.uint64)
def nibs(x): return np.stack([(x >> np.uint64(4 * i)) & np.uint64(15) for i in range(16)], 1).astype(np.int8)
def defect(x):
    n = nibs(x); mx = n.max(1); g = n.reshape(-1, 4, 4).astype(np.int16)
    p14 = np.argmax(n == 14, 1); has14 = (n == 14).any(1); p13 = np.argmax(n == 13, 1); has13 = (n == 13).any(1)
    c16 = np.isin(p14, [0, 3, 12, 15]) & has14
    r14, c14, r13, c13 = p14 // 4, p14 % 4, p13 // 4, p13 % 4
    adj = (np.abs(r14 - r13) + np.abs(c14 - c13)) == 1; edge = ((r14 == r13) & ((r14 == 0) | (r14 == 3))) | ((c14 == c13) & ((c14 == 0) | (c14 == 3)))
    p8bad = has13 & ~(adj & edge)
    pad = np.pad(g, ((0, 0), (1, 1), (1, 1))); nb = np.maximum.reduce([pad[:, :-2, 1:-1], pad[:, 2:, 1:-1], pad[:, 1:-1, :-2], pad[:, 1:-1, 2:]])
    strand = ((g >= 8) & (g < mx[:, None, None]) & (nb < g)).any((1, 2))
    return (has14 & ~c16) | p8bad | strand, ~c16 & has14, p8bad, strand
db, _, _, _ = defect(Bb); dy, dc, d8, dst = defect(Yy)
on = ~db & dy
print(f"{len(G)} moves in {len(set(G))} games; onsets {on.sum()}")
tab = {0: 'sq8y', 1: 'uni8q', 2: 'st11k', 3: 'uni6x', 4: 'st13c', 5: 'st12i', 6: 'search'}
idx = collections.defaultdict(list)
for i, g in enumerate(G): idx[g].append(i)
def stage(s): return 'st11k <30720' if s < 30720 else ('uni6x 30720' if s < 31744 else 'uni8q 31744')
# per onset: healed within 40 moves (a later board with no defect)?
heal = np.zeros(len(G), bool)
for g, ii in idx.items():
    ii = np.array(ii); dbg = db[ii]
    for j in np.flatnonzero(on[ii]): heal[ii[j]] = (~dbg[j + 1:j + 41]).any()
for nm in ('ctrl', 'c0', 'c1'):
    gg = [g for g in idx if grp[g] == nm]; ii = np.concatenate([idx[g] for g in gg]); m = on[ii]
    print(f"\n== {nm}: {len(gg)} games, {len(ii)} moves, onsets {m.sum()} ({m.sum() / len(gg):.2f} a game), healed within 40 moves {heal[ii][m].mean():.3f}")
    for st in ('st11k <30720', 'uni6x 30720', 'uni8q 31744'):
        sel = ii[np.array([stage(s) == st for s in S[ii]])]; mm = on[sel]
        if not len(sel): continue
        c = collections.Counter(SRC[sel][mm]); h = collections.Counter(SRC[sel][mm & ~heal[sel]])
        print(f"   {st}: onsets per game {mm.sum() / len(gg):.3f}, not healed per game {(mm & ~heal[sel]).sum() / len(gg):.3f}; by source (onsets / not healed): " + ", ".join(f"{tab[k]} {c[k]}/{h[k]}" for k in sorted(c)))
# the decisive onset in each case: the last onset before the exit not followed by a defect-free board before the exit
print("\n== the decisive onset of each case (the structure stays broken from it to the exit)")
dec = []
for g, ii in idx.items():
    if grp[g] == 'ctrl' or g not in exs: continue
    ii = [i for i in ii if S[i] < exs[g]]
    if not ii: continue
    js = [j for j, i in enumerate(ii) if on[i] and not (~db[np.array(ii[j + 1:], dtype=int)]).any()] if ii else []
    if js: dec.append(ii[js[-1]])
dec = np.array(dec); print(f"   found in {len(dec)} of {sum(1 for g in idx if grp[g] != 'ctrl' and g in exs)} cases")
nleg = np.array([bin(x).count('1') for x in LG[dec]])
for st in ('st11k <30720', 'uni6x 30720', 'uni8q 31744'):
    m = np.array([stage(s) == st for s in S[dec]])
    if not m.any(): continue
    c = collections.Counter(SRC[dec][m]); kinds = collections.Counter(('16384 off' if dc[i] else ('8192 off' if d8[i] else 'stranded')) for i in dec[m])
    sums = collections.Counter(s // 64 * 64 for s in S[dec][m])
    print(f"   {st}: {m.sum()}; by source " + ", ".join(f"{tab[k]} {v}" for k, v in sorted(c.items())) + f"; kind {dict(kinds)}; one legal move {np.sum(nleg[m] == 1)}")
    print(f"      sums by 64: " + ", ".join(f"{k}: {v}" for k, v in sorted(sums.items())))
np.save(f'{L}/onset_dec.npy', dec)
with open(f'{L}/onset_dec.txt', 'w') as f:
    for i in dec: f.write(f"{G[i]} {W[i]} {K[i]} {S[i]} {SRC[i]} {LG[i]} {int(Bb[i]):016x} {int(Yy[i]):016x} {int(dc[i])}{int(d8[i])}{int(dst[i])}\n")
