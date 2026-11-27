# fitness.py: the board at the moment the 128 is made (real games of the network), exact chance to make the 32768 by feature
import numpy as np, collections
src=open('regret.py').read().split("NAME='LRUD'")[0].replace("G=int(sys.argv[1]); vals=sys.argv[2]; show=int(sys.argv[3]) if len(sys.argv)>3 else 0","vals='uni8a_vals.txt'")
exec(src)
NB=[[j for j in (i-4,i+4,i-1 if i%4 else -1,i+1 if i%4<3 else -1) if 0<=j<16] for i in range(16)]
def frame(c):
    for s in range(8):
        t=turn(c,s)
        if t[0]==14 and t[1]==13: return t
    for s in range(8):
        t=turn(c,s)
        if t[0]==14: return t
    return c
rows=[]
for s,e in zip(starts,ends):
    s=int(s); e=int(e)
    for i in range(s+1,e):
        c=cells(b[i]); p=cells(b[i-1])
        if c.count(7)==1 and p.count(7)==0 and all(c.count(v)==1 for v in range(8,15)):
            k=int(b[i])
            if k in V:
                t=frame(c); v=V[k][0]
                top=t[0:4]==[14,13,12,11]; p7=t.index(7); adj=p7 in NB[t.index(8)]
                std=top and t[4:8]==[10,9,8,7]
                small=sorted([x for x in t if 0<x<7],reverse=True); ntiles=16-t.count(0)
                rows.append((v,top,adj,std,ntiles,p7,small,t))
            break
R=rows; n=len(R); allv=np.array([r[0] for r in R]); print(n,'games; exact chance to make the 32768 at the moment the 128 is made: mean %.4f'%allv.mean())
def show(name,mask):
    a=np.array([r[0] for r,m in zip(R,mask) if m]); b2=np.array([r[0] for r,m in zip(R,mask) if not m])
    print(f"   {name:58s} yes: {len(a):5d} boards {a.mean() if len(a) else float('nan'):.4f} | no: {len(b2):5d} boards {b2.mean() if len(b2) else float('nan'):.4f}")
show('top row 16384 8192 4096 2048',[r[1] for r in R])
show('the 128 touches the 256',[r[2] for r in R])
show('stands as 14 13 12 11 / 10 9 8 7',[r[3] for r in R])
S=[r for r in R if r[3]]; print(' among the boards that stand as 14 13 12 11 / 10 9 8 7 (%d):'%len(S))
by=collections.defaultdict(list)
for r in S: by[r[4]-8].append(r[0])
print('   small tiles on the board: '+', '.join(f"{k}: {np.mean(v):.4f} ({len(v)})" for k,v in sorted(by.items())))
by=collections.defaultdict(list)
for r in S: by[r[6][0] if r[6] else 0].append(r[0])
print('   largest small tile: '+', '.join(f"{1<<k if k else 'none'}: {np.mean(v):.4f} ({len(v)})" for k,v in sorted(by.items())))
by=collections.defaultdict(list)
for r in S:
    t=r[7]; third=[x for x in t[8:12]]; big=max(third) if any(third) else 0
    pos=third.index(big) if big else -1
    by[('largest tile of the third row under the 128' if pos==3 else ('under the 1024' if pos==0 else ('in the middle' if pos>0 else 'third row empty')))].append(r[0])
print('   third row: '+', '.join(f"{k}: {np.mean(v):.4f} ({len(v)})" for k,v in sorted(by.items(),key=lambda x:-len(x[1]))))
lo=sorted(S,key=lambda r:r[0])[:5]
for r in lo: print('      %.3f  %s'%(r[0],fmt(r[7])))
