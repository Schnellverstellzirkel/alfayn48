"""cmp.py DIR POOL [D]: per board, the 1-ply move of f94 (r + V) and of win1m (r + V + D, D = level offset) and of win1m without rewards;
mean value gap (win1m - f94) over all legal afterstates; share of boards where the moves differ"""
import sys, collections
d, pool = sys.argv[1], sys.argv[2]; D = float(sys.argv[3]) if len(sys.argv) > 3 else 0.0
def load(f):
    m = collections.defaultdict(dict)
    for ln in open(f):
        b, mv, r, v, x = ln.split(); x = int(x)
        big = any(((x >> (4 * i)) & 15) == 15 for i in range(16))
        m[int(b)][int(mv)] = (int(r), float(v), big)
    return m
X = sys.argv[4] if len(sys.argv) > 4 else "win1m_f94"
A = load(f"{d}/j11_ema_f94_{pool}.txt"); B = load(f"{d}/{X}_{pool}.txt")
n = dif = difnr = skip = 0; gap = 0.0; ng = 0
for b in A:
    a, w = A[b], B[b]
    if any(t[2] for t in a.values()): skip += 1; continue
    for k in a: gap += w[k][1] - a[k][1]; ng += 1
    if len(a) < 2: continue
    n += 1
    ma = max(a, key=lambda k: a[k][0] + a[k][1]); mb = max(w, key=lambda k: w[k][0] + w[k][1] + D); mc = max(w, key=lambda k: w[k][1])
    dif += ma != mb; difnr += ma != mc
print(f"{pool}: {len(A)} boards ({skip} with a 32768 afterstate left out), mean value gap win1m - f94 {gap/ng:+.0f} over {ng} afterstates | {n} boards with 2+ moves: moves differ {100*dif/n:.1f}% (win1m with rewards), {100*difnr/n:.1f}% (win1m, rewards dropped)")
