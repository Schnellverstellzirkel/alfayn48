# dlogmap.py TRACE DLOG (architecture agent, idea 7): the share of deeper-searched boards (0 to 2 empty cells, live rule 5 or 6 plies)
# on which the deeper search picks another move than the 4-ply search, by tile-sum band and empty cells
import sys, struct, collections
tr, dl = sys.argv[1], sys.argv[2]
w = struct.unpack('<%dQ' % (len(open(tr,'rb').read()) // 8), open(tr,'rb').read())
def ts(b): return sum(1 << ((b >> (4*i)) & 15) for i in range(16) if (b >> (4*i)) & 15)
def ne(b): return sum(1 for i in range(16) if (b >> (4*i)) & 15 == 0)
bands = [0, 24576, 28672, 30720, 31744, 32256, 32512]
def band(s): return max(x for x in bands if s >= x)
den = collections.Counter(); g = []
for x in w:
    if x: g.append(x); continue
    for b in g[0:len(g)-1:2]:
        e = ne(b)
        if e <= 2: den[(band(ts(b)), e)] += 1
    g = []
num = collections.Counter()
for line in open(dl):
    f = line.replace(',', ' ').split()
    hx = [t for t in f if len(t) >= 12 and all(c in '0123456789abcdefx' for c in t.lower())]
    if not hx: continue
    b = int(hx[0], 16); num[(band(ts(b)), ne(b))] += 1
print("band  empty  deeper boards  move changed  share")
for k in sorted(den):
    print("%5d  %5d  %13d  %12d  %5.1f%%" % (k[0], k[1], den[k], num[k], 100.0 * num[k] / den[k]))
