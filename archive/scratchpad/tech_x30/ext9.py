# the 9-cell stage: row 0 = 14 13 12 10, row 1 = x 7 8 9 (canonical frame from the 30720 crossing)
import numpy as np, glob, pickle, sys
sys.path.insert(0, sys.argv[2]); from lib import SY, mv
sh=np.arange(16,dtype=np.uint64)*np.uint64(4); out=[]
def inframe(b): return b[:4]==[14,13,12,10] and b[5:8]==[7,8,9]
for f in sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin')):
    d=np.fromfile(f,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
    for a,e in zip(st,z):
        g=d[a:e]
        if len(g)<6: continue
        c=((g[:,None]>>sh)&np.uint64(15)).astype(np.int64); s=np.where(c>0,1<<c,0).sum(1)
        if s[0]!=s[1] or s[0]>64: continue
        B=c[0::2]; A=c[1::2]; sB=s[0::2]; k=np.flatnonzero(sB>=30720)
        if len(k)==0 or B[k[0]].max()>=15: continue
        i0=int(k[0]); b0=B[i0]; sym=None
        for p in SY:
            q=b0[p]
            if q[0]==b0.max() and q[1]==13: sym=p; break
        if sym is None or not inframe(B[i0][sym].tolist()): continue
        j0=i0
        while j0>0 and inframe(B[j0-1][sym].tolist()): j0-=1
        steps=[]; ended='dead'
        for j in range(j0,len(A)):
            b=B[j][sym].tolist()
            if not inframe(b): ended='changed'; break
            af=A[j][sym].tolist(); dd=[x for x in 'LRUD' if mv(b,x)==af]; dd=dd[0] if dd else '?'
            steps.append((tuple([b[4]]+b[8:]),dd))
        out.append(dict(won=bool(c.max()>=15),steps=steps,ended=ended))
pickle.dump(out,open(sys.argv[1],'wb'))
with open(sys.argv[1]+'.states','w') as fo:
    for o in out:
        for s,_ in o['steps']: fo.write(' '.join(map(str,s))+'\n')
import collections; print(len(out), collections.Counter(o['ended'] for o in out), sum(len(o['steps']) for o in out))
