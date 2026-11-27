# slope.py STEP: STEP=pools builds the reduced pools (drop the lightest arrangements carrying 1% / 5% of the closure mass);
# STEP=fill Q builds the value files for the ledger: zero-filled (same arrivals) and subset (only boards still listed), plus solve A on the subset
import sys, numpy as np
SQ="/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq"; O=SQ+"/../opt3"; D=SQ+"/slope"
def perms():
    P=[]
    for t in range(2):
        for fr in range(2):
            for fc in range(2):
                p=[]
                for i in range(16):
                    r,c=divmod(i,4)
                    if t: r,c=c,r
                    if fr: r=3-r
                    if fc: c=3-c
                    p.append(4*r+c)
                P.append(p)
    return P
PS=perms()
def key(b):
    b=np.asarray(b,dtype=np.uint64); nib=np.stack([(b>>np.uint64(4*i))&np.uint64(15) for i in range(16)],1); nib[nib<8]=0
    best=None
    for p in PS:
        k=np.zeros(len(b),dtype=np.uint64)
        for i in range(16): k|=nib[:,i]<<np.uint64(4*p[i])
        best=k if best is None else np.minimum(best,k)
    return best
if sys.argv[1]=="pools":
    pool=np.fromfile(O+"/listA_uni8q.bin",dtype="<u8"); pk=key(pool)
    d=np.fromfile(D+"/closm_uallf34_adv.bin",dtype=[("b","<u8"),("w","<f8")]); ck=key(d["b"]); w=d["w"]
    u,inv=np.unique(ck,return_inverse=True); m=np.bincount(inv,weights=w)
    mass=dict(zip(u.tolist(),m.tolist())); pm=np.array([mass.get(int(k),0.0) for k in pk]); tot=w.sum()
    print("closure boards", len(d), "mass", tot, "; pool arrangements", len(pool), "distinct", len(np.unique(pk)), "; closure mass on pool arrangements", pm.sum()/tot if False else sum(mass.get(int(k),0.0) for k in np.unique(pk))/tot)
    uk=np.unique(pk); um=np.array([mass.get(int(k),0.0) for k in uk]); o=np.argsort(um,kind="stable"); cs=np.cumsum(um[o])/tot
    for q in (1,5):
        drop=set(uk[o[cs<=q/100]].tolist()); keep=np.array([int(k) not in drop for k in pk])
        pool[keep].astype("<u8").tofile(D+f"/pool_drop{q}.bin")
        print(f"drop {q}%: {len(drop)} of {len(uk)} arrangements dropped (mass {cs[cs<=q/100][-1] if (cs<=q/100).any() else 0:.4%}), {keep.sum()} pool boards kept; zero-mass arrangements {int((um==0).sum())}")
else:
    q=sys.argv[2]; keys=np.fromfile(SQ+"/bracket/keys.u64",dtype="<u8")
    r=np.fromfile(D+f"/A_drop{q}.bin",dtype=[("b","<u8"),("v","<f8")])
    z=np.zeros(len(keys),dtype=[("b","<u8"),("v","<f8")]); z["b"]=keys; idx=np.searchsorted(keys,r["b"]); assert (keys[idx]==r["b"]).all(); z["v"][idx]=r["v"]; z.tofile(D+f"/A_drop{q}_zero.bin")
    A=np.concatenate([np.fromfile(O+"/"+f,dtype=[("b","<u8"),("v","<f8")]) for f in ["cut32512_plain9999_A.bin","cut32512_eps9999_A.bin","cut32512_epsfringe_A.bin"]])
    A=A[np.isin(A["b"],r["b"])]; A.tofile(D+f"/A_full_on_drop{q}.bin")
    print(f"drop {q}: {len(r)} of {len(keys)} boards still listed; zero-filled and subset files written")
