# Stand-alone measurement for the design notes (read-only on the project's data).
# For real late-game boards: the cost of a full-width target (all spawns x all moves) against the sampled target,
# the variance the full-width target removes, and how many lookups land on entries still at the optimistic start (5000.0).
import numpy as np, sys, random
NET = '/mnt/steamlibrary/g2048math/nets/x14_f120.bin'
P = '/mnt/steamlibrary/g2048math/pools/'
POOLS = ['combo_w64b_16384.bin', 'entry_24576.bin', 'entry_28672.bin', 'entry_30720.bin', 'entry_31744.bin']
PER = int(sys.argv[1]) if len(sys.argv) > 1 else 120
PATS = ["012456", "456789", "012345", "234569", "01259a", "345678", "134567", "01489a"]
SPL = [24576, 28672, 30720, 31744, 32256, 32512, 32768]; TM = [5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10]; TIGHT = 3
T6 = 1 << 24; NP = 8
# row tables
RL = [0] * 65536; SL = [0] * 65536; RR = [0] * 65536; SR = [0] * 65536
def slide(cells):
    out = []; pend = 0; sc = 0
    for c in cells:
        if c == 0: continue
        if pend and pend == c and c != 15: out.append(c + 1); sc += 1 << (c + 1); pend = 0
        else:
            if pend: out.append(pend)
            pend = c
    if pend: out.append(pend)
    out += [0] * (4 - len(out)); return out, sc
for r in range(65536):
    c = [(r >> (4 * i)) & 15 for i in range(4)]
    o, s = slide(c); RL[r] = sum(o[i] << (4 * i) for i in range(4)); SL[r] = s
    o, s = slide(c[::-1]); o = o[::-1]; RR[r] = sum(o[i] << (4 * i) for i in range(4)); SR[r] = s
def transpose(b):
    o = 0
    for r in range(4):
        for c in range(4): o |= ((b >> (4 * (4 * c + r))) & 15) << (4 * (4 * r + c))
    return o
def move(b, d):
    t = transpose(b) if d >= 2 else b; o = 0; sc = 0
    for i in range(4):
        row = (t >> (16 * i)) & 0xFFFF
        if d & 1: o |= RR[row] << (16 * i); sc += SR[row]
        else: o |= RL[row] << (16 * i); sc += SL[row]
    return (transpose(o) if d >= 2 else o), sc
def stage(b):
    mx = 0; ne = 0; ts = 0
    for i in range(16):
        e = (b >> (4 * i)) & 15; mx = max(mx, e); ne += e == 0; ts += (1 << e) if e else 0
    if mx < 14: return 0
    if mx > 14: return 1
    k = sum(ts >= s for s in SPL)
    return TM[8 + k] if ne <= TIGHT else TM[k]
