# fitread.py: the player that only wants to make the 128 against the exact player of the real game, from the same boards:
# does it make the 128, what does the board look like at that moment, and how does the game end.
import numpy as np, collections
from lab import cells, turn, fmt
NB=[[j for j in (i-4,i+4,i-1 if i%4 else -1,i+1 if i%4<3 else -1) if 0<=j<16] for i in range(16)]
def frame(c):
    for s in range(8):
        t=turn(c,s)
        if t[0]==14 and t[1]==13: return t
    for s in range(8):
        t=turn(c,s)
        if t[0]==14: return t
    return c
for name,f in (('unit: the 128 in its place, then the exact table','unit128_trace.bin'),('the exact table of the real game all along','fit_real_trace.bin')):
    b=np.fromfile(f,dtype=np.uint64); z=np.where(b==0)[0]; st=np.concatenate([[0],z[:-1]+1]); n=0; made=0; won=0; wonm=0; adj=0; top=0; row2=0; arr=collections.Counter(); tiles=[]
    for s,e in zip(st,z):
        if e<=s: continue
        n+=1; w=cells(b[e-1]).count(14)>=2; won+=w
        for i in range(s,e):
            c=cells(b[i])
            if c.count(7)>=1:
                made+=1; wonm+=w; t=frame(c)
                p7=[j for j in range(16) if t[j]==7][0]; p8=t.index(8) if t.count(8)==1 else None
                adj+= p8 is not None and p7 in NB[p8]; top+= t[0:4]==[14,13,12,11]; row2+= t[0:4]==[14,13,12,11] and sorted(t[4:8])==[7,8,9,10]
                arr[tuple(v if v>=7 else 0 for v in t)]+=1; tiles.append(16-t.count(0))
                break
    print(f"{name}: {n} games; makes the 128 in {100*made/n:.2f}%; wins the game in {100*won/n:.2f}% ({100*wonm/max(made,1):.2f}% of the games that made the 128)")
    print(f"   at the moment the 128 appears: it touches the 256 in {100*adj/made:.1f}%; top row whole in {100*top/made:.1f}%; top row whole and second row 1024 512 256 128 in {100*row2/made:.1f}%; tiles on the board {np.mean(tiles):.2f}")
    for k,v in arr.most_common(4): print(f"      {100*v/made:5.1f}%  {fmt(list(k)).replace('#','W')}")
