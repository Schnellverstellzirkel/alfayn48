import sys, numpy as np
def games(p):
    w = np.fromfile(p, dtype='<u8'); z = np.flatnonzero(w == 0); out = []; s = 0
    for e in z: out.append(w[s:e]); s = e + 1
    return out
a, b, name = games(sys.argv[1]), games(sys.argv[2]), sys.argv[3]
assert len(a) == len(b), (len(a), len(b))
D = M = 0; firsts = []
for x, y in zip(a, b):
    n = min(len(x), len(y)); d = np.flatnonzero(x[:n] != y[:n])
    if len(d) == 0 and len(x) == len(y): M += len(x) - 1; continue
    k = int(d[0]) if len(d) else n          # first board that differs: the move before it differs
    D += 1; M += k; firsts.append(k)
r = D / M if M else float('nan'); se = (D ** 0.5) / M if M else float('nan')
print(f"{name}: {len(a)} games, {D} diverge, {M} identical moves seen, change rate {100*r:.3f}% +- {100*se:.3f} per move; first-divergence moves (sorted) {sorted(firsts)[:12]}")
