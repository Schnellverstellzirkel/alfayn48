# techniques agent A: boards of the stage of the 16384 (build labels as mx_cmp2.py) with the 16384 in a corner and a legal move that
# moves it off the corner. Writes: game-id label dies-within-50-moves board-hex played-afterstate-hex, for techroll (K = 0).
import sys, numpy as np
exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/mx_cmp2.py').read().split("def features")[0])
CORN = (0, 3, 12, 15)
def slide_line(v):
    t = v[v > 0]; o = []; i = 0
    while i < len(t):
        if i + 1 < len(t) and t[i] == t[i + 1]: o.append(t[i] + 1); i += 2
        else: o.append(t[i]); i += 1
    return o + [0] * (4 - len(o))
out = open(sys.argv[1], 'w'); g0 = 0; tot = 0; nc = 0
for path in sys.argv[2:]:
    for d in chunks(path, 200):
        z = np.flatnonzero(d == 0); ng = len(z); starts = np.r_[0, z[:-1] + 1]; lens = z - starts
        gid = np.repeat(np.arange(ng), lens + 1); pos = np.arange(len(d)) - starts[gid]
        cells = ((d[:, None] >> SH) & np.uint64(15)).astype(np.uint8); ts = POW[cells].sum(axis=1); mx = cells.max(axis=1); nz = d != 0
        lastc = cells[z - 1]; won = lastc.max(axis=1) >= 15
        isb = nz & (pos % 2 == 0) & (pos < lens[gid] - 1) & (mx == 14); bi = np.flatnonzero(isb); xi = bi + 1
        cb, cx = cells[bi], cells[xi]; created = np.zeros(len(bi), np.int8)
        for r in range(2, 16): created[(cx == r).sum(axis=1) > (cb == r).sum(axis=1)] = r
        tsx = ts[xi]; entry = np.zeros(len(bi), np.int8)
        for r, e in ENTRY.items(): entry[(created == r) & (tsx >= e) & (tsx < 32768 - (1 << (r - 1)))] = r
        eg = gid[bi]; isent = entry > 0; cum = np.cumsum(isent) - isent; first = np.r_[True, eg[1:] != eg[:-1]]
        base = np.maximum.accumulate(np.where(first, cum, 0)); label = np.minimum(cum - base, 7)
        p14 = np.argmax(cb == 14, 1); one = (cb == 14).sum(1) == 1; inc = one & np.isin(p14, CORN)
        movesleft = (z[eg] - 1 - bi) // 2
        dies50 = (~won[eg]) & (movesleft <= 50)
        tot += len(bi)
        for i in np.flatnonzero(inc):
            c = cb[i]; p = p14[i]; r, k = divmod(p, 4); can = False
            # a move along the row or the column of the 16384, away from its corner, moves it when the line has a gap or a merge ahead
            row = c[4 * r:4 * r + 4] if k == 0 else c[4 * r:4 * r + 4][::-1]
            col = c[k::4] if r == 0 else c[k::4][::-1]
            for line in (row, col):
                rev = line[::-1]; s = slide_line(rev)
                if s[3] == 0 or s[3] != 14 and False: pass
                # moving away from the corner: the 16384 at the far end of the slide direction start; it moves when the slid line (reversed) does not keep it at index 3
                sl = slide_line(line[::-1].copy())[::-1]  # slide toward the far end
                if sl[0] != 14: can = True
            if not can: continue
            nc += 1
            out.write(f"{g0 + eg[i]} {label[i]} {int(dies50[i])} {int(d[bi[i]]):016x} {int(d[xi[i]]):016x}\n")
        g0 += ng
print(f"{tot} boards in the stage of the 16384, {nc} with the 16384 in a corner and a move that takes it off")
