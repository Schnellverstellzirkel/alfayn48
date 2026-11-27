import numpy as np, sys
cs=[(0,1,4,5),(3,2,7,6),(12,13,8,9),(15,14,11,10)]
def load(p):
    b=np.fromfile(p,dtype=np.uint64); return b[b!=0]
def ev(b):
    sh=np.arange(16,dtype=np.uint64)*4
    return ((b[:,None]>>sh)&np.uint64(15)).astype(np.int8)
def block4(e):
    srt=-np.sort(-e,axis=1)[:,:4]; ok=np.zeros(len(e),bool)
    for c in cs:
        sq=e[:,list(c)]; s2=-np.sort(-sq,axis=1)
        ok|=(sq[:,0]==srt[:,0])&(s2==srt).all(1)
    return ok
out={}
for name,p in [("tr11",sys.argv[1]),("empty_s3",sys.argv[2])]:
    b=load(p); res=[]
    for i in range(0,len(b),1<<20):
        x=b[i:i+(1<<20)]; e=ev(x); s=np.where(e>0,1<<e.astype(np.int64),0).sum(1)
        m=(s>=16384)&(s<32768)&(e.max(1)>=14); k=block4(e)
        res.append((x[m&k], s[m&k], m.sum()))
    bb=np.concatenate([r[0] for r in res]); ss=np.concatenate([r[1] for r in res]); tot=sum(r[2] for r in res)
    print(name, "window boards", tot, "block boards", len(bb), "unique", len(np.unique(bb)))
    for lo in range(16384,32768,2048): print("  ",lo, int(((ss>=lo)&(ss<lo+2048)).sum()))
    out[name]=(bb,ss)
bb=np.concatenate([out[k][0] for k in out]); ss=np.concatenate([out[k][1] for k in out])
u,ix=np.unique(bb,return_index=True); print("all unique block boards", len(u)); u.tofile(sys.argv[3]); ss[ix].astype(np.int64).tofile(sys.argv[3]+".sums")
