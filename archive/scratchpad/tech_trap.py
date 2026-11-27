import sys, collections
exec(open(sys.argv[0].replace('tech_trap.py','tech_view.py')).read().split("gi = int")[0])
lost = [g for g in games if not alive(g[-1])]; won = [g for g in games if alive(g[-1])]
def nb(i): r, k = divmod(i, 4); return [x for x in (i-4 if r else -1, i+4 if r < 3 else -1, i-1 if k else -1, i+1 if k < 3 else -1) if x >= 0]
def trapped(b, lo=2, gap=3):
    # a tile of exponent <= lo whose every neighbour is a tile at least 2^gap times larger (no empty neighbour)
    c = cells(b); n = 0
    for i in range(16):
        if 0 < c[i] <= lo and all(c[j] >= c[i] + gap for j in nb(i)): n += 1
    return n
for lo, gap in ((1, 2), (2, 2), (2, 3), (3, 3)):
    for name, gs in (("lost", lost), ("won", won)):
        tot = collections.Counter(); tp = collections.Counter()
        for g in gs:
            for b in g[1:-1:2]:   # afterstates
                s = tsum(b); band = 0 if s < 32256 else (1 if s < 32640 else 2)
                tot[band] += 1; tp[band] += trapped(b, lo, gap) > 0
        print(f"lo {lo} gap {gap} {name}: afterstates with a trapped small tile, sums <32256 / 32256-32640 / 32640+:", ' '.join(f"{100*tp[k]/max(tot[k],1):.2f}%" for k in range(3)))
print()
for hi in (32640,):
    c = collections.Counter(); delays = []; dur = []
    for name, gs in (("lost", lost), ("won", won)):
        for g in gs:
            xs = g[1:-1:2]
            ev = [t for t, b in enumerate(xs) if tsum(b) < hi and trapped(b, 2, 3)]
            c[(name, bool(ev))] += 1
            if ev and name == 'lost': delays.append(len(xs) - ev[0])
            # how long the trap lasts (consecutive afterstates)
            if ev:
                t = ev[0]; n = 0
                while t < len(xs) and trapped(xs[t], 2, 3): n += 1; t += 1
                dur.append((name, n))
    print(c); print("lost: moves from the first trap to death", sorted(delays))
    print("trap durations", sorted(dur))
# show a few trap boards in lost games (first trap)
k = 0
for g in lost:
    xs = g[1:-1:2]; bs = g[0:-1:2]
    ev = [t for t, b in enumerate(xs) if tsum(b) < 32640 and trapped(b, 2, 3)]
    if ev and k < 6:
        t = ev[0]; R = [rows(bs[t]), rows(xs[t])]
        print("board before / afterstate, moves left", len(xs) - t)
        for r in range(4): print('   '.join(x[r] for x in R))
        k += 1
