# Lean agent 2026-11-23: shape predicates written in exact cell terms, scored against exact danger over 10 tiles
import numpy as np, sys
D = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pred/'
SNAKE = [0, 1, 2, 3, 7, 6, 5, 4, 8, 9, 10, 11, 15, 14, 13, 12]
def sym():
    P = []
    for t in range(8):
        idx = []
        for r in range(4):
            for c in range(4):
                rr, cc = r, c
                if t & 4: rr, cc = cc, rr
                if t & 1: cc = 3 - cc
                if t & 2: rr = 3 - rr
                idx.append(rr * 4 + cc)
        P.append(idx)
    return P
SY = sym()
def nb(i): return [j for j in (i - 4, i + 4) if 0 <= j < 16] + ([i - 1] if i % 4 else []) + ([i + 1] if i % 4 < 3 else [])
def orient(b):
    m = max(b); best = None
    for P in SY:
        o = [b[i] for i in P]
        if o[0] != m: continue
        L = 1
        while L < 16 and 0 < o[SNAKE[L]] < o[SNAKE[L - 1]]: L += 1
        key = (L, o[1], o[2], o[3])
        if best is None or key > best[0]: best = (key, o)
    return best[1] if best else None
def preds(b, T=6):
    o = orient(b); f = {}
    if o is None: f['corner'] = 0; return f
    f['corner'] = 1
    L = 1
    while L < 16 and o[SNAKE[L]] >= T and o[SNAKE[L]] < o[SNAKE[L - 1]]: L += 1
    end = SNAKE[L - 1]; slot = SNAKE[L] if L < 16 else -1; ev = o[end]
    chain = set(SNAKE[:L])
    out = [(o[j], j) for j in range(16) if j not in chain]
    fv, fj = max(out)
    f['L'] = L; f['slot_small'] = int(slot >= 0 and o[slot] < T)
    f['feed_big'] = int(fv >= T)                    # a chain-sized tile waits outside the chain
    f['feed_at_slot'] = int(fj == slot)
    f['feed_next'] = int(fv == ev - 1)
    f['feed_touch_slot'] = int(fj in nb(slot)) if slot >= 0 else 0
    # blocked slot: the snake slot after the chain end holds a small tile while a chain-sized tile waits off the snake
    f['P_slot'] = int(f['slot_small'] and f['feed_big'])
    f['P_slot_touch'] = int(f['P_slot'] and f['feed_touch_slot'])
    # far edge: the two rows far from the chain row (rows 2 and 3 of the oriented board)
    far = [8, 9, 10, 11, 12, 13, 14, 15]
    smallfar = [i for i in far if 0 < o[i] <= 3]
    eqfar = sum(1 for i in far for j in nb(i) if j > i and j in far and o[i] == o[j] and o[i] > 0)
    f['far_small'] = len(smallfar); f['far_pairs'] = eqfar
    # alternation: neighbouring small tiles that differ by one exponent (1-2, 2-3), the pattern that a spawn cannot clear
    f['far_alt'] = sum(1 for i in far for j in nb(i) if j > i and j in far and 0 < o[i] <= 3 and 0 < o[j] <= 3 and abs(o[i] - o[j]) == 1)
    f['P_far'] = int(f['far_small'] >= 5 and eqfar == 0)
    rowpairs = lambda r: sum(1 for c in range(3) if o[4 * r + c] == o[4 * r + c + 1] and o[4 * r + c] > 0)
    f['row3_small_nopair'] = int(all(0 < o[12 + c] <= 3 for c in range(4)) and rowpairs(3) == 0)
    f['row23_small'] = sum(1 for i in far if 0 < o[i] <= 2)
    return f
rows = []
for name in ('ours', 'd8'):
    for l in open(D + name + '.surv'):
        p = l.split('|'); b = int(p[0].split()[0], 16); sv = [float(x) for x in p[2].split()[1:5]]
        t = tuple((b >> (4 * k)) & 15 for k in range(16))
        rows.append((name, 1 - max(sv), preds(t), t))
import pickle; pickle.dump(rows, open(D + 'pred2.pkl', 'wb'))
def rep(k, fn=lambda v: v):
    s = f"{k:18s}"
    for name in ('ours', 'd8'):
        R = [r for r in rows if r[0] == name and k in r[2]]; tot = sum(r[1] for r in R); G = {}
        for r in R: G.setdefault(fn(r[2][k]), []).append(r[1])
        s += f" || {name}: " + '  '.join(f"{g}: {100*len(v)/len(R):.1f}% of boards, danger {100*np.mean(v):.3f}%, {100*sum(v)/tot:.0f}% of mass, >2% {sum(1 for x in v if x>0.02)}" for g, v in sorted(G.items()))
    print(s)
for name in ('ours', 'd8'):
    R = [r for r in rows if r[0] == name]; print(name, len(R), 'boards, max not in a corner', sum(1 for r in R if r[2]['corner'] == 0), 'danger there', np.mean([r[1] for r in R if r[2]['corner'] == 0] or [0]))
for k in ('L', 'slot_small', 'feed_big', 'feed_next', 'P_slot', 'P_slot_touch', 'far_pairs', 'P_far', 'row3_small_nopair'): rep(k, (lambda v: min(v, 9)) if k == 'L' else (lambda v: min(v, 3)) if k == 'far_pairs' else (lambda v: v))
for k in ('far_small', 'far_alt', 'row23_small'): rep(k, lambda v: min(v, 7))
