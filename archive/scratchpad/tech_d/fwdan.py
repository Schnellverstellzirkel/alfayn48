# techniques agent D: forward survival sum. On every live board of the two builds, gap = survival of the safest move - survival of rung 3's move
# over n tiles. Summed along the games, the gaps estimate the extra deaths that rung 3's choices add against survival-only play
# (performance-difference sum, first order), to compare with the observed deaths in the builds.
import sys, numpy as np, collections
P = sys.path[0]
for f, n, scale in (('fwd_out6.txt', 6, 1), ('fwd10_out8.txt', 8, 10)):
    try: lines = open(P + '/' + f)
    except FileNotFoundError: continue
    S = collections.defaultdict(float); C = collections.Counter(); B = collections.Counter(); G = collections.defaultdict(float); big = collections.Counter()
    for ln in lines:
        g, tag, _, best, pl, nl, us = ln.split(); best = float(best); pl = float(pl); gap = best - pl
        key = (tag[0], tag[1]); S[key] += gap; C[key] += 1
        if gap > 0.01: B[key] += 1
        if 1 - best > 0.05: big[key] += 1
        G[(tag[0], g)] += gap
    print(f"\n== n = {n} ({'every board' if scale == 1 else 'every 10th board, sums x10'})")
    for s, nm, nsteps in (('0', '2048 build', 941), ('1', '1024 build', 903)):
        tot = sum(S[(s, o)] for o in 'cd') * scale
        print(f"  {nm}: {sum(C[(s, o)] for o in 'cd')} boards | summed gap {tot:.1f} extra deaths per {nsteps} steps ({100*tot/nsteps:.2f}%) | "
              f"in steps that die {S[(s, 'd')]*scale:.1f}, in steps that complete {S[(s, 'c')]*scale:.1f} | boards with gap > 0.01: {B[(s, 'd')]} in dying steps, {B[(s, 'c')]} in completed | boards with best risk > 0.05: {big[(s, 'd')]} / {big[(s, 'c')]}")
    for s in '01':
        v = np.array([x for (ss, g), x in G.items() if ss == s]) * scale
        print(f"  step {s}: per step, summed gap: mean {v.mean():.4f}, 99th percentile {np.percentile(v, 99):.3f}, max {v.max():.3f}")
