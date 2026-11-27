# cascfeat.py (tech A 2026-11-26): the cascade states of casc_states.txt against the strict bounds of data's it4 dumps (SB exact leaf:
# qa, ql, qu; SH home-guarded exact leaf: qa; A layout leaf), and board features of forward (merge better) against reverse (wait better).
# Certified as certsplit.py: SH's alternative = SB's alternative and SH qa > SB qu (exact leaves), and A agrees (A qa > A qu, same alt).
import numpy as np, sys, collections, os
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/free11')
from f11lib import mv, cells
F='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/f11pi'; W='/mnt/steamlibrary/g2048math/techA/free11'
dt=np.dtype([('k','<u8'),('a','u1'),('p','u1'),('f','u1'),('qa','<f4'),('ql','<f4'),('qu','<f4'),('w','<f4')])
R=[l.split() for l in open(f'{W}/casc_states.txt')]
keys=np.array(sorted({int(r[2],16) for r in R}),dtype=np.uint64)
def scan(n):
    m=np.memmap(f'{F}/it4{n}_gain.bin',dtype=dt,mode='r'); out={}
    for s in range(0,len(m),4_000_000):
        x=np.array(m[s:s+4_000_000]); h=np.isin(x['k'],keys)
        for r in x[h]: out[int(r['k'])]=r
    return out
SB,SH,A=scan('SB'),scan('SH'),scan('A')
def snake(b):
    c=lambda i:(b>>(4*i))&15; mi=0
    for i in range(16):
        if c(i)>c(mi): mi=i
    r,cc=divmod(mi,4)
    if r not in (0,3) or cc not in (0,3): return None
    dr=1 if r==0 else -1; dc=1 if cc==0 else -1; at=lambda x,y:x*4+y
    rows=c(at(r,cc+dc))>=c(at(r+dr,cc)); p=[]
    for k in range(4):
        line=[at(r+dr*k,cc+dc*j) if rows else at(r+dr*j,cc+dc*k) for j in range(4)]
        if k%2: line=line[::-1]
        p+=line
    h=0; v=10
    for q in p[4:]:
        if c(q) and c(q)+1==v: h+=1; v=c(q)
        else: break
    wall=('U' if r==0 else 'D') if rows else ('L' if cc==0 else 'R')
    return p,3+h,wall
def nbrs(i): r,c=divmod(i,4); return [x*4+y for x,y in ((r-1,c),(r+1,c),(r,c-1),(r,c+1)) if 0<=x<4 and 0<=y<4]
def emp(b): return sum(1 for v in cells(b) if v==0)
def inline_pair(b,q):
    v=(b>>(4*q))&15; r,cc=divmod(q,4)
    for dr,dc in ((0,1),(0,-1),(1,0),(-1,0)):
        x,y=r+dr,cc+dc
        while 0<=x<4 and 0<=y<4:
            w=(b>>(4*(x*4+y)))&15
            if w: 
                if w==v: return True
                break
            x+=dr; y+=dc
    return False
rows=[]
for r in R:
    cls,bb,k,ts,mg,wt,pair=r[0],int(r[1],16),int(r[2],16),int(r[3]),r[4],r[5],int(r[6]); sc=float(r[9]); reach=float(r[7])
    sb,sh,la=SB.get(k),SH.get(k),A.get(k)
    if sb is None or sh is None or la is None: continue
    cert= sh['a']==sb['a'] and sh['qa']>sb['qu'] and la['a']==sb['a'] and la['qa']>la['qu']
    marg=float(sh['qa']-sb['qu']); width=float(sb['qu']-sb['ql'])
    sn=snake(bb)
    if sn is None: continue
    p,tl,wall=sn; pv=pair.bit_length()-1; c=cells(bb)
    pos=[p.index(i) for i in range(16) if c[i]==pv]; dist=min(abs(x-tl) for x in pos) if pos else 99
    am=mv(bb,mg); aw=mv(bb,wt)
    # after the merge: the merged tile has an equal partner in line (the cascade can go on next move)
    nxt=any(inline_pair(am,i) for i in range(16) if cells(am)[i]==pv+1)
    waitpair=any(inline_pair(aw,i) for i in range(16) if cells(aw)[i]==pv)   # the pair is still there after waiting
    slot=any(c[q]==0 for q in nbrs(p[tl]))
    wsmall=sum(1 for v in cells(bb) if v)-sum(1 for v in cells(aw) if v)   # merges made by the wait move
    rows.append(dict(cls=cls,sc=sc,reach=reach,cert=cert,marg=marg,width=width,ts=ts,pair=pair,empty=emp(bb),em_m=emp(am),em_w=emp(aw),
        dist=dist,pairtail=dist==0,next=nxt,waitpair=waitpair,slot=slot,wsmall=wsmall,mwall=mg==wall,wwall=wt==wall,tl=tl))
print(f'states read {len(rows)} of {len(R)} (the rest: 16384 out of its corner, or not in a dump)')
for cl in ('forward','reverse'):
    X=[x for x in rows if x['cls']==cl]; m=sum(x['sc'] for x in X)
    cm=sum(x['sc'] for x in X if x['cert']); near=sum(x['sc'] for x in X if x['marg']>-0.01); near2=sum(x['sc'] for x in X if x['marg']>-0.003)
    print(f'== {cl}: {len(X)} states, {100*m:.3f} points; certified {sum(x["cert"] for x in X)} states {100*cm:.4f} points; margin above -0.003: {100*near2:.4f}, above -0.01: {100*near:.4f}; mean width {np.average([x["width"] for x in X],weights=[x["sc"] for x in X]):.3f}')
    for nm,f in (('pair',lambda x:x['pair'] if x['pair']<256 else '256+'),('sum',lambda x:'<30464' if x['ts']<30464 else '30464-30719' if x['ts']<30720 else '30720+')):
        T=collections.defaultdict(lambda:[0,0.0,0.0,0])
        for x in X: t=T[f(x)]; t[0]+=1; t[1]+=x['sc']; t[2]+=x['sc']*x['cert']; t[3]+=x['cert']
        for kk in sorted(T,key=str): t=T[kk]; print(f'   {nm} {str(kk):12s} states {t[0]:6d} points {100*t[1]:.4f} certified {t[3]} ({100*t[2]:.4f})')
print('== features, weighted by reach x gap (mean forward | mean reverse), and state shares')
for f in ('empty','em_m','em_w','dist','pairtail','next','waitpair','slot','wsmall','mwall','wwall','tl'):
    a=[x for x in rows if x['cls']=='forward']; b_=[x for x in rows if x['cls']=='reverse']
    fa=np.average([float(x[f]) for x in a],weights=[x['sc'] for x in a]); fb=np.average([float(x[f]) for x in b_],weights=[x['sc'] for x in b_])
    ua=np.mean([float(x[f]) for x in a]); ub=np.mean([float(x[f]) for x in b_])
    print(f'   {f:9s} weighted {fa:6.3f} | {fb:6.3f}    unweighted {ua:6.3f} | {ub:6.3f}')
import pickle; pickle.dump(rows,open(f'{W}/casc_feat.pkl','wb'))
