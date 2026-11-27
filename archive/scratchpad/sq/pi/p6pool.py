# p6 (Lean 2026-11-27, coordinator 10:15 step 3): paired play-outs at the 2048 cascade of the uni6x-stage rank 1-2 games.
# Boards: for each case with its decisive break at 30592..30847, (pre) the last board before the empty-cell jam run (the move whose
# afterstate and spawn start the jam), (first) the first board of the jam run; and (dsearch) the search's decisive breaks (uni6x-stage
# cases, any sum). X = the played afterstate, S = each other legal afterstate (distinct), 16 seeds per (board, alternative).
# Stage 1 (python3 p6pool.py boards) writes p6_boards.txt; dropstat afters p6_boards.txt p6_af.txt; stage 2 (python3 p6pool.py) the pool.
import collections, numpy as np, struct, sys
L = '/mnt/steamlibrary/g2048math/lean_sq'
if sys.argv[1:] == ['boards']:
    grp = {int(a): b for a, b in (l.split() for l in open(f'{L}/decs_groups.txt'))}
    D = [l.split() for l in open(f'{L}/onset_dec.txt')]; dec = {int(d[0]): int(d[2]) for d in D}
    rows = collections.defaultdict(list)
    for fn in ('decs0.txt', 'decs.txt'):
        for l in open(f'{L}/{fn}'):
            p = l.split(); g = int(p[0])
            if grp[g] == 'c1': continue
            b = int(p[6], 16); rows[g].append((int(p[2]), int(p[3]), int(p[4]), sum(1 for i in range(16) if not (b >> (4 * i)) & 15), p[6], p[7], int(p[1])))
    for g in rows: rows[g].sort()
    E = collections.defaultdict(list)
    for g, r in rows.items():
        if grp[g] == 'ctrl':
            for x in r: E[x[1]].append(x[3])
    def q10(s):
        v = sum((E.get(t, []) for t in range(s - 4, s + 5, 2)), []); return np.percentile(v, 10) if len(v) > 200 else None
    out = []
    for g, r in rows.items():
        if grp[g] != 'c0' or g not in dec: continue
        r = [x for x in r if x[0] <= dec[g]]
        if not r: continue
        last = r[-1]
        if last[2] == 6: out.append(('dsearch', g, last))
        if not (30592 <= last[1] < 30848): continue
        low = [(lambda q: q is not None and x[3] <= q)(q10(x[1])) for x in r]; j = len(r) - 1
        while j > 0 and low[j - 1]: j -= 1
        out.append(('first', g, r[j]))
        if j > 0: out.append(('pre', g, r[j - 1]))
    with open(f'{L}/p6_boards.txt', 'w') as f:
        for kind, g, x in out: f.write(f"{x[4]}\n")
    with open(f'{L}/p6_meta.txt', 'w') as f:
        for kind, g, x in out: f.write(f"{kind} {g} {x[6]} {x[0]} {x[1]} {x[2]} {x[4]} {x[5]}\n")
    print(collections.Counter(k for k, _, _ in out))
else:
    meta = [l.split() for l in open(f'{L}/p6_meta.txt')]; af = [l.split() for l in open(f'{L}/p6_af.txt')]
    assert len(meta) == len(af)
    X, S, idx = [], [], []
    for i, (m, a) in enumerate(zip(meta, af)):
        b, y = m[6], m[7]; assert a[0] == b
        alts = sorted({z for z in a[1:] if z != b and z != y})
        for j, z in enumerate(alts):
            for k in range(16): X.append(int(y, 16)); S.append(int(z, 16)); idx.append(f"{i} {m[0]} {m[1]} {m[2]} {m[4]} {m[5]} {j} {k}")
    open(f'{L}/p6_idx.txt', 'w').write('\n'.join(idx) + '\n')
    for n, v in (('X', X), ('S', S)): open(f'{L}/p6_{n}.bin', 'wb').write(b''.join(struct.pack('<Q', x) for x in v))
    print(len(meta), 'boards', len({x.split()[0] for x in idx}), 'with an alternative', len(X), 'pairs')
