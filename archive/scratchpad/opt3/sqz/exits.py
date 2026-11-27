# data agent 2026-11-27 05:40: where sq8y's domain ends in the real stack5 squeeze games (coordinator 05:20). Per game from its entry at
# 32640: the first board sq8y gives no advice on (repr_sqadv, gameboards.adv) is the exit; the game's outcome (second 2048 made) is the
# exit's real value. Split by Lean's order features of 11.28 on the exit board: non-monotone lines (rows and columns whose nonzero tiles
# both rise and fall), the largest tile in a corner, empty cells. Also: deaths inside the domain (before any exit).
import numpy as np, collections
z = np.load('moves.npz'); E = [l.split() for l in open('entries.txt')]; adv = np.fromfile('gameboards.adv', dtype=np.uint8)
def cells(b): return [(int(b) >> (4 * i)) & 15 for i in range(16)]
def nonmono(t):
    n = 0
    for L in [t[4 * r:4 * r + 4] for r in range(4)] + [t[c::4] for c in range(4)]:
        v = [x for x in L if x]; up = any(v[i + 1] > v[i] for i in range(len(v) - 1)); dn = any(v[i + 1] < v[i] for i in range(len(v) - 1)); n += up and dn
    return n
def corner(t): m = max(t); return any(t[i] == m for i in (0, 3, 12, 15))
p = 0; rows = []; indead = 0; inwin = 0
for e in E:
    a = z[e[0]]; n = len(a); ad = adv[p:p + n]; p += n; won = e[3] == '1'
    x = next((i for i in range(n) if ad[i] == 255), None)
    if x is None:
        if won: inwin += 1
        else: indead += 1
        continue
    t = cells(a[x, 0]); rows.append((won, nonmono(t), corner(t), t.count(0), x, n - x, int(a[x, 2]), int(a[x, 1]), sum(1 << v for v in t if v)))
print(f'{len(E)} entries: {len(rows)} reach a board without sq8y advice; {inwin} make the second 2048 and {indead} die without leaving the domain')
w = np.array([r[0] for r in rows]); print(f'exit boards: real win {w.mean():.4f} ({(~w).sum()} lost of {len(w)}); moves in the domain mean {np.mean([r[4] for r in rows]):.1f}, after the exit mean {np.mean([r[5] for r in rows]):.1f}; tile sum at the exit mean {np.mean([r[8] for r in rows]):.0f}')
for name, k, f in [('non-monotone lines', 1, lambda v: min(v, 3)), ('largest tile in a corner', 2, lambda v: v), ('empty cells', 3, lambda v: min(v, 4))]:
    c = collections.defaultdict(list)
    for r in rows: c[f(r[k])].append(r[0])
    print(f'  by {name}: ' + ', '.join(f'{key}: {np.mean(v):.3f} (n {len(v)})' for key, v in sorted(c.items())))
c = collections.Counter((r[6], r[7]) for r in rows); print('  chooser at the exit board (table, code):', c.most_common(6))
lost = [r for r in rows if not r[0]]; print('  lost after an exit: tile sum', sorted(r[8] for r in lost), 'moves after the exit', sorted(r[5] for r in lost))
