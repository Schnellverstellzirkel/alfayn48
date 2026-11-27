# exit11.py: the squeeze before the 2048 with and without its "make the 2048" table: what stands when the 2048 appears
import numpy as np, collections
def cells(x): x=int(x); return [(x>>(4*i))&15 for i in range(16)]
def turn(c,s):
    o=[0]*16
    for r in range(4):
        for q in range(4):
            r2,c2=(q,r) if s&4 else (r,q)
            if s&1: c2=3-c2
            if s&2: r2=3-r2
            o[4*r2+c2]=c[4*r+q]
    return o
def fmt(c): return ' / '.join(' '.join('%2s'%('.' if v==0 else v) for v in c[4*r:4*r+4]) for r in range(4))
def frame(c):
    for s in range(8):
        t=turn(c,s)
        if t[0]==14 and t[1]==13: return t
    for s in range(8):
        t=turn(c,s)
        if t[0]==14: return t
    return c
for name,f in (('table with the home condition, asked first','x11h_trace.bin'),('table without it, asked first','x11u_trace.bin'),('no table','x11b_trace.bin')):
    b=np.fromfile(f,dtype=np.uint64); z=np.where(b==0)[0]; st=np.concatenate([[0],z[:-1]+1]); n=made=won=wonm=0; top=0; arr=collections.Counter(); tiles=[]; r1024=0
    for s,e in zip(st,z):
        if e<=s: continue
        n+=1; w=cells(b[e-1]).count(14)>=2; won+=w
        for i in range(s,e):
            c=cells(b[i])
            if c.count(11)>=1:
                made+=1; wonm+=w; t=frame(c); top+= t[0:4]==[14,13,12,11]; tiles.append(16-t.count(0)); arr[tuple(v if v>=11 else 0 for v in t)]+=1
                r1024+= any(cells(b[j]).count(10)>=1 for j in range(i,e))
                break
    print(f"{name}: {n} games; makes the 2048 in {100*made/n:.2f}%; wins the game in {100*won/n:.2f}%; of the games with the 2048, {100*r1024/made:.2f}% go on to a 1024 and {100*wonm/made:.2f}% win")
    print(f"   when the 2048 appears: top row 16384 8192 4096 2048 in {100*top/made:.1f}%; tiles on the board {np.mean(tiles):.2f}")
    for k,v in arr.most_common(4): print(f"      {100*v/made:5.1f}%  {fmt(list(k))}")
