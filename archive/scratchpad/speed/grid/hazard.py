# hazard.py STOPS DIR..: where games die inside the bands between the stops (stages 2 on start at a stop): deaths and moves by eighth of the band
import sys, numpy as np
stops = [int(x) for x in sys.argv[1].split(',')]   # the tile sums of the stops, the last one = the end of the last band
nb = 8
for k in range(1, len(stops)):
    lo, hi = stops[k - 1], stops[k]; d = np.zeros(nb); e = np.zeros(nb); ng = 0
    for dr in sys.argv[2:]:
        try: a = np.loadtxt(f"{dr}/stage{k + 1}.list", ndmin=2)
        except Exception: continue
        arr, mv = a[:, 0] > 0, a[:, 2]; ng += len(a)
        x = np.minimum(2.2 * mv / (hi - lo), 0.999)          # place of the end of the game in the band
        for g in range(len(a)):
            full = int(x[g] * nb); e[:full] += (hi - lo) / nb / 2.2; e[full] += (x[g] * nb - full) * (hi - lo) / nb / 2.2
            if not arr[g]: d[full] += 1
    if ng == 0: continue
    print(f"band {lo} to {hi}: {ng} games, {int(d.sum())} deaths ({100 * d.sum() / ng:.1f}%) | deaths by eighth of the band: {' '.join(str(int(v)) for v in d)} | deaths per 1,000 moves: {' '.join('%.2f' % (1000 * d[i] / max(e[i], 1)) for i in range(nb))}")
