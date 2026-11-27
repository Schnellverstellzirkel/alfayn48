# techniques agent D: boards for the exact survival test. For each of the 62 build-step deaths, the board k moves before the death
# (k = 10, 20, 40, 80) with the afterstate played; for each, 2 matched live boards from completed steps of the same build at the
# nearest tile sum (the first board of that step with a sum >= the dying board's sum). Also every board of the last 80 moves (tag a).
import sys, numpy as np
sys.path.insert(0, sys.path[0]); import showb
d, st, z = showb.d, showb.st, showb.z
L = dict(np.load('steps.npz')); rng = np.random.default_rng(7)
out = open('surv_in.txt', 'w'); allb = open('surv_all.txt', 'w')
for s in (0, 1):
    ix = np.flatnonzero(L['step'] == s); g = L['g'][ix]
    first = np.flatnonzero(np.r_[True, np.diff(g) != 0]); ends = np.r_[first[1:], len(ix)]
    dead = [(a, b) for a, b in zip(first, ends) if L['died'][ix[a]]]
    comp = [(a, b) for a, b in zip(first, ends) if not L['died'][ix[a]]]
    for a, b in dead:
        gg = L['g'][ix[a]]; T = (z[gg] - st[gg] - 1) // 2   # index of the terminal board b_T+1 ... boards to move 0..T
        for k in range(1, 81):
            t = T - k
            if t < 0: continue
            bb = int(d[st[gg] + 2 * t]); xx = int(d[st[gg] + 2 * t + 1])
            allb.write(f"{gg} s{s}k{k} {bb:016x} {xx:016x}\n")
            if k not in (10, 20, 40, 80): continue
            out.write(f"{gg} D{s}k{k} {bb:016x} {xx:016x}\n")
            sm = sum(1 << v for v in showb.cells(bb) if v) if hasattr(showb, 'cells') else None
            sm = sum(1 << ((bb >> (4 * i)) & 15) for i in range(16) if (bb >> (4 * i)) & 15)
            for c in rng.choice(len(comp), 2, replace=False):
                ca, cb = comp[c]; q = np.flatnonzero(L['sum'][ix[ca:cb]] >= sm)
                r = ix[ca + q[0]] if len(q) else ix[cb - 1]; cg = L['g'][r]; tt = L['t'][r]
                out.write(f"{cg} C{s}k{k} {int(d[st[cg] + 2 * tt]):016x} {int(d[st[cg] + 2 * tt + 1]):016x}\n")
print(sum(1 for _ in open('surv_in.txt')), sum(1 for _ in open('surv_all.txt')))
