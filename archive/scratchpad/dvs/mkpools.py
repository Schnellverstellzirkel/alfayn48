# networks agent 2026-11-26: CRN pools for d8 against ours. mkpools.py BOARDS D8 OUTDIR TAG REPS [WON] [KS]
# For each board of tech A's list (won flag WON, k in KS) where d8's afterstate differs from ours and is legal: REPS replicates of each
# arm, the first spawn drawn from one shared uniform (cell = empties[floor(u n)], 4 when v < 0.1), same order in both pools.
import sys, struct, random; sys.path.insert(0, sys.path[0]); import mv
bf, d8f, od, tag, reps = sys.argv[1:6]; reps = int(reps)
won = int(sys.argv[6]) if len(sys.argv) > 6 else 0; ks = set(int(x) for x in sys.argv[7].split(',')) if len(sys.argv) > 7 else None
d8 = {}
for l in open(d8f):
    p = l.split();
    if len(p) >= 4: d8[int(p[0], 16)] = (int(p[1], 16), int(p[2]), int(p[3]))
fa, fb, fm = open(f"{od}/{tag}_A.bin", 'wb'), open(f"{od}/{tag}_B.bin", 'wb'), open(f"{od}/{tag}_meta.txt", 'w')
nb = nsame = nmiss = nill = n = 0
for row, l in enumerate(open(bf)):
    p = l.split()
    if len(p) < 8 or not p[1].isdigit(): continue
    g, w, mno, ts, bh, ah, pat, k = p[:8]
    if int(w) != won or (ks is not None and int(k) not in ks): continue
    nb += 1; b = int(bh, 16); a = int(ah, 16)
    if b not in d8: nmiss += 1; continue
    ad, md, ty = d8[b]; A = mv.afters(b)
    if a not in A.values() or ad not in A.values(): nill += 1; continue
    if ad == a: nsame += 1; continue
    ea, eb = mv.empties(a), mv.empties(ad); rng = random.Random(row * 7919 + 17)
    for r in range(reps):
        u, v = rng.random(), rng.random(); t = 1 if v >= 0.1 else 2
        fa.write(struct.pack('<Q', a | (t << (4 * ea[int(u * len(ea))]))))
        fb.write(struct.pack('<Q', ad | (t << (4 * eb[int(u * len(eb))]))))
    da = [d for d, x in A.items() if x == a][0]
    fm.write(f"{n} {row} {g} {k} {ts} {pat} {da} {md} {ty} {bh}\n"); n += 1
print(f"mkpools {tag}: {nb} boards, d8 same move {nsame}, differs {n}, no d8 answer {nmiss}, illegal {nill}; {n * reps} games per arm")
