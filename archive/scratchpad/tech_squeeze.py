# techniques agent: squeeze census. For each stage (largest tile 2^m) and each depth D, the entry board = first board to move
# with largest tile 2^m and tile sum >= 2^(m+1) - D. Death rate after entry (the game dies before making 2^(m+1)), by features.
import sys, collections, numpy as np
exec(open(sys.argv[0].replace('tech_squeeze.py','tech_view.py')).read().split("gi = int")[0])
def nb(i): r, k = divmod(i, 4); return [x for x in (i-4 if r else -1, i+4 if r < 3 else -1, i-1 if k else -1, i+1 if k < 3 else -1) if x >= 0]
def chain(c):
    m = max(c); cs = [i for i in range(16) if c[i] == m]
    if len(cs) != 1: return []
    out = [cs[0]]; v = m - 1
    while v > 0:
        cs = [i for i in range(16) if c[i] == v]
        if len(cs) != 1 or not any(j in out for j in nb(cs[0])): break
        out.append(cs[0]); v -= 1
    return out
def feats(b):
    c = cells(b); ch = chain(c); m = max(c)
    tail = ch[-1] if ch else None; tv = c[tail] if ch else 0
    rest = [i for i in range(16) if c[i] and i not in ch]
    big = max(rest, key=lambda i: c[i]) if rest else None
    gapr = (tv - c[big]) if big is not None else 99     # how far the largest loose tile is below the chain's tail
    adj = big is not None and tail is not None and big in nb(tail)
    corner = c.index(m) in (0, 3, 12, 15)
    ex = sum(1 for v in c if v) - bin(sum(1 << v for v in c if v)).count('1')
    return dict(excess=ex, empty=c.count(0), chainlen=len(ch), corner=corner, loose_gap=gapr, loose_adj=adj, loose_n=len(rest))
D = [1024, 512, 256, 128]
rows_ = []
for g in games:
    bs = g[0:-1:2] + [g[-1]]
    seen = set()
    for t, b in enumerate(bs):
        c = cells(b); m = max(c); s = tsum(b)
        if m < 11: continue
        for dd in D:
            if (m, dd) in seen or s < (2 << m) - dd: continue
            seen.add((m, dd))
            made = any(max(cells(x)) > m for x in bs[t:])
            rows_.append((m, dd, not made, feats(b), len(bs) - t))
print(len(games), "games")
for m in range(13, 15):
    for dd in D:
        R = [r for r in rows_ if r[0] == m and r[1] == dd]
        if not R: continue
        dr = np.mean([r[2] for r in R])
        line = f"2^{m} -> 2^{m+1}, last {dd:>4}: entries {len(R):5d}, death rate {100*dr:5.2f}%"
        print(line)
        for key, fn in (("excess (tiles - popcount of the sum)", lambda f: min(f['excess'], 9)), ("empty", lambda f: min(f['empty'], 4)), ("loose gap (tail rank - largest loose rank)", lambda f: min(f['loose_gap'], 6)),
                        ("loose next to tail", lambda f: f['loose_adj']), ("chain length", lambda f: min(f['chainlen'], 9))):
            grp = collections.defaultdict(list)
            for r in R: grp[fn(r[3])].append(r[2])
            print("      by", key + ":", ' | '.join(f"{k}: {100*np.mean(v):.1f}% (n {len(v)})" for k, v in sorted(grp.items())))
