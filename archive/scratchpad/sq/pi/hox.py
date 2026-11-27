import sys, collections
rows = [list(map(int, l.split())) for l in open(sys.argv[1])]
names = {0: 'uni6x stage (30720)', 1: 'uni8q stage (31744)', 2: 'sq8y stage (32640)'}
tab = {0: 'sq8y', 1: 'uni8q', 2: 'st11k', 3: 'uni6x', 4: 'st13c', 5: 'st12i', 6: 'no table'}
for h in range(3):
    X = [r for r in rows if r[2] == h and r[4] == 1 and r[6] > 0 and r[22] != 9]
    print(f"== {names[h]}: {len(X)} exits after an in-list board")
    c = collections.defaultdict(lambda: [0, 0])
    for r in X:
        kind = 'forced (no legal move stays)' if r[24] == 0 else f"chosen, played by {tab[r[22]]}"
        k = (kind, 'largest in a corner' if r[7] else 'largest off a corner'); c[k][0] += 1; c[k][1] += r[1]
    for k, (n, w) in sorted(c.items(), key=lambda x: -x[1][0]): print(f"   {k[0]:40s} {k[1]:22s} {n:4d} games, win {w / n:.3f}")
