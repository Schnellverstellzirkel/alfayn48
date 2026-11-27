# onb (Lean 2026-11-27): the boards of the decisive onsets in 30592..30847 against control boards at the same tile sum (+-4)
import collections, numpy as np
L = '/mnt/steamlibrary/g2048math/lean_sq'
grp = {int(a): b for a, b in (l.split() for l in open(f'{L}/decs_groups.txt'))}
dec = [l.split() for l in open(f'{L}/onset_dec.txt')]
dec = [d for d in dec if 30592 <= int(d[3]) < 30848 and grp[int(d[0])] == 'c0']
def f(b):
    n = [(b >> (4 * i)) & 15 for i in range(16)]; g = [n[i * 4:i * 4 + 4] for i in range(4)]
    emp = n.count(0); pairs = sum(1 for r in range(4) for c in range(4) if g[r][c] and ((c < 3 and g[r][c] == g[r][c + 1]) or (r < 3 and g[r][c] == g[r + 1][c])))
    t = sorted([(v, i) for i, v in enumerate(n) if v], reverse=True); ch = 0
    for i in range(len(t) - 1):
        a, b2 = t[i][1], t[i + 1][1]
        if t[i + 1][0] >= t[i][0] or abs(a // 4 - b2 // 4) + abs(a % 4 - b2 % 4) != 1: break
        ch += 1
    small = sum(1 for v in n if 0 < v < 6); top = max(v for v in n if v < 14 and v != 13 and v != 12) if any(0 < v < 12 for v in n) else 0
    return emp, pairs, ch, small, top
ctl = collections.defaultdict(list)
for fn in ('decs.txt', 'decs0.txt'):
    for l in open(f'{L}/{fn}'):
        p = l.split(); s = int(p[3])
        if 30588 <= s < 30852 and grp[int(p[0])] == 'ctrl': ctl[s].append(f(int(p[6], 16)))
names = ['empty', 'mergeable pairs', 'chain', 'small tiles', 'largest tile under 4096 (exp)']
P = collections.defaultdict(list); V = collections.defaultdict(list)
for d in dec:
    s = int(d[3]); x = f(int(d[6], 16)); C = [c for t in range(s - 4, s + 5, 2) for c in ctl.get(t, [])]
    if len(C) < 50: continue
    C = np.array(C)
    for j in range(5): P[j].append((np.sum(C[:, j] < x[j]) + 0.5 * np.sum(C[:, j] == x[j])) / len(C)); V[j].append((x[j], C[:, j].mean()))
print(f"{len(P[0])} decisive onset boards in 30592..30847 (uni6x-stage cases) against control boards at the same tile sum (+-4)")
for j, nm in enumerate(names):
    p = np.array(P[j]); v = np.array(V[j])
    print(f"   {nm:30s} onset board {v[:, 0].mean():.2f}, controls at the same sum {v[:, 1].mean():.2f}; mean percentile {p.mean():.3f} (0.5 = typical), share under the 10th {np.mean(p < 0.1):.2f}")
