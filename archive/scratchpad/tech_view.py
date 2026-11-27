import sys, numpy as np
d = np.fromfile(sys.argv[1], dtype='<u8'); games=[]; cur=[]
for x in d:
    if x == 0: games.append(cur); cur=[]
    else: cur.append(int(x))
def cells(b): return [(b >> (4*i)) & 15 for i in range(16)]
def tsum(b): return sum(1 << v for v in cells(b) if v)
def alive(b):
    c = cells(b)
    for r in range(4):
        for k in range(4):
            v = c[r*4+k]
            if v == 0: return True
            if k < 3 and c[r*4+k+1] == v: return True
            if r < 3 and c[(r+1)*4+k] == v: return True
    return False
def fmt(v): return '.' if v == 0 else (str(1<<v) if v < 10 else ['1k','2k','4k','8k','16k','32k'][v-10])
def rows(b): c = cells(b); return [' '.join(f"{fmt(v):>4}" for v in c[r*4:r*4+4]) for r in range(4)]
gi = int(sys.argv[2]); step = int(sys.argv[3]); last = int(sys.argv[4])
lost = [g for g in games if not alive(g[-1])]
g = lost[gi]; bs = g[0:-1:2] + [g[-1]]
print("game", gi, "moves", len(bs)-1)
sel = list(range(0, len(bs), step))[:4] + list(range(max(0, len(bs)-last), len(bs)))
for k in range(0, len(sel), 6):
    ch = sel[k:k+6]
    print('   '.join(f"#{i:<4} s{tsum(bs[i]):<6}" + ' '*(19-12-len(str(tsum(bs[i])))-len(str(i))+5) for i in ch))
    R = [rows(bs[i]) for i in ch]
    for r in range(4): print('   '.join(x[r] for x in R))
    print()
