import sys, os, math, collections
# data agent: 2-bit move symbols of a dense frame (.pol): frequencies and order-0 entropy on 8 spread 16 MB samples
f = sys.argv[1]; sz = os.path.getsize(f); c = collections.Counter(); fh = open(f, 'rb')
for k in range(1, 9):
    fh.seek(sz // 9 * k); b = fh.read(1 << 24)
    bc = collections.Counter(b)
    for v, n in bc.items():
        for j in range(4): c[(v >> (2 * j)) & 3] += n
tot = sum(c.values()); h = -sum(n / tot * math.log2(n / tot) for n in c.values())
print(f"{os.path.basename(f)}: {sz >> 20} MB, symbols {[(s, round(n / tot, 3)) for s, n in sorted(c.items())]}, order-0 entropy {h:.3f} bits per state")