# the 64 placements: sym k reads cell perm[k][q] of the board at its own cell q
ident = list(range(16))
fh = [4 * (q // 4) + 3 - q % 4 for q in ident]; fv = [4 * (3 - q // 4) + q % 4 for q in ident]; tr = [4 * (q % 4) + q // 4 for q in ident]
comp = lambda f, g: [g[f[q]] for q in ident]          # out[q] = in[g[f[q]]]: apply g first, then f
perms = [ident, fh, fv, comp(fh, fv), tr, comp(fh, tr), comp(fv, tr), comp(fh, comp(fv, tr))]
PL = [(p, [perms[k][int(ch, 16)] for ch in PATS[p]]) for k in range(8) for p in range(NP)]   # (tuple, 6 cells low digit first)
ROWMASK = [[any(c // 4 == r for c in cells) for (_, cells) in PL] for r in range(4)]
COLMASK = [[any(c % 4 == r for c in cells) for (_, cells) in PL] for r in range(4)]
print('placements that touch row r   :', [sum(m) for m in ROWMASK], 'of 64')
print('placements that touch column c:', [sum(m) for m in COLMASK], 'of 64')
W = np.memmap(NET, dtype=np.float32, mode='r')
def entries(boards):            # (N, 64) global entry numbers
    B = np.array(boards, dtype=np.uint64); st = np.array([stage(b) for b in boards], dtype=np.int64)
    E = np.empty((len(boards), 64), dtype=np.int64)
    for j, (p, cells) in enumerate(PL):
        idx = np.zeros(len(boards), dtype=np.int64)
        for d, c in enumerate(cells): idx |= ((B >> np.uint64(4 * c)) & np.uint64(15)).astype(np.int64) << (4 * d)
        E[:, j] = (st * NP + p) * T6 + idx
    return E
def lookup(E):
    u, inv = np.unique(E.ravel(), return_inverse=True)
    return np.asarray(W[u])[inv].reshape(E.shape)
random.seed(5)
pos = []
for f in POOLS:
    bs = np.fromfile(P + f, dtype=np.uint64).tolist(); random.shuffle(bs)
    pos += [(f, b) for b in bs[:PER] if b]
# level 1: the move of the greedy player on each board
l1 = []; own = []
for i, (f, b) in enumerate(pos):
    for d in range(4):
        a, r = move(b, d)
        if a != b: l1.append((a, r)); own.append(i)
E1 = entries([a for a, _ in l1]); V1 = lookup(E1); own = np.array(own)
OI = np.float32(5000.0)
def val(Vrow, kappa=None):      # kappa None: as stored. Else an entry at 5000.0 reads as kappa x mean of the others
    if kappa is None: return float(Vrow.sum(dtype=np.float64))
    m = Vrow != OI; n = int(m.sum())
    if n == 0: return float(Vrow.sum(dtype=np.float64))
    s = float(Vrow[m].sum(dtype=np.float64)); return s + kappa * (64 - n) * s / n
res = {}
chosen = []
zc = []; zr = []; flip = {0.0: 0, 0.5: 0, 1.0: 0}; npos = 0
for i in range(len(pos)):
    ix = np.nonzero(own == i)[0]
    if len(ix) == 0: chosen.append(None); continue
    sc = [l1[j][1] + val(V1[j]) for j in ix]; b0 = int(np.argmax(sc)); chosen.append((l1[ix[b0]][0], sc[b0], val(V1[ix[b0]])))
    npos += 1
    for q, j in enumerate(ix): (zc if q == b0 else zr).append(int((V1[j] == OI).sum()))
    for k in flip:
        sk = [l1[j][1] + val(V1[j], k) for j in ix]
        flip[k] += int(np.argmax(sk)) != b0
print(f'{npos} boards. Lookups at exactly 5000.0 per afterstate: taken {np.mean(zc):.2f} of 64 (share of afterstates with one or more {np.mean(np.array(zc) > 0):.3f}), rejected {np.mean(zr):.2f} (share {np.mean(np.array(zr) > 0):.3f})')
print('the greedy move changes when an entry at 5000.0 reads as kappa x the mean of the other lookups of its afterstate:', {k: f'{100*v/npos:.1f}%' for k, v in flip.items()})
# level 2: every spawn of the taken afterstate, every move
l2 = {}; per = []
for i, ch in enumerate(chosen):
    if ch is None: continue
    a = ch[0]; emp = [c for c in range(16) if (a >> (4 * c)) & 15 == 0]; sp = []
    for c in emp:
        for t in (1, 2):
            s = a | (t << (4 * c)); mv = []
            for d in range(4):
                a2, r2 = move(s, d)
                if a2 != s: mv.append((d, a2, r2)); l2.setdefault(a2, len(l2))
            sp.append((c, t, mv))
    per.append((i, a, emp, sp))
keys = list(l2.keys()); E2 = entries(keys); V2 = lookup(E2)
rows = []
for (i, a, emp, sp) in per:
    ne = len(emp); pairs = sum(len(mv) for _, _, mv in sp); dist = {a2 for _, _, mv in sp for _, a2, _ in mv}
    best = []; prob = []; bestk = []
    for (c, t, mv) in sp:
        vs = [r2 + val(V2[l2[a2]]) for _, a2, r2 in mv]
        best.append(max(vs) if vs else 0.0); prob.append((0.9 if t == 1 else 0.1) / ne)
    best = np.array(best); prob = np.array(prob); b1 = float((best * prob).sum()); var = float((prob * (best - b1) ** 2).sum())
    # per-cell means (both tiles): the variance left when k cells are sampled without replacement and both tiles are read
    cm = best.reshape(ne, 2) @ np.array([0.9, 0.1]); vcell = float(cm.var()) if ne > 1 else 0.0
    allE = np.unique(np.concatenate([E2[l2[a2]] for a2 in dist])) if dist else np.array([], dtype=np.int64)
    # the sampled case: one spawn drawn with the game's probabilities
    j = np.random.RandomState(i).choice(len(sp), p=prob); oneE = [E2[l2[a2]] for _, a2, _ in sp[j][2]]
    oneE = np.unique(np.concatenate(oneE)) if oneE else np.array([], dtype=np.int64)
    # lookups left when the placements away from the changed line are shared (one common sum per direction and line)
    sh = 0
    for a2 in dist: sh += 64   # filled below with the line rule
    stg = {stage(a2) for a2 in dist}
    z2 = np.mean([(V2[l2[a2]] == OI).sum() for a2 in dist]) if dist else 0
    rows.append((ne, len(sp), pairs, len(dist), len(allE), len(np.unique(allE >> 3)), len(oneE), len(np.unique(oneE >> 3)), len(sp[j][2]), b1 - chosen[i][2], var, vcell, len(stg), z2, pos[i][0]))
R = np.array([r[:14] for r in rows], dtype=np.float64); names = [r[14] for r in rows]
def show(tag, m):
    x = R[m]
    if len(x) == 0: return
    print(f'{tag}: {len(x)} positions, empty cells {x[:,0].mean():.2f}, spawn boards {x[:,1].mean():.1f}, legal (spawn, move) pairs {x[:,2].mean():.1f}, distinct afterstates {x[:,3].mean():.1f}')
    print(f'   full width: distinct entries {x[:,4].mean():.0f}, distinct 32-byte sectors {x[:,5].mean():.0f} | one sampled spawn: afterstates {x[:,8].mean():.2f}, distinct entries {x[:,6].mean():.0f}, sectors {x[:,7].mean():.0f} | sector ratio {x[:,5].sum()/x[:,7].sum():.2f}')
    print(f'   spawn sd of the sampled target {np.sqrt(x[:,10].mean()):.0f}, rms of (B1 - V) {np.sqrt((x[:,9]**2).mean()):.0f}, mean {x[:,9].mean():.0f} | sd between cells (both tiles read) {np.sqrt(x[:,11].mean()):.0f} | positions whose siblings use 2 or more tables {np.mean(x[:,12] > 1):.3f} | lookups at 5000.0 per sibling afterstate {x[:,13].mean():.2f}')
show('all', np.ones(len(R), dtype=bool))
for f in POOLS: show(f, np.array([n == f for n in names]))
for ne in range(1, 9): 
    m = R[:, 0] == ne
    if m.sum() >= 5: print(f'  empty cells {ne}: share {m.mean():.3f}, distinct afterstates {R[m,3].mean():.1f}, sectors {R[m,5].mean():.0f} against {R[m,7].mean():.0f}')
# variance of the k-cell estimator, pooled: Var = vcell * (ne - k) / (k * (ne - 1)) (sampling without replacement)
for k in (1, 2, 3, 4):
    v = [r[11] * (r[0] - k) / (k * (r[0] - 1)) if r[0] > k else 0.0 for r in rows]
    c = [2 * min(k, r[0]) / r[1] for r in rows]
    print(f'k = {k} cells with both tiles: sd of the target {np.sqrt(np.mean(v)):.0f}, share of the spawn boards read {np.mean(c):.2f}')
