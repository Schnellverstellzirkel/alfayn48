"""cutvisit.py DIR (architecture agent, 2026-11-23, coordinator 22:00): did the CUT arms visit fewer CUT boards? On the games where the arm's
afterstate first differs from the base's (srclog), from that move on, in base and arm: the afterstates in the CUT gate (a 16384, no 32768, tile
sum 28672 to 31743), the CUT ones among them (cut_off of src/repr_cut.rs), per game and as a share; and for the lost games, whether the last
afterstate is CUT (any sum, and in the gate). Outcomes from the .out files (column 0, line = game)."""
import sys, itertools
D = sys.argv[1]
SN = [0, 1, 2, 3, 7, 6, 5, 4, 8, 9, 10, 11, 15, 14, 13, 12]
def perm(f): return [f(i // 4, i % 4) for i in range(16)]
P = [perm(lambda r, c: r * 4 + c), perm(lambda r, c: r * 4 + 3 - c), perm(lambda r, c: (3 - r) * 4 + c), perm(lambda r, c: (3 - r) * 4 + 3 - c),
     perm(lambda r, c: c * 4 + r), perm(lambda r, c: c * 4 + 3 - r), perm(lambda r, c: (3 - c) * 4 + r), perm(lambda r, c: (3 - c) * 4 + 3 - r)]
SP = [[p[i] for i in SN] for p in P]   # image cell k (snake order) = board cell SP[q][k]
def cells(b): return [(b >> (4 * i)) & 15 for i in range(16)]
memo = {}
def cut(b):
    r = memo.get(b)
    if r is not None: return r
    c = cells(b); mx = max(c); best = None
    for sp in SP:
        if c[sp[0]] != mx: continue
        s = [c[i] for i in sp]
        lt = 1
        while lt < 16 and s[lt] >= 6 and s[lt] < s[lt - 1]: lt += 1
        la = 1
        while la < 16 and s[la] > 0 and s[la] < s[la - 1]: la += 1
        k = [lt, la] + s[1:16]
        if best is None or k > best: best = k
    if best is None: r = False
    else:
        l = best[0]
        if l >= 16: r = False
        else:
            end = mx if l == 1 else best[l]; slot = best[l + 1]; need = (end - 1) & 0xFF
            r = (need in c) and slot != need
    if len(memo) < 4_000_000: memo[b] = r
    return r
def gate(b):
    c = cells(b); s = sum(1 << x for x in c if x)
    return 14 in c and 15 not in c and 28672 <= s < 31744
def games(p):
    with open(p) as f:
        for g, ls in itertools.groupby(f, key=lambda l: l.split(' ', 1)[0]):
            yield int(g), [int(l.split()[3], 16) for l in ls]
Z = lambda p: [int(l.split()[0]) for l in open(p)]
zb = Z(f"{D}/base.out")
for k in (1, 2):
    try: za = Z(f"{D}/arm{k}.out")
    except FileNotFoundError: continue
    acc = {w: [0, 0, 0, 0, 0, 0] for w in "BA"}   # gate visits, cut visits, all afterstates, lost games, lost on cut, lost on cut in gate
    nd = 0; chk = [[0, 0], [0, 0]]
    for (gb, xb), (ga, xa) in zip(games(f"{D}/base.src"), games(f"{D}/arm{k}.src")):
        assert gb == ga
        if k == 1:   # the check of the port: the CUT share of all base afterstates per band (cutcheck gave 6.33% and 2.18% on traces)
            for x in xb:
                c = cells(x)
                if 14 in c and 15 not in c:
                    s = sum(1 << v for v in c if v); bnd = 0 if 28672 <= s < 30720 else 1 if 30720 <= s < 31744 else None
                    if bnd is not None: chk[bnd][0] += 1; chk[bnd][1] += cut(x)
        d = next((m for m in range(min(len(xb), len(xa))) if xb[m] != xa[m]), None)
        if d is None: continue
        nd += 1
        for w, xs, z in (("B", xb, zb[gb]), ("A", xa, za[ga])):
            a = acc[w]
            for x in xs[d:]:
                a[2] += 1
                if gate(x): a[0] += 1; a[1] += cut(x)
            if not z: a[3] += 1; l = xs[-1]; c = cut(l); a[4] += c; a[5] += c and gate(l)
    if k == 1: print(f"port check, base afterstates: CUT {100 * chk[0][1] / max(chk[0][0], 1):.2f}% in 28672 to 30719, {100 * chk[1][1] / max(chk[1][0], 1):.2f}% in 30720 to 31743")
    print(f"== {D.rsplit('/', 1)[-1]} arm {k}: {nd} games differ; from the first difference on:")
    for w, lab in (("B", "base"), ("A", f"arm {k}")):
        a = acc[w]
        print(f"  {lab:6s}: gate afterstates {a[0]} ({a[0] / max(nd, 1):.1f} per game), CUT {a[1]} = {100 * a[1] / max(a[0], 1):.2f}% of gate, {a[1] / max(nd, 1):.2f} per game"
              f" | afterstates {a[2]} | lost {a[3]}, last afterstate CUT {a[4]} ({100 * a[4] / max(a[3], 1):.1f}%), CUT in gate {a[5]} ({100 * a[5] / max(a[3], 1):.1f}%)")
