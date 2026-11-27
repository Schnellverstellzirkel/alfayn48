# S = sum of tiles. h = S/2 grows by 1 (spawn 2, p=.9) or 2 (spawn 4, p=.1).
# Start: two spawned tiles, h in {2,3,4}.
from fractions import Fraction as F
p2, p4 = F(9,10), F(1,10)
N = 1 << 17
start = {2: p2*p2, 3: 2*p2*p4, 4: p4*p4}
# u[h] = P(walk visits h), ignoring death (pure renewal)
u = [F(0)]*(N+3)
for h,p in start.items(): u[h] += p
for h in range(3, N+3):
    if h-1 >= 2 and h not in start: pass
for h in range(N+3):
    if h < 2: continue
    v = start.get(h, F(0))
    if h-1 >= 2: v += u[h-1]*p2
    if h-2 >= 2: v += u[h-2]*p4
    u[h] = v
    if h > 64: u[h] = F(float(u[h])).limit_denominator(10**15)  # keep it fast; error < 1e-15
bound = u[(1<<16)-2]*p4
print("P(visit 2^16-2) =", float(u[(1<<16)-2]))
print("upper bound P(131072) = P(visit 2^16-2) * 0.1 =", float(bound), " vs 1/11 =", 1/11)
print("P(visit 2^15-1) =", float(u[(1<<15)-1]), "(bottleneck before 65536 is landed on, not jumped)")
print("P(visit 2^14-1) =", float(u[(1<<14)-1]))
# min tiles = popcount(h) over the last stretch before 2^15
for w in (16, 64, 256, 1024):
    xs = range((1<<15)-w, 1<<15)
    print(f"last {w} ages before 65536 is possible: mean min tiles {sum(bin(h).count('1') for h in xs)/w:.2f}, max {max(bin(h).count('1') for h in xs)}")
print("expected moves to reach S = 2^16 (first 65536 possible):", (1<<15)/1.1)
