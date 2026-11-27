# tree.py DATA MAXLEAVES MINLEAF [FEATSET]: ID3-style tree whose leaves hold a move order (the first legal move of the order is played).
# Grown best-first on the exact error (boards where the played move is outside the table's mask). Train on even games, test on odd.
import numpy as np, sys, heapq, os; sys.path.insert(0, sys.path[0]); import rl
D = rl.load_rec(sys.argv[1]) if 'rec' in sys.argv[1] else rl.load(sys.argv[1]);
if os.environ.get('HARD'): D = {k: v[((D['s'] % 256) < 128) == (os.environ['HARD'] == '1')] for k, v in D.items()}   # 1 = the first 128 after each multiple of 256, 0 = the rest
if os.environ.get('UNCOV') == '1': D = {k: v[D['ci'] == 15] for k, v in D.items()}
ML = int(sys.argv[2]); MINLEAF = int(sys.argv[3]); FS = sys.argv[4] if len(sys.argv) > 4 else 'all'
F = rl.features(D)
if os.environ.get('PAIRW'): F |= rl.pairfeat(D, np.load(os.environ['PAIRW']))
names = [k for k in F if FS == 'all' or (FS == 'moves' and not k.startswith('c')) or (FS == 'cells' and (k.startswith('c') and k[1:].isdigit() or k.startswith('leg')))]
X = np.stack([F[k].astype(np.int16) for k in names], 1); OKB = rl.permok(D); OK = OKB.astype(np.int32); AR = np.arange(24)
tr = np.where(D['g'] % 2 == 0)[0]; te = np.where(D['g'] % 2 == 1)[0]
def best(idx): s = OK[idx].sum(0); k = int(s.argmax()); return k, len(idx) - int(s[k])
import os
GINI = os.environ.get('CRIT', 'gini') == 'gini'
mm = np.stack([(D['m'] >> d) & 1 for d in range(4)], 1).astype(np.float64); Y = mm / mm.sum(1, keepdims=True)   # soft labels: uniform on the mask
def imp(cs, n): return n - (cs ** 2).sum(-1) / np.maximum(n, 1)
def split(idx):
    if GINI: return split_g(idx)
    k0, e0 = best(idx); bv = (0, None)
    for fi in range(X.shape[1]):
        x = X[idx, fi]; vmax = int(x.max()) + 1
        if vmax < 2 or x.min() == x.max(): continue
        o = OKB[idx]; cnt = np.bincount((x.astype(np.int64)[:, None] * 24 + AR)[o], minlength=vmax * 24).reshape(vmax, 24); nv = np.bincount(x, minlength=vmax); cl = np.cumsum(cnt, 0); nl = np.cumsum(nv)
        a = nl[:-1]; b = len(idx) - a; e = (a - cl[:-1].max(1)) + (b - (cl[-1][None, :] - cl[:-1]).max(1))
        e = np.where((a >= MINLEAF) & (b >= MINLEAF), e, 1 << 60); v = int(e.argmin())
        if e0 - e[v] > bv[0]: bv = (int(e0 - e[v]), (fi, v))
    return bv
def split_g(idx):
    y = Y[idx]; tot = y.sum(0); n = len(idx); i0 = imp(tot, n); bv = (0, None)
    for fi in range(X.shape[1]):
        x = X[idx, fi]; vmax = int(x.max()) + 1
        if x.min() == x.max(): continue
        cnt = np.stack([np.bincount(x, weights=y[:, d], minlength=vmax) for d in range(4)], 1); nv = np.bincount(x, minlength=vmax)
        cl = np.cumsum(cnt, 0)[:-1]; nl = np.cumsum(nv)[:-1]; e = imp(cl, nl) + imp(tot[None, :] - cl, n - nl)
        e = np.where((nl >= MINLEAF) & (n - nl >= MINLEAF), e, 1e18); v = int(e.argmin())
        if i0 - e[v] > bv[0] + 1e-9: bv = (float(i0 - e[v]), (fi, v))
    return bv
nodes = []   # (fi, v, left, right) or ('leaf', perm)
def node(idx):
    g, sp = split(idx); nid = len(nodes); nodes.append(('leaf', best(idx)[0])); return (-g, nid, idx, sp)
heap = [node(tr)]; nleaf = 1
while heap and nleaf < ML:
    g, nid, idx, sp = heapq.heappop(heap)
    if sp is None or g >= 0: continue
    fi, v = sp; x = X[idx, fi]; L = node(idx[x <= v]); R = node(idx[x > v]); nodes[nid] = (fi, v, L[1], R[1]); heapq.heappush(heap, L); heapq.heappush(heap, R); nleaf += 1
def predict(rows):
    out = np.zeros(len(rows), np.int64); st = [(0, np.arange(len(rows)))]
    while st:
        nid, r = st.pop(); n = nodes[nid]
        if n[0] == 'leaf': out[r] = n[1]; continue
        x = X[rows[r], n[0]]; st.append((n[2], r[x <= n[1]])); st.append((n[3], r[x > n[1]]))
    return out
