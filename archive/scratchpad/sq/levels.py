# no-gap counts of the union design at each lower scale (chain halved L times, free tiles below 2^(8-L)), window h <= hcap
import re, sys
fams = []
for l in open(sys.argv[1]):
    m = re.search(r'family .* \(G (\d+)\) : (\d+) chain tiles, chain sum (\d+), (\d+) arrangements', l)
    if m: fams.append(tuple(map(int, m.groups())))
smin, scap, hc = 32512, 32848, 160
def table(g, n):
    lv = g - 1; nm = 1 << lv; hv = lambda e: 0 if e == 0 else 1 << (e - 1)
    c = {(0, 0): 1}
    for _ in range(n):
        d = {}
        for (h, mk), v in c.items():
            for e in range(g):
                h2 = h + hv(e)
                if h2 > hc: continue
                k = (h2, mk | (1 << (e - 1)) if e else mk); d[k] = d.get(k, 0) + v
        c = d
    tot = [0] * (hc + 1); ng = [0] * (hc + 1); full = nm - 1
    for (h, mk), v in c.items():
        tot[h] += v
        if mk == full: ng[h] += v
    return tot, ng
memo = {}
for L in range(0, 6):
    T = N = 0
    for g0, k, cs, nl in fams:
        g = g0 - L; n = 16 - k
        if g < 2: continue
        if (g, n) not in memo: memo[(g, n)] = table(g, n)
        tot, ng = memo[(g, n)]
        c2 = cs >> L; lo = smin >> L
        hlo = max(0, (lo - c2 + 1) // 2)
        hhi = hc if L > 0 else min(hc, (scap - cs) // 2)
        for h in range(hlo, hhi + 1): T += tot[h] * nl; N += ng[h] * nl
    print(f'level {L}: free tiles below {1 << (8 - L)}, window states {T:.4e}, without a gap {N:.4e} ({100*N/max(T,1):.2f}%), 8-bit bytes for the no-gap part {N/1e9:.1f} GB')
