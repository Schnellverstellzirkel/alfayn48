import numpy as np, sys
dt = np.dtype([('b','<u8'),('m','u1'),('legal','u1'),('fam','u1'),('x','u1'),('h','<u2'),('e','<u2')])
d = np.fromfile(sys.argv[1], dtype=dt); te = d[(d['h']//4)%2==1]; mi = np.fromfile(sys.argv[2], dtype=dt)
def emp(b):
    n = np.zeros(len(b), np.int8)
    for i in range(16): n += (((b >> np.uint64(4*i)) & np.uint64(15)) == 0)
    return n
et, em = emp(te['b']), emp(mi['b'])
print("by empties (test states, share, miss):")
for k in range(17):
    n = (et==k).sum()
    if n: print(f"  {k:2d}: {n:9d} {100*n/len(te):6.2f}%  miss {100*(em==k).sum()/n:6.2f}%")
ht, hm = te['h'], mi['h']; q = np.quantile(ht, np.linspace(0,1,11)).astype(int)
print("by layer decile (h range, miss):")
for a, b in zip(q[:-1], q[1:]):
    n = ((ht>=a)&(ht<b)).sum()
    if n: print(f"  h {a}..{b}: {n:9d}  miss {100*((hm>=a)&(hm<b)).sum()/n:6.2f}%")
print("misses: played move vs mask (move order ULRD = bits 0..3?):")
for pm in range(4): print(f"  played {pm}: {100*(mi['x']==pm).mean():.1f}% of misses; test masks containing it {100*((te['m']>>pm)&1).mean():.1f}%")