for nm, rows in (('train', tr), ('test', te)):
    k = predict(rows); err = 1 - OK[rows, k]; print(f"{nm}: {len(rows)} boards, {nleaf} leaves, exact {100 * (1 - err.mean()):.3f}%, exceptions {1e6 * err.mean():.0f} per million boards")
if '--show' in sys.argv:
    def show(nid, dep):
        n = nodes[nid]
        if n[0] == 'leaf': print('  ' * dep + 'play ' + ''.join('LRUD'[d] for d in rl.PERMS[n[1]])); return
        print('  ' * dep + f'{names[n[0]]} <= {n[1]}'); show(n[2], dep + 1); print('  ' * dep + f'{names[n[0]]} > {n[1]}'); show(n[3], dep + 1)
    show(0, 0)

# exactness by layer (coordinator): tile-sum band, arrangement, mask size, on the test games
k = predict(te); ok = OK[te, k]; s_ = D['s'][te]; j_ = D['j'][te] if 'j' in D else np.zeros(len(te), int); ms = np.array([bin(v).count('1') for v in range(16)])[D['m'][te]]
print('by tile sum (test):', ' '.join(f"{lo}:{100 * ok[(s_ >= lo) & (s_ < lo + 128)].mean():.1f}%/{((s_ >= lo) & (s_ < lo + 128)).sum()}" for lo in range(31744, 32768, 128) if ((s_ >= lo) & (s_ < lo + 128)).sum()))
import collections
print('by arrangement (test, top 6):', ' '.join(f"j{j}:{100 * ok[j_ == j].mean():.1f}%/{(j_ == j).sum()}" for j, _ in collections.Counter(j_).most_common(6)))
print('1-move masks by tile sum (test):', ' '.join(f"{lo}:{100 * ok[(s_ >= lo) & (s_ < lo + 128) & (ms == 1)].mean():.1f}%" for lo in range(31744, 32768, 128) if ((s_ >= lo) & (s_ < lo + 128) & (ms == 1)).sum()))
print('by mask size (test):', ' '.join(f"{q}:{100 * ok[ms == q].mean():.1f}%/{(ms == q).sum()}" for q in (1, 2, 3)))
lf = np.zeros(len(te), int); st = [(0, np.arange(len(te)))]
while st:
    nid, r = st.pop(); n = nodes[nid]
    if n[0] == 'leaf': lf[r] = nid; continue
    x = X[te[r], n[0]]; st.append((n[2], r[x <= n[1]])); st.append((n[3], r[x > n[1]]))
ex = collections.Counter(); tot = collections.Counter(lf.tolist()); bad = collections.Counter(lf[ok == 0].tolist())
exact_leaves = [n for n in tot if bad[n] == 0]; print(f"leaves exact on every test board: {len(exact_leaves)} of {len(tot)}, holding {100 * sum(tot[n] for n in exact_leaves) / len(te):.1f}% of test boards")
# rule + exception list (Lemma 151 form, on our own reach): the exceptions are the distinct even-game boards where the rule's move is
# outside the mask; on the odd games a board seen in the even games is played exactly (its exception, or the rule that was right there)
ktr = predict(tr); badtr = OK[tr, ktr] == 0; E = np.unique(D['tb'][tr][badtr]); seen = np.isin(D['tb'][te], np.unique(D['tb'][tr]))
okte = OK[te, k] == 1; comb = np.where(seen, True, okte)
print(f"rule + exceptions: {len(E)} distinct exception boards from the even games ({len(np.unique(D['tb'][tr]))} distinct even boards); odd boards seen {100 * seen.mean():.1f}%, "
      f"rule exact on unseen odd boards {100 * okte[~seen].mean():.2f}%, combined exact on odd boards {100 * comb.mean():.2f}%, non-exact moves per odd game {(~comb).sum() / len(np.unique(D['g'][te])):.1f}")

