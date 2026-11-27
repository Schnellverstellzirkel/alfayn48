# Lean agent 2026-11-23: candidate leaf predicates on one-merge full boards, against exact danger (1 - best survival over 10 tiles)
import numpy as np, collections, sys
exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/plug_origin.py').read().split('recs = []')[0])
D = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pred/'
SNAKE = [0, 1, 2, 3, 7, 6, 5, 4, 8, 9, 10, 11, 15, 14, 13, 12]
def nb(i): return [j for j in (i - 4, i + 4) if 0 <= j < 16] + ([i - 1] if i % 4 else []) + ([i + 1] if i % 4 < 3 else [])
def orient(b):
    best = None
    for P in SY:
        o = [b[i] for i in P]
        if o[0] != max(b): continue
        L = 0
        while L < 16 and o[SNAKE[L]] > 0 and (L == 0 or o[SNAKE[L]] < o[SNAKE[L - 1]]): L += 1
        key = (L, o[1], o[2])
        if best is None or key > best[0]: best = (key, o)
    return best[1]
def dead(b): return all(mv(b, d) == b for d in range(4))
def nlegal(b): return sum(1 for d in range(4) if mv(b, d) != b)
def feats(b, sv):
    o = orient(b); f = {}
    L = 0
    while L < 16 and o[SNAKE[L]] > 0 and (L == 0 or o[SNAKE[L]] < o[SNAKE[L - 1]]): L += 1
    f['snake_len'] = L
    # greedy chain: from the corner, step to a neighbour holding exactly one exponent less
    ch = [0]; cur = 0
    while True:
        nx = [j for j in nb(cur) if j not in ch and o[j] == o[cur] - 1 and o[j] > 0]
        if not nx: break
        cur = nx[0]; ch.append(cur)
    f['chain_len'] = len(ch); end = ch[-1]; ev = o[end]
    f['chain_end_exp'] = ev
    # the tile that feeds the chain end: the largest tile below ev that is not in the chain
    rest = [(o[j], j) for j in range(16) if j not in ch and 0 < o[j] < ev]
    fv, fj = max(rest) if rest else (0, -1)
    f['feed_gap'] = ev - fv                       # 1 = the next value exists
    f['feed_adjacent'] = int(fj in nb(end))
    f['feed_dist'] = (abs(fj // 4 - end // 4) + abs(fj % 4 - end % 4)) if fj >= 0 else 9
    # far edge (row 3 and column 3 of the oriented board): merges and small tiles along it
    for nm, line in (('far_row', [12, 13, 14, 15]), ('far_col', [3, 7, 11, 15])):
        v = [o[i] for i in line]
        f[nm + '_merges'] = sum(1 for a, c in zip(v, v[1:]) if a == c and a > 0)
        f[nm + '_small'] = sum(1 for x in v if 0 < x <= 5)
        f[nm + '_monotone'] = int(all(a >= c for a, c in zip(v, v[1:])) or all(a <= c for a, c in zip(v, v[1:])))
    # the single merge: where it is (snake index) and its exponent
    mp = [(i, j) for i in range(16) for j in nb(i) if j > i and o[i] == o[j] and o[i] > 0]
    i, j = mp[0] if mp else (0, 0)
    f['merge_exp'] = o[i]; f['merge_snake_pos'] = min(SNAKE.index(i), SNAKE.index(j)); f['merge_in_chain'] = int(i in ch or j in ch)
    f['merge_touches_end'] = int(i in nb(end) or j in nb(end) or i == end or j == end)
    f['distinct_small'] = len(set(x for x in o if 0 < x <= 8))
    # kill cells after the survival-best move: spawns that leave a dead board, and spawns that leave exactly one legal move
    d = int(np.argmax(sv)); a = mv(b, d); emp = [k for k in range(16) if a[k] == 0]; kill = one = 0.0
    for k in emp:
        for t, w in ((1, 0.9), (2, 0.1)):
            c = list(a); c[k] = t; c = tuple(c)
            if dead(c): kill += w / len(emp)
            elif nlegal(c) == 1: one += w / len(emp)
    f['empties_after'] = len(emp); f['kill_mass'] = kill; f['one_move_mass'] = one
    return f
rows = []
for name in ('ours', 'd8'):
    for l in open(D + name + '.surv'):
        p = l.split('|'); b = int(p[0].split()[0], 16); sv = [float(x) for x in p[2].split()[1:5]]
        t = tuple((b >> (4 * k)) & 15 for k in range(16)); dg = 1 - max(sv)
        rows.append((name, dg, feats(t, sv), b))
import pickle; pickle.dump(rows, open(D + 'feat.pkl', 'wb'))
for name in ('ours', 'd8'):
    R = [r for r in rows if r[0] == name]; dg = np.array([r[1] for r in R])
    print(f"{name}: {len(R)} boards, mean danger {100*dg.mean():.3f}%, under 98% survival {100*(dg>0.02).mean():.2f}%, danger mass in the worst 1%: {dg[np.argsort(-dg)[:max(1,len(R)//100)]].sum()/dg.sum():.2f}")
keys = list(rows[0][2].keys())
for k in keys:
    vals = sorted(set(r[2][k] for r in rows)) if k not in ('kill_mass', 'one_move_mass') else None
    line = f"{k:20s}"
    groups = (lambda x: x) if vals and len(vals) <= 8 else (lambda x: 'zero' if x == 0 else ('low' if x < 0.1 else 'high')) if k in ('kill_mass', 'one_move_mass') else (lambda x: min(x, 9))
    for name in ('ours', 'd8'):
        R = [r for r in rows if r[0] == name]; tot = sum(r[1] for r in R)
        G = collections.defaultdict(list)
        for r in R: G[groups(r[2][k])].append(r[1])
        line += f" || {name}: " + ' '.join(f"{g}:{100*len(v)/len(R):.0f}%/{100*np.mean(v):.3f}/{100*sum(v)/tot:.0f}m" for g, v in sorted(G.items(), key=lambda x: str(x[0])))
    print(line)
