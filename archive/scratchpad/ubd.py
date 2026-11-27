import sys, numpy as np
exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/ubgeo.py').read().split("S='")[0])
S='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad'
rows=[l.split() for l in open(f'{S}/ub_big.txt')]; g=[];k=0
for x in rows:
    cs=cells(int(x[3],16)); bd,nd=int(x[5]),int(x[6])
    if nmove(cs,nd)=='D':
        g.append(float(x[8])-float(x[7])); s=norm(cs); sa=norm(move(cs,nd)[0])
        if k<4:
            k+=1; print('gap %.0f table %s search D, sum %s'%(g[-1],nmove(cs,bd),x[4]))
            for r in range(4): print('   ',' '.join('%5d'%(2**v if v else 0) for v in s[4*r:4*r+4]))
print('D class gap median %.0f, other median'%np.median(g), np.median([float(x[8])-float(x[7]) for x in rows]))
import collections
E=collections.Counter(); L=collections.Counter(); U=collections.Counter()
for x in rows:
    cs=cells(int(x[3],16)); nd=int(x[6]); cl='D' if nmove(cs,nd)=='D' else 'other'
    E[cl,cs.count(0)]+=1; L[cl,sum(move(cs,d)[0]!=cs for d in range(4))]+=1
    s=norm(cs); U[cl, s is not None and (s[4]==0 or s[8]==0 or s[12]==0)]+=1
for cl in ['D','other']:
    n=sum(v for (c,_),v in E.items() if c==cl)
    print(cl,n,'empties',{k:round(v/n,2) for (c,k),v in sorted(E.items()) if c==cl},'legal moves',{k:round(v/n,2) for (c,k),v in sorted(L.items()) if c==cl},'hole in corner column',round(U[cl,True]/n,2))
