# order_read.py TRACE: at the moment the second 256 is made in the last stage, where do the seven large tiles (16384 to 256) stand:
# home cells in order, home cells out of order, or off the home cells; and the win rate of each case.
import sys, numpy as np, collections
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
b=np.fromfile(sys.argv[1],dtype=np.uint64); z=np.where(b==0)[0]; st=np.concatenate([[0],z[:-1]+1]); R=collections.defaultdict(lambda:[0,0]); n=0; ng=0
for s,e in zip(st,z):
    if e<=s: continue
    ng+=1; C=[cells(x) for x in b[s:e]]; won=C[-1].count(14)>=2
    for i in range(1,len(C)):
        p=C[i-1]; c=C[i]
        if all(p.count(v)==1 for v in range(8,15)) and not all(c.count(v)==1 for v in range(8,15)):
            # p = the last board with the seven large tiles; where did they stand
            k='off the home cells'
            for q in range(8):
                t=turn(p,q); big=[v if v>=8 else 0 for v in t]
                if all(big[j]>0 for j in range(7)) :
                    k='home cells, in order' if big[0:7]==[14,13,12,11,10,9,8] else 'home cells, out of order'; break
            R[k][0]+=1; R[k][1]+=won; n+=1; break
print(sys.argv[1].split('/')[-1],f'{ng} games, {n} make the second 256')
for k,v in sorted(R.items(),key=lambda kv:-kv[1][0]): print(f'   {100*v[0]/max(n,1):5.1f}%  win {100*v[1]/max(v[0],1):5.1f}%  {k}')
