# architecture agent 2026-11-25: the first differing move of each game between the reference arm (uni8q + uni6x) and the two-store arm,
# from tr/ref_cK.tr and tr/st_cK.tr (u64: b0 x0 b1 x1 ... b_last, 0 after each game), with the store arm's msplay lines
import sys, collections, struct
A = sys.argv[1]; chunks = [int(x) for x in sys.argv[2:]]
def games(p):
    w = open(p, "rb").read(); v = struct.unpack(f"<{len(w) // 8}Q", w); out, cur = [], []
    for x in v:
        if x == 0: out.append(cur); cur = []
        else: cur.append(x)
    return out
tsum = lambda b: sum(1 << ((b >> (4 * i)) & 15) for i in range(16) if (b >> (4 * i)) & 15)
def mv(b, d):   # d: 0 left, 1 right, 2 up, 3 down (the bit order of the masks); returns the afterstate
    rows = [[(b >> (4 * (4 * r + c))) & 15 for c in range(4)] for r in range(4)]
    def slide(l):
        t = [x for x in l if x]; o = []; i = 0
        while i < len(t):
            if i + 1 < len(t) and t[i] == t[i + 1]: o.append(t[i] + 1); i += 2
            else: o.append(t[i]); i += 1
        return o + [0] * (4 - len(o))
    if d in (0, 1): g = [slide(r) if d == 0 else slide(r[::-1])[::-1] for r in rows]
    else:
        cols = [[rows[r][c] for r in range(4)] for c in range(4)]
        cols = [slide(c) if d == 2 else slide(c[::-1])[::-1] for c in cols]; g = [[cols[c][r] for c in range(4)] for r in range(4)]
    return sum(g[r][c] << (4 * (4 * r + c)) for r in range(4) for c in range(4))
cnt = collections.Counter(); rows_out = []
for k in chunks:
    R, S = games(f"{A}/tr/ref_c{k}.tr"), games(f"{A}/tr/st_c{k}.tr"); assert len(R) == len(S) == 250
    ro = open(f"{A}/tr/ref_c{k}.out").read().split("\n"); so = open(f"{A}/tr/st_c{k}.out").read().split("\n")
    mp = collections.defaultdict(dict)
    for l in open(f"{A}/msplay_c{k}.txt"):
        f = l.split(); mp[int(f[2])][(int(f[3]), int(f[1]))] = (int(f[6]), int(f[7]))
    for i in range(250):
        g = k + i; r, s = R[i], S[i]; lr, ls = ro[i].split(), so[i].split()
        cls = "same" if ro[i] == so[i] else ("luck" if lr[:4] == ls[:4] else "play")
        j = next((x for x in range(min(len(r), len(s))) if r[x] != s[x]), None)
        if j is None and len(r) == len(s): cnt[(cls, "same moves")] += 1; 
        if j is None:
            if cls != "same": rows_out.append(f"game {g} {cls} same trace")
            continue
        m = j // 2; b = r[2 * m]
        if j % 2 == 0: rows_out.append(f"game {g} {cls} first difference at a board (index {j}), move {m}"); cnt[(cls, "board")] += 1; continue
        xr, xs = r[j], s[j]; dr = [d for d in range(4) if mv(b, d) == xr]; ds = [d for d in range(4) if mv(b, d) == xs]
        at = mp[g].get((m, 1)) or mp[g].get((m, 3)); tb = 1 if (m, 1) in mp[g] else (3 if (m, 3) in mp[g] else 0)
        prev = [mm for (mm, t) in mp[g] if mm < m]; last = m - max(prev) if prev else None
        if at: mask = at[0]; kind = "miss, ref move " + ("in" if any(mask >> d & 1 for d in dr) else "OUT of") + " the table's set, store move " + ("in" if any(mask >> d & 1 for d in ds) else "out of") + f" it (set {mask})"
        else: kind = f"no miss on this board (the last miss {last} moves before)" if last else "no miss in the game before"
        cnt[(cls, f"table {tb}" if at else "no miss")] += 1
        rows_out.append(f"game {g} {cls} result {lr[0]}->{ls[0]} move {m} sum {tsum(b)} table {tb} board {b:016x} ref {dr} store {ds}: {kind}")
for x in rows_out: print(x)
for key, v in sorted(cnt.items()): print(key, v)
