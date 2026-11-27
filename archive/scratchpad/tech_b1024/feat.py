import numpy as np, glob, collections
sh=np.arange(16,dtype=np.uint64)*np.uint64(4)
def nb(i): r,k=divmod(i,4); return [j for j in (i-4 if r else -1, i+4 if r<3 else -1, i-1 if k else -1, i+1 if k<3 else -1) if j>=0]
rows=[]
for f in sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin')):
    d=np.fromfile(f,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
    for a,e in zip(st,z):
        g=d[a:e]
        if len(g)<6: continue
        c0=((g[:2,None]>>sh)&np.uint64(15)).astype(np.int64); s0=np.where(c0>0,1<<c0,0).sum(1)
        bs=g[::2] if s0[0]==s0[1] else g
        c=((bs[:,None]>>sh)&np.uint64(15)).astype(np.int64); s=np.where(c>0,1<<c,0).sum(1)
        k=np.flatnonzero(s>=30720)
        if len(k)==0 or s[0]>64: continue
        i0=k[0]
        if c[i0].max()>=15: continue
        won=c.max()>=15; smax=s.max()
        died=(not won) and smax<31744
        if not (died or smax>=31744 or won): continue
        for X in (30720,31000,31250,31500):
            j=np.flatnonzero(s>=X)
            if len(j)==0: continue
            j=j[0]
            if s[j]>=31744: continue
            row=c[j].tolist(); emp=row.count(0)
            small=[x for x in row if 0<x<10]; top=max(small) if small else 0
            # the largest small tile next to the 2048 (chain end)?
            i11=row.index(11) if 11 in row else -1
            adj=int(i11>=0 and any(row[q]==top for q in nb(i11))) if top else 0
            ndist=len(set(small)); dup=len(small)-ndist
            rows.append((X,int(died),emp,top,adj,dup,len(bs)-j))
R=np.array(rows)
for X in (30720,31000,31250,31500):
    r=R[R[:,0]==X]; n=len(r); h=r[:,1].mean()
    print(f"== at {X}: {n} games still in the step, death in the step {100*h:.2f}%")
    for name,col,bins in (('empty cells',2,[(0,0),(1,1),(2,2),(3,3),(4,16)]),('largest small tile (2^k)',3,[(0,6),(7,7),(8,8),(9,9)]),('it touches the 2048',4,[(0,0),(1,1)]),('repeated small tiles',5,[(0,0),(1,1),(2,2),(3,16)])):
        out=[]
        for lo,hi in bins:
            m=(r[:,col]>=lo)&(r[:,col]<=hi)
            if m.sum()>=20: out.append(f"{lo if lo==hi else str(lo)+'-'+str(hi)}: n {m.sum()} death {100*r[m,1].mean():.1f}%")
        print(f"   {name}: " + " | ".join(out))
