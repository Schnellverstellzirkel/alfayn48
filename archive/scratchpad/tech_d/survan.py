# techniques agent D: exact survival of rung 3's moves against best play, before the 62 build-step deaths and on matched live boards
import sys, numpy as np, collections
P = sys.path[0]
def load(f):
    D = collections.defaultdict(list)
    for ln in open(f):
        g, tag, n, best, pl, nl, us = ln.split(); D[(tag, int(n))].append((int(g), float(best), float(pl), int(us)))
    return D
D = load(P + '/surv_out.txt')
print("grid: k moves before the death (D) or a matched live board of a completed step at the same tile sum (C); n = new tiles ahead")
print("risk = 1 - survival. best = safest move, played = rung 3's move. gap = played risk - best risk. blunder = gap > 0.01")
for s, nm in (('0', '2048 build'), ('1', '1024 build')):
    print(f"\n== {nm}")
    for k in (10, 20, 40, 80):
        for n in (4, 6, 8, 10):
            row = []
            for grp in ('D', 'C'):
                x = D.get((f"{grp}{s}k{k}", n), [])
                if not x: row.append('-'); continue
                b = np.array([1 - q[1] for q in x]); p = np.array([1 - q[2] for q in x]); us = np.array([q[3] for q in x])
                row.append(f"{grp} n={len(x):3d}: best risk {b.mean():.4f} (boards with best risk > 0.05: {np.mean(b > 0.05):.2f}), played {p.mean():.4f}, gap {np.mean(p - b):.4f}, blunders {np.sum(p - b > 0.01)}, {us.mean()/1e3:.0f} ms")
            print(f"  k={k:2d} n={n:2d} | " + ' || '.join(row))
# every move of the last 80 before the death: gap per k band
try:
    A = load(P + '/surv_allout.txt')
    print("\n== every board of the last 80 moves before the 62 deaths (n = 4, 6, 8): mean gap per move and count of blunders (gap > 0.01)")
    for s, nm in (('0', '2048 build'), ('1', '1024 build')):
        for n in (4, 6, 8):
            parts = []
            for lo, hi in ((1, 5), (6, 10), (11, 20), (21, 40), (41, 80)):
                x = [q for k in range(lo, hi + 1) for q in A.get((f"s{s}k{k}", n), [])]
                if not x: continue
                b = np.array([1 - q[1] for q in x]); p = np.array([1 - q[2] for q in x])
                parts.append(f"k {lo}-{hi}: best {b.mean():.3f} played {p.mean():.3f} blunders {np.sum(p - b > 0.01)}/{len(x)}")
            print(f"  {nm} n={n}: " + ' | '.join(parts))
    # per game: the summed gap over the last 80 moves at n=8, and the risk of the safest line at the first blunder
    for n in (6, 8):
        per = collections.defaultdict(list)
        for s in ('0', '1'):
            for k in range(1, 81):
                for q in A.get((f"s{s}k{k}", n), []): per[(s, q[0])].append((k, 1 - q[1], 1 - q[2]))
        gaps = []; firstbl = []
        for key, v in per.items():
            v.sort(reverse=True); gaps.append(sum(p - b for _, b, p in v)); bl = [(k, b, p) for k, b, p in v if p - b > 0.01]
            if bl: firstbl.append(bl[0])
        gaps = np.array(gaps)
        print(f"  n={n}: per game, summed gap over the last 80 moves: mean {gaps.mean():.3f}, median {np.median(gaps):.3f}, games with a sum above 0.1: {np.sum(gaps > 0.1)} of {len(gaps)}; "
              f"games with a blunder: {len(firstbl)}, first blunder at k (median) {np.median([f[0] for f in firstbl]) if firstbl else '-'}")
except FileNotFoundError:
    pass
