# p7pool.py (Lean 2026-11-27, coordinator 16:35): paired play-outs at the decisions that lead to a certain-death afterstate. For each
# distinct board before such a move: X = the played afterstate, S = each other legal afterstate that board logic does not prove dead
# (not "one hole, no equal neighbours, neither a 2 nor a 4 beside it") and that sqX values under 0.7; 16 seeds per pair.
# Groups: z (sqX value exactly 0), l (under 0.3), m (0.3 to 0.7). Boards in the table's turned frame.
import numpy as np, collections, pickle, sys, struct
L = '/mnt/steamlibrary/g2048math/lean_sq'
src = open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq/f4/f4g.py').read()
exec(src[src.index('src = open'):src.index('def show')])
X, S, idx = [], [], []; seen = set(); n = collections.Counter()
for (g, k, x, b) in K:
    if b not in V or b in seen: continue
    seen.add(b); v, mvv, turn = V[b]; tb = fsym(b, turn); tx = fsym(x, turn); pv = [mvv[d] for d in range(4) if mv(tb, d) == tx and mv(tb, d) != tb][0]
    for d in range(4):
        y = mv(tb, d)
        if y == tb or y == tx: continue
        val = mvv[d]; c = cls(y)
        if c == 'one hole: dead on both' or val >= 0.7: continue
        grp = 'z' if val == 0 else 'l' if val < 0.3 else 'm'; cb, cy = nibs(tb), nibs(y); moved = int(any(cb[i] >= 8 and cy[i] != cb[i] for i in range(16))); n[grp] += 1
        for q in range(16): X.append(tx); S.append(y); idx.append(f"{tb:016x} {grp} {val:.5f} {pv:.5f} {moved} {c.replace(' ', '_')} {d} {q}")
open(f'{L}/p7_idx.txt', 'w').write('\n'.join(idx) + '\n')
for nm, vv in (('X', X), ('S', S)): open(f'{L}/p7_{nm}.bin', 'wb').write(b''.join(struct.pack('<Q', q) for q in vv))
print(len(seen), 'boards;', dict(n), 'alternatives;', len(X), 'pairs')
