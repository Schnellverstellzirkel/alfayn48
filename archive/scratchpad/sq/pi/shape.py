# shape (Lean 2026-11-27): layout classes and who plays, rank 1-2 games (uni6x stage) against 3,000 controls, 28672..30720
import collections, numpy as np, random
L = '/mnt/steamlibrary/g2048math/lean_sq'
grp = {int(a): b for a, b in (l.split() for l in open(f'{L}/decs_groups.txt'))}
rows = collections.defaultdict(list)
for fn in ('decs0.txt', 'decs.txt'):
    for l in open(f'{L}/{fn}'):
        p = l.split(); g = int(p[0])
        if grp[g] == 'c1': continue
        rows[g].append((int(p[2]), int(p[3]), int(p[4]), int(p[6], 16), int(p[7], 16)))
for g in rows: rows[g].sort()
SY = []
for t in range(8):
    def f(r, c, t=t):
        if t & 1: c = 3 - c
        if t & 2: r = 3 - r
        if t & 4: r, c = c, r
        return r * 4 + c
    SY.append([f(i // 4, i % 4) for i in range(16)])
def canon(b):
    n = [(b >> (4 * i)) & 15 for i in range(16)]; best = None
    for m in SY:
        v = [0] * 16
        for i in range(16): v[m[i]] = n[i]
        key = tuple(v[:2])  # prefer the largest tile at 0 and the next at 1
        sc = (v[0], v[1], v[4])
        if best is None or sc > best[0]: best = (sc, v)
    return best[1]
def feats(b):
    v = canon(b); order = sorted(range(16), key=lambda i: (-v[i], i))
    return {'shape6': tuple(order[:6]), 'empty': tuple(i for i in range(16) if v[i] == 0), 'small': tuple(i for i in range(16) if 0 < v[i] < 6),
            'tail8': tuple(order[6:9])}
c0 = [g for g in rows if grp[g] == 'c0']; ct = [g for g in rows if grp[g] == 'ctrl']
def tvd(A, B):
    ca, cb = collections.Counter(A), collections.Counter(B); return 0.5 * sum(abs(ca[k] / len(A) - cb[k] / len(B)) for k in set(ca) | set(cb))
random.seed(5)
for S in (28672, 29184, 29696, 30208, 30464, 30592, 30656, 30720):
    F = {}
    for g in c0 + ct:
        r = next((x for x in rows[g] if x[1] >= S), None)
        if r: F[g] = feats(r[3])
    out = []
    for key in ('shape6', 'tail8', 'empty', 'small'):
        A = [F[g][key] for g in c0 if g in F]; B = [F[g][key] for g in ct if g in F]; d = tvd(A, B)
        nul = []
        for _ in range(100):
            s = random.sample(B, len(A)); nul.append(tvd(s, B))
        nul = np.array(nul); out.append(f"{key} {d:.3f} (null {nul.mean():.3f}, p95 {np.percentile(nul, 95):.3f})")
    print(f"{S}: TVD cases vs controls: " + "; ".join(out))
# who plays: share of moves by source, by window
tab = {0: 'sq8y', 1: 'uni8q', 2: 'st11k', 3: 'uni6x', 4: 'st13c', 5: 'st12i', 6: 'search'}
for lo, hi in ((28672, 29696), (29696, 30592), (30592, 30720), (30720, 30848)):
    o = []
    for nm, G in (('cases', c0), ('controls', ct)):
        c = collections.Counter(); n = 0
        for g in G:
            for x in rows[g]:
                if lo <= x[1] < hi: c[x[2]] += 1; n += 1
        o.append(f"{nm} " + " ".join(f"{tab[k]} {c[k] / n:.3f}" for k in sorted(c)))
    print(f"moves by source {lo}..{hi}: " + " | ".join(o))
