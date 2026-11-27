# gamb.py: what the moves of large tiles are worth in the rung of the 128 (seven large tiles 16384 .. 256, nine free cells).
# The exact optimum is computed with different sets of allowed arrangements of the large tiles, all taken from real play.
from lab import *
import collections, sys
M='/mnt/steamlibrary/g2048math/blk/'
def canon_frame(c):
    # turn so that the 16384 is top left and the 8192 beside it in the top row, when possible
    for s in range(8):
        t=turn(c,s)
        if t[0]==14 and t[1]==13: return t
    for s in range(8):
        t=turn(c,s)
        if t[0]==14: return t
    return c
def load(name,fam):
    a=np.fromfile(M+name+'/arr.bin',dtype=np.uint64); out=[]
    for x in a:
        c=cells(x)
        if sorted([v for v in c if v])==sorted(fam): out.append(c)
    return out
def run(name,arrs,G,ot,probe_arr,cores='0-7'):
    ws=sum(1<<v for v in arrs[0] if v); pool=[]
    for a in arrs:
        for i in range(16):
            if a[i]==0:
                b=list(a); b[i]=1; pool.append(pack(b)); break
    tag=name.replace(' ','_').replace(',',''); pf=f'{D}/{tag}_pool.bin'; np.array(pool,dtype=np.uint64).tofile(pf)
    P=starts(probe_arr); qf=f'{D}/{tag}_probe.bin'; np.array([pack(p) for p,_ in P],dtype=np.uint64).tofile(qf); of=f'{D}/{tag}_vals.txt'
    if os.path.exists(of): os.remove(of)
    cmd=['nice','taskset','-c',cores,BLKU,str(G),pf,'--smin',str(ws),'--target',str(G),'--scap',str(ws+(1<<G)+ot),'--min','1','--hcap',str(((1<<G)+ot)//2),'--u16','--probe',qf,of]
    r=subprocess.run(cmd,capture_output=True,text=True)
    V={int(l.split()[0],16):float(l.split()[1]) for l in open(of)}; v=sum(w*V[pack(p)] for p,w in P if pack(p) in V)/sum(w for p,w in P if pack(p) in V)
    print(f"{name:58s} {len(arrs):4d} arrangements: failure {100*(1-v):6.2f}%",flush=True); return v
fam=[14,13,12,11,10,9,8]; std=[14,13,12,11,10,9,8,0]+[0]*8
A=load('uni8a',fam); Q=load('uni8q',fam)
def is_top(c): t=canon_frame(c); return t[0:4]==[14,13,12,11]
def row2(c): t=canon_frame(c); return t[0:4]==[14,13,12,11] and sorted(t[4:8])==[0,8,9,10]
run('top row fixed, second row packed left or right',[std,[14,13,12,11,0,10,9,8]+[0]*8],7,128,std)
run('top row fixed, the three others anywhere seen in play',[c for c in A if is_top(c)],7,128,std)
run('every arrangement of our own play (seen 10 times)',A,7,128,std)
run('the wider list (other players and one ring of neighbours)',Q,7,128,std)
