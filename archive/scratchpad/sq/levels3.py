# the union design one to five exponents lower, with the window cut where the top's cap lands (plus a slack in tile sum)
import re, sys
fams = []
for l in open(sys.argv[1]):
    m = re.search(r'family .* \(G (\d+)\) : (\d+) chain tiles, chain sum (\d+), (\d+) arrangements', l)
    if m: fams.append(tuple(map(int, m.groups())))
smin, scap, hc = int(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4])
def table(g, n):
    nm = 1 << (g - 1); hv = lambda e: 0 if e == 0 else 1 << (e - 1); c = {(0, 0): 1}
    for _ in range(n):
        d = {}
        for (h, mk), v in c.items():
            for e in range(g):
                h2 = h + hv(e)
                if h2 > hc: continue
                k = (h2, mk | (1 << (e - 1)) if e else mk); d[k] = d.get(k, 0) + v
        c = d
    tot = [0] * (hc + 1); ng = [0] * (hc + 1)
    for (h, mk), v in c.items():
        tot[h] += v
        if mk == nm - 1: ng[h] += v
    return tot, ng
memo = {}
for slack in (0, 32, 64):
    tt = tn = 0
    for L in range(0, 6):
        T = N = 0
        for g0, k, cs, nl in fams:
            g = g0 - L; n = 16 - k
            if g < 2: continue
            if (g, n) not in memo: memo[(g, n)] = table(g, n)
            tot, ng = memo[(g, n)]
            c2 = cs >> L; lo = smin >> L; hi = (scap >> L) + (slack if L > 0 else 0)
            hlo = max(0, (lo - c2 + 1) // 2); hhi = min(hc, (hi - c2) // 2) if hi >= c2 else -1
            for h in range(hlo, hhi + 1): T += tot[h] * nl; N += ng[h] * nl
        tt += T; tn += N
        print(f'slack {slack}: level {L}: window states {T:.3e}, without a gap {N:.3e} ({100*N/max(T,1):.1f}%), {N/1e9:.1f} GB at 8 bits')
    print(f'slack {slack}: chained store {tn:.3e} states, {tn/1e9:.1f} GB at 8 bits; all windows together {tt:.3e}')
