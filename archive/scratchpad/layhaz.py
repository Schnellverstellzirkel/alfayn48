import numpy as np, sys, collections
M='/mnt/steamlibrary/g2048math/pools/'
w=np.fromfile(M+'trace_f94_3ply_16384.bin',dtype=np.uint64)
z=np.flatnonzero(w==0); st=np.concatenate(([0],z[:-1]+1)); en=z
G=int(sys.argv[1]); H=int(sys.argv[2]); STEP=10
perms=[]
for t in range(8):
    p=[0]*16
    for r in range(4):
        for c in range(4):
            a,b=r,c
            if t&1: a,b=b,a
            if t&2: b=3-b
            if t&4: a=3-a
            p[4*r+c]=4*a+b
    perms.append(p)
def key(b):
    e=[(int(b)>>(4*i))&15 for i in range(16)]
    big=sorted([(-e[i],i) for i in range(16) if e[i]>=G])
    best=None
    for p in perms:
        k=tuple(p[i] for _,i in big)
        if best is None or k<best: best=k
    # gaps: which ranks are missing between consecutive chain tiles
    ex=tuple(-x for x,_ in big)
    return best, ex
cnt=collections.Counter(); dth=collections.Counter(); tot=0; totd=0
def tsum(b): return sum((1<<((int(b)>>(4*i))&15)) for i in range(16) if (int(b)>>(4*i))&15)
for a,b in zip(st,en):
    if b<=a: continue
    L=b-a; fb=w[b-1]; fs=tsum(fb); mx=max((int(fb)>>(4*i))&15 for i in range(16)); dead=mx<15 and fs<31744
    for k in range(0,L,STEP):
        bb=w[a+k]
        pk,ex=key(bb)
        if len(ex)<2 or ex[0]!=14: continue
        s=sum(1<<x for x in ex)
        if s>=31744: break
        d=dead and (L-1-k)<=H
        cnt[pk]+=1; dth[pk]+=int(d); tot+=1; totd+=int(d)
print('G=%d horizon %d moves | %d boards sampled, death within the horizon %.3f%%'%(G,H,tot,100*totd/tot))
def draw(pk):
    g=['.']*16
    for r,i in enumerate(pk): g[i]='ABCDEFGH'[r]
    return ' / '.join(''.join(g[4*r:4*r+4]) for r in range(4))
print('most frequent placements (A = largest tile):')
for pk,c in cnt.most_common(28): print('  %s  %7d boards (%5.2f%%)  death %.2f%%  (%d)'%(draw(pk),c,100*c/tot,100*dth[pk]/c,dth[pk]))
print('placements by deaths:')
for pk,d in dth.most_common(28): print('  %s  %7d boards (%5.2f%%)  death %.2f%%  (%d, %.1f%% of the death weight)'%(draw(pk),cnt[pk],100*cnt[pk]/tot,100*d/cnt[pk],d,100*d/totd))
