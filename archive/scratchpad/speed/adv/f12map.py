# architecture agent 2026-11-25: f12map.py POLBIN REF: which reading of data's free12 policy bytes gives the ref rows' real-board moves
import sys, numpy as np
sys.path.insert(0, '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/adv'); from trmv import mv
M64 = (1 << 64) - 1
def fsym(b, k):
    if k & 4:
        a = (b & 0xF0F00F0FF0F00F0F) | ((b & 0x0000F0F00000F0F0) << 12) | ((b & 0x0F0F00000F0F0000) >> 12); a &= M64
        b = (a & 0xFF00FF0000FF00FF) | ((a & 0x00FF00FF00000000) >> 24) | ((a & 0x00000000FF00FF00) << 24); b &= M64
    if k & 1: b = ((b & 0xF000F000F000F000) >> 12) | ((b & 0x0F000F000F000F00) >> 4) | ((b & 0x00F000F000F000F0) << 4) | ((b & 0x000F000F000F000F) << 12); b &= M64
    if k & 2: b = (b >> 48) | ((b >> 16) & 0xFFFF0000) | ((b << 16) & 0xFFFF00000000) | ((b << 48) & M64)
    return b
def mask(b):
    m = b
    for i in range(16):
        if (b >> (4 * i)) & 15 >= 11: m |= 15 << (4 * i)
    return m
def key(b): m = mask(b); return min(fsym(m, s) for s in range(8))
raw = np.fromfile(sys.argv[1], dtype=[('k', '<u8'), ('a', 'u1'), ('e', 'u1')])
D = {int(r['k']): (int(r['a']), int(r['e'])) for r in raw}
def canon_frame(b, m):   # stored bits in the frame of the least turn of mask(b): real bits
    mb = mask(b); s0 = min(range(8), key=lambda s: fsym(mb, s)); tb = fsym(b, s0); o = 0
    for d2 in range(4):
        if not m >> d2 & 1: continue
        ta = mv(tb, d2)
        if ta == tb: continue
        for d in range(4):
            y = mv(b, d)
            if y != b and fsym(y, s0) == ta: o |= 1 << d
    return o
def ranked(b): return sorted((key(mv(b, d)), d) for d in range(4) if mv(b, d) != b)
def rank_bits(b, m):
    r = ranked(b); return sum(1 << d for i, (_, d) in enumerate(r) if m >> i & 1)
ok = {'keys': 0, 'found': 0, 'canon a': 0, 'canon e': 0, 'rank a': 0, 'rank e': 0}; n = 0
for l in open(sys.argv[2]):
    p = l.split(); b = int(p[0], 16); k = int(p[1], 16); a, e = int(p[2]), int(p[3]); n += 1
    ok['keys'] += key(b) == k
    if k not in D: continue
    ok['found'] += 1; sa, se = D[k]
    ok['canon a'] += canon_frame(b, sa) == a; ok['canon e'] += canon_frame(b, se) == e
    ok['rank a'] += rank_bits(b, sa) == a; ok['rank e'] += rank_bits(b, se) == e
print(n, "rows", ok, f"| {len(D)} records")
