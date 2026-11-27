import numpy as np, sys, collections
M='/mnt/steamlibrary/g2048math/pools/'
w=np.fromfile(M+(sys.argv[3] if len(sys.argv)>3 else 'trace_f94_3ply_16384.bin'),dtype=np.uint64)
z=np.flatnonzero(w==0); st=np.concatenate(([0],z[:-1]+1)); en=z
LO=int(sys.argv[1]); H=int(sys.argv[2]); STEP=10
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
def norm(b):
    e=[(int(b)>>(4*i))&15 for i in range(16)]
    top=sorted([(-e[i],i) for i in range(16) if e[i]>=10])
    if len(top)!=4: return None
    for p in perms:
        if tuple(p[i] for _,i in top)==(0,1,2,3):
            f=[0]*16
            for i in range(16): f[p[i]]=e[i]
            return f
    return None
cnt=collections.Counter(); dth=collections.Counter(); tot=0; totd=0
def tsum(b): return sum((1<<((int(b)>>(4*i))&15)) for i in range(16) if (int(b)>>(4*i))&15)
for a,b in zip(st,en):
    if b<=a: continue
    L=b-a; fb=w[b-1]; fs=tsum(fb); mx=max((int(fb)>>(4*i))&15 for i in range(16)); dead=mx<15 and fs<31744
    for k in range(0,L,STEP):
        f=norm(w[a+k])
        if f is None: continue
        if sum(1<<x for x in f if x>=10)>=31744: break
        pk=tuple(f[:4])+tuple((f[i] if f[i]>=LO else 0) for i in range(4,8))
        d=dead and (L-1-k)<=H
        cnt[pk]+=1; dth[pk]+=int(d); tot+=1; totd+=int(d)
print('top row = the four tiles of 1024 and above in order | tiles of 2^%d to 512 shown | horizon %d moves | %d boards, death %.3f%%'%(LO,H,tot,100*totd/tot))
def draw(pk): return ' / '.join(' '.join(('%d'%x if x else '.') for x in pk[4*r:4*r+4]) for r in range(2))
print('most frequent:')
for pk,c in sorted(cnt.items(),key=lambda kv:(kv[0][:4],-kv[1])):
    if c>=400: print('  %-32s %7d boards (%5.2f%%)  death %5.2f%%  (%4.1f%% of the death weight)'%(draw(pk),c,100*c/tot,100*dth[pk]/c,100*dth[pk]/totd))
print('by deaths:')
for pk,d in dth.most_common(0): print('  %-32s %7d boards (%5.2f%%)  death %5.2f%%  (%4.1f%% of the death weight)'%(draw(pk),cnt[pk],100*cnt[pk]/tot,100*d/cnt[pk],100*d/totd))
