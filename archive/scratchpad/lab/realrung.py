# realrung.py: the laboratory optimum of the rung of the 128 on the boards where real games enter it
from gamb import *
S='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad'
b=np.fromfile(S+'/trace31744.bin',dtype=np.uint64); z=np.where(b==0)[0]; st=np.concatenate([[0],z[:-1]+1])
def building(c):
    for v in range(14,0,-1):
        if c.count(v)!=1: return v
    return 0
ent=[]; made=[]
for s,e in zip(st,z):
    k=None
    for i in range(s,e):
        c=cells(b[i])
        if building(c)==7 and c.count(7)==0: k=i; break
    if k is None: continue
    ok=any(cells(b[i]).count(7)>=1 for i in range(k,e)); ent.append(int(b[k])); made.append(ok)
print(len(ent),'real games enter the rung of the 128 (no 128 on the board); the network then makes a 128 in %.2f%%'%(100*np.mean(made)))
ws=sum(1<<v for v in fam); pool=[]
for a in A:
    for i in range(16):
        if a[i]==0: bb=list(a); bb[i]=1; pool.append(pack(bb)); break
pf=f'{D}/rr_pool.bin'; np.array(pool,dtype=np.uint64).tofile(pf); qf=f'{D}/rr_probe.bin'; np.array(ent,dtype=np.uint64).tofile(qf); of=f'{D}/rr_vals.txt'
G=7; ot=128
r=subprocess.run(['nice','taskset','-c','0-7',BLKU,str(G),pf,'--smin',str(ws),'--target',str(G),'--scap',str(ws+(1<<G)+ot),'--min','1','--hcap',str(((1<<G)+ot)//2),'--u16','--probe',qf,of],capture_output=True,text=True)
print([l for l in r.stdout.split('\n') if 'probe' in l])
V={int(l.split()[0],16):float(l.split()[1]) for l in open(of)}
vals=np.array([V.get(k,-1) for k in ent]); inn=vals>=0; made=np.array(made)
print('boards in the table: %d of %d; laboratory value on them: mean %.4f; the network makes the 128 from them in %.2f%%'%(inn.sum(),len(ent),vals[inn].mean(),100*made[inn].mean()))
sm=np.array([sum(1<<v for v in cells(k) if 0<v<7) for k in ent])
for lo,hi in ((0,16),(16,40),(40,80),(80,130)):
    m=inn&(sm>=lo)&(sm<hi)
    if m.sum(): print(f"   small tiles already on the board sum {lo} to {hi}: {m.sum()} games, laboratory value {vals[m].mean():.4f}, network {100*made[m].mean():.1f}%")
low=[(vals[i],ent[i],made[i]) for i in range(len(ent)) if inn[i]]; low.sort()
for v,k,mk in low[:5]+low[len(low)//2:len(low)//2+3]: print('   %.3f %s  %s'%(v,fmt(cells(k)).replace('#','W'),'made' if mk else 'died'))
