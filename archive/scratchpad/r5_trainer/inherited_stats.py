# Share of the lookups of real boards that read an entry never updated in its own table since the tables were copied:
# the entry is bit-equal to the same entry of table 1 (the frozen table of boards with a 32768). Lower bound of "inherited".
import numpy as np, random, sys
src = open('fullwidth_stats.py').read().split("random.seed(5)")[0].replace("PER = int(sys.argv[1]) if len(sys.argv) > 1 else 120", "PER = 60")
exec(src)
random.seed(7)
Wb = np.memmap(NET, dtype=np.uint32, mode='r')
def bits(E):
    u, inv = np.unique(E.ravel(), return_inverse=True); return np.asarray(Wb[u])[inv].reshape(E.shape)
tot = {}
for f in POOLS:
    bs = np.fromfile(P + f, dtype=np.uint64).tolist(); random.shuffle(bs)
    take = []; rej = []; sib = []
    for b in bs[:PER]:
        mv = [move(b, d) for d in range(4)]; mv = [(a, r) for a, r in mv if a != b]
        if not mv: continue
        E = entries([a for a, _ in mv]); V = lookup(E); sc = [mv[i][1] + float(V[i].sum()) for i in range(len(mv))]; bi = int(np.argmax(sc))
        for i, (a, _) in enumerate(mv): (take if i == bi else rej).append(a)
        a = mv[bi][0]
        for c in range(16):
            if (a >> (4 * c)) & 15: continue
            for t in (1, 2):
                s = a | (t << (4 * c))
                for d in range(4):
                    a2, _ = move(s, d)
                    if a2 != s: sib.append(a2)
    out = []
    for name, L in (('taken', take), ('rejected', rej), ('spawn siblings', sib)):
        L = [a for a in set(L) if stage(a) >= 2]
        if not L: out.append(f'{name}: none'); continue
        E = entries(L); st = E // (NP * T6); E1 = E - st * NP * T6 + NP * T6
        eq = bits(E) == bits(E1); oi = bits(E) == 0x459C4000
        out.append(f'{name}: {len(L)} afterstates, {100*eq.mean():.1f}% of lookups bit-equal to table 1 ({eq.sum(1).mean():.1f} of 64), afterstates with 8 or more such lookups {100*(eq.sum(1) >= 8).mean():.1f}%, at 5000.0: {100*oi.mean():.2f}%')
    print(f, '|', ' | '.join(out), flush=True)
