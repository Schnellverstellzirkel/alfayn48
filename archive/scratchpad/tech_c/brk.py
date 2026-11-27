# brk.py R3 J8 OUT: for each chosen break (agent A's file), the best non-breaking move by the ply-8 judge.
# Chain: the largest tile and the ranks below it, each present once. A move breaks when a chain cell changes other than by a
# merge into it (the cell's value rises by one). OUT lines in the cmp.py format (pd = played, sd = best non-breaking) plus
# the ply-8 gap (non-breaking minus played) and the rung-3 gap.
import sys
from feat import cells, move
def chain(b):
    c = cells(b); m = max(c); out = []
    while m > 0 and c.count(m) == 1: out.append(c.index(m)); m -= 1
    return out
def breaks(b, x):
    cb, cx = cells(b), cells(x)
    return any(cx[i] != cb[i] and cx[i] != cb[i] + 1 for i in chain(b))
def load(f):
    o = {}
    for l in open(f):
        a, s = l.split('|'); w = a.split(); o[(w[1], w[2])] = (w, [None if t == 'nan' else float(t) for t in s.split()])
    return o
R = load(sys.argv[1]); J = load(sys.argv[2]); out = open(sys.argv[3], 'w'); n = nj = nr = 0
for k, (w, sj) in J.items():
    b = int(w[0], 16); x = int(w[6], 16); pd = [d for d in range(4) if move(b, d) == x][0]
    if not breaks(b, x): continue
    nb = [d for d in range(4) if sj[d] is not None and not breaks(b, move(b, d))]
    if not nb: continue
    n += 1; sd = max(nb, key=lambda d: sj[d]); sr = R[k][1]
    gj = sj[sd] - sj[pd]; gr = sr[sd] - sr[pd]; nj += gj > 0; nr += gr > 0
    out.write(f"{' '.join(w[:7])} {pd} {sd} {gj:.2f} {gr:.2f}\n")
print(f"{n} breaks with a non-breaking move | ply 8 prefers the non-breaking move on {nj} | rung 3 on {nr}")