# compression (coordinator): the rule costs about 3 bytes a leaf (feature, threshold, move order); coding the table's answer given the rule
# costs H(p) + p log2(3) bits a state at an exception rate p (a flag, then the right move among the others). The files hold 0.48 bits a state.
p = 1 - OK[te, k].mean(); Hp = -(p * np.log2(p) + (1 - p) * np.log2(1 - p)) if 0 < p < 1 else 0.0
print(f"compression: rule {3 * nleaf} bytes; exception rate {p:.4f}, code {Hp + p * np.log2(3):.3f} bits a state against 0.48 for the files")
# EXPORT=DIR (play arm, coordinator 2026-11-24): the tree (names.txt, nodes.txt: id fi v left right / id -1 perm -1 -1), the exceptions of the even
# games (exc.bin: u64 board in the table's frame, u64 mask), the coarse classes seen in the even games (cls.bin: 27 bytes a class), and the
# tree's move order on the first 200,000 boards (chk.bin: u64 board, u64 lw, u64 packed, u64 perm) for the byte check of the Rust port
if os.environ.get('EXPORT'):
    E_ = os.environ['EXPORT']; os.makedirs(E_, exist_ok=True)
    open(f'{E_}/names.txt', 'w').write('\n'.join(names) + '\n')
    with open(f'{E_}/nodes.txt', 'w') as fo:
        for i, n in enumerate(nodes): fo.write(f"{i} -1 {n[1]} -1 -1\n" if n[0] == 'leaf' else f"{i} {n[0]} {n[1]} {n[2]} {n[3]}\n")
    bad_rows = tr[OK[tr, predict(tr)] == 0]; tbx = D['tb'][bad_rows]; mx_ = D['m'][bad_rows].astype(np.uint64)
    uu, ii = np.unique(tbx, return_index=True); np.stack([uu, mx_[ii]], 1).astype('<u8').tofile(f'{E_}/exc.bin')
    Cc = rl.cells(D['tb'][tr]).astype(np.int64); sm_ = np.where(Cc < 8, Cc, 0)
    key = np.hstack([np.where(Cc >= 8, Cc, 0), Cc[:, 4:8], np.stack([(sm_[:, 8:] == v).sum(1) for v in range(1, 8)], 1)]).astype(np.uint8)
    np.unique(key, axis=0).tofile(f'{E_}/cls.bin')
    r = np.arange(min(200000, len(D['tb']))); a_ = np.fromfile(sys.argv[1], dtype='<u8')[:len(r) * 4].reshape(-1, 4)
    np.stack([a_[:, 0], a_[:, 3], a_[:, 1], predict(r).astype(np.uint64)], 1).astype('<u8').tofile(f'{E_}/chk.bin')
    print(f"exported to {E_}: {len(nodes)} nodes, {len(uu)} exceptions, {len(np.unique(key, axis=0))} seen classes")
# GATE=1 (techniques A, 2026-11-24, after the -67 play read): play the rule only in leaves with no error on the even games and at least N even
# boards; elsewhere the search plays. On odd boards not seen in the even games (the boards play meets): the share the gate passes and its errors.
if os.environ.get('GATE'):
    ltr = np.zeros(len(tr), int); st = [(0, np.arange(len(tr)))]
    while st:
        nid, r = st.pop(); n = nodes[nid]
        if n[0] == 'leaf': ltr[r] = nid; continue
        x = X[tr[r], n[0]]; st.append((n[2], r[x <= n[1]])); st.append((n[3], r[x > n[1]]))
    ntr = collections.Counter(ltr.tolist()); btr = collections.Counter(ltr[badtr].tolist()); ng = len(np.unique(D['g'][te])); un = ~seen
    for N in (20, 50, 100, 300, 1000, 3000):
        for eb in (0.0, 0.001, 0.005):
            g = np.array([ntr[l] >= N and btr[l] <= eb * ntr[l] for l in lf]); p = g & un
            print(f"gate N {N} train error <= {eb}: {sum(1 for l in ntr if ntr[l] >= N and btr[l] <= eb * ntr[l])} leaves; unseen odd boards passed {100 * p.sum() / max(un.sum(), 1):.1f}% "
                  f"({p.sum() / ng:.1f} a game), errors there {100 * (1 - okte[p].mean()) if p.sum() else 0:.3f}% = {(p & ~okte).sum() / ng:.3f} a game; "
                  f"all odd boards passed or seen {100 * (seen | g).mean():.1f}%")
# CURVE (coordinator 2026-11-24): errors a game left on the odd games against bytes stored = 3 bytes a leaf + 9 bytes an exception (u64 board,
# u8 mask), the exceptions being the even games' error boards taken heaviest first (most visits in the even games). Same with the gate: ungated
# boards are also counted, as table boards that must be stored (9 bytes each, distinct even boards in failing leaves), and their odd errors are 0
# only when seen.
if os.environ.get('GATE'):
    if os.environ.get('EXPORT'):
        for N in (1000, 3000):
            with open(f"{os.environ['EXPORT']}/gate{N}.txt", 'w') as fo: fo.write(''.join(f"{l}\n" for l in sorted(ntr) if ntr[l] >= N and btr[l] <= 0.005 * ntr[l]))
    tbtr = D['tb'][tr]; ebd, ecnt = np.unique(tbtr[badtr], return_counts=True); order = ebd[np.argsort(-ecnt)]; tbte = D['tb'][te]; bad_te = ~okte
    print(f"curve: {len(ebd)} distinct error boards in the even games, visits {ecnt.sum()}, seen once {(ecnt == 1).sum()}")
    for K in [0, 1000, 3000, 10000, 30000, 100000, 300000, len(order)]:
        K = min(K, len(order)); cov = np.isin(tbte, order[:K]); left = (bad_te & ~cov).sum() / ng
        print(f"  curve K {K}: store {(3 * nleaf + 9 * K) / 1e6:.3f} MB, errors a game left {left:.2f}")
