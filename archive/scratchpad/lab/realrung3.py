# realrung2.py RUNG: exact optimum of a rung of the last stage on the boards where real games enter it, for several sets of
# arrangements that the large tiles are allowed to take. Boards kept: those that enter in the standard arrangement.
from lab import *
import sys, collections
M='/mnt/steamlibrary/g2048math/blk/'; S='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad'
G=int(sys.argv[1]); fam=list(range(14,G,-1)); ot=128 if G==7 else 192
def frame(c):
    for s in range(8):
        t=turn(c,s)
        if t[0]==14 and t[1]==13: return t,s
    return None,None
def load(name):
    a=np.fromfile(M+name+'/arr.bin',dtype=np.uint64); return [cells(x) for x in a if sorted([v for v in cells(x) if v])==sorted(fam)]
def building(c):
    for v in range(14,0,-1):
        if c.count(v)!=1: return v
    return 0
b=np.fromfile(S+'/trace31744.bin',dtype=np.uint64); z=np.where(b==0)[0]; st=np.concatenate([[0],z[:-1]+1]); ent=[]; made=[]
k2=len(fam)-4; stdrow=[10,9,8,7][:k2]+[0]*(4-k2); std=[14,13,12,11]+stdrow+[0]*8
for s,e in zip(st,z):
    for i in range(s,e):
        c=cells(b[i])
        if building(c)==G and c.count(G)==0:
            t,_=frame(c)
            if t is not None and [v if v>G else 0 for v in t]==std:
                ent.append(pack(t)); made.append(any(cells(b[j]).count(G)>=1 for j in range(i,e)))
            break
made=np.array(made); print(f"rung of the {1<<G}: {len(ent)} real games enter it in the standard arrangement {fmt(std).replace('#','W')}; the network makes the {1<<G} in {100*made.mean():.2f}% of them")
def run(name,arrs):
    ws=sum(1<<v for v in fam); pool=[]
    for a in arrs:
        for i in range(16):
            if a[i]==0: bb=list(a); bb[i]=1; pool.append(pack(bb)); break
    pf=f'{D}/rr3_pool.bin'; np.array(pool,dtype=np.uint64).tofile(pf); qf=f'{D}/rr3_probe.bin'; np.array(ent,dtype=np.uint64).tofile(qf); of=f'{D}/rr3_vals.txt'
    if os.path.exists(of): os.remove(of)
    r=subprocess.run(['nice','taskset','-c','0-7',BLKU,str(G),pf,'--smin',str(ws),'--target',str(G),'--scap',str(ws+(1<<G)+ot),'--min','1','--hcap',str(((1<<G)+ot)//2),'--u16','--probe',qf,of],capture_output=True,text=True)
    V={int(l.split()[0],16):float(l.split()[1]) for l in open(of)}; vals=np.array([V.get(k,0.0) for k in ent])
    print(f"   {name:62s} {len(arrs):4d} arrangements: failure {100*(1-vals.mean()):6.2f}%",flush=True); return vals
slides=[]
for off in range(0,4-k2+1): slides.append([14,13,12,11]+[0]*off+stdrow[:k2]+[0]*(4-k2-off)+[0]*8)
A=load('uni8a'); Q=load('uni8q')
def top(c): t,_=frame(c); return t is not None and t[0:4]==[14,13,12,11]
run('the large tiles never move',[std])
run('top row fixed, the second row slides as a block',slides)
run('top row fixed, the others anywhere seen in play',[c for c in A if top(c)])
v=run('every arrangement of our own play',A)
run('the wider list (other players, one ring of neighbours)',Q)
