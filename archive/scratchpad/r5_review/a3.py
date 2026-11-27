# real-play traces against the 16-board 1-ply envelope: win rate from chain-9 arrival, and share of trace boards inside the envelope
import numpy as np, os, sys
P='/mnt/steamlibrary/g2048math/pools/'; S='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/'
F='/mnt/steamlibrary/g2048math/tb/tmp_env_c9_0.bin'
tr=np.fromfile(P+sys.argv[1],dtype='<u8')
def nibs(a): return ((a[:,None]>>(4*np.arange(16,dtype=np.uint64)))&np.uint64(15)).astype(np.uint8)
def pack(n): return (n.astype(np.uint64)<<(4*np.arange(16,dtype=np.uint64))).sum(axis=1,dtype=np.uint64)
idx=np.arange(16).reshape(4,4)
perms=[]
for k in range(4):
    r=np.rot90(idx,k); perms.append(r.reshape(-1)); perms.append(np.fliplr(r).reshape(-1))
def canon(a):
    n=nibs(a); return np.minimum.reduce([pack(n[:,p]) for p in perms])
POW=np.array([0]+[1<<e for e in range(1,16)],dtype=np.int64)
z=np.flatnonzero(tr==0); starts=np.concatenate([[0],z+1]); ends=np.concatenate([z,[len(tr)]])
games=[(s,e) for s,e in zip(starts,ends) if e>s]
N=nibs(tr); ts=POW[N].sum(axis=1)
big=(N>=9); nbig=big.sum(axis=1)
# chain 14..9 present exactly: six tiles >= 9, all distinct exponents 9..14
srt=np.sort(np.where(big,N,0),axis=1)[:,-6:]
chain9=(nbig==6)&(srt==np.array([9,10,11,12,13,14],dtype=np.uint8)).all(axis=1)
def wins(b):
    n=[(int(b)>>(4*i))&15 for i in range(16)]
    lines=[[4*r+c for c in range(4)] for r in range(4)]+[[4*r+c for r in range(4)] for c in range(4)]
    for l in lines:
        v=[n[i] for i in l if n[i]!=0]
        if any(v[i]==14 and v[i+1]==14 for i in range(len(v)-1)): return True
    return False
c16=set(canon(np.fromfile(S+'c9_16.bin',dtype='<u8')).tolist())
pool=np.fromfile(P+'f94_chain9.bin',dtype='<u8'); cpool=set(canon(pool).tolist())
C=canon(tr)
ginfo=[]  # (start index of arrival, end, win, in16, inpool)
for s,e in games:
    w=wins(tr[e-1]); k=np.flatnonzero(chain9[s:e])
    if len(k)==0: ginfo.append((None,e,w,False,False)); continue
    a=s+k[0]; ginfo.append((a,e,w,int(C[a]) in c16,int(C[a]) in cpool))
ng=len(ginfo); arr=[g for g in ginfo if g[0] is not None]
print(sys.argv[1],': games',ng,'wins',sum(g[2] for g in ginfo),'| games with a chain-9 arrival',len(arr),'of which won',sum(g[2] for g in arr),'= %.4f'%(sum(g[2] for g in arr)/len(arr)),'+- %.4f'%(np.sqrt(0.82*0.18/len(arr))))
a16=[g for g in arr if g[3]]; print('  arrival board among the 16 (up to symmetry): games',len(a16),'won',sum(g[2] for g in a16),'| arrival in the chain9 pool:',sum(g[4] for g in arr))
tsa=np.array([ts[g[0]] for g in arr]); print('  tile sum at arrival: min',tsa.min(),'median',np.median(tsa),'max',tsa.max())
# membership by layer
dt=np.dtype([('b','<u8'),('m','<f4')]); sz=os.path.getsize(F); off=0; f=open(F,'rb')
inenv=np.zeros(len(tr),dtype=bool); lay=(ts-32276)//2
order=np.argsort(lay,kind='stable'); lo=np.searchsorted(lay[order],np.arange(0,400)); 
n8=None
while off<sz:
    f.seek(off); h=np.frombuffer(f.read(8),dtype='<u4'); i,n=int(h[0]),int(h[1])
    a=np.frombuffer(f.read(12*n),dtype=dt); off+=8+12*n
    sel=order[lo[i]:lo[i+1]]
    if len(sel)==0 or n==0: continue
    keys=np.sort(a['b']); nn=nibs(tr[sel]); hit=np.zeros(len(sel),dtype=bool)
    for p in perms:
        q=pack(nn[:,p]); j=np.searchsorted(keys,q); j[j>=len(keys)]=len(keys)-1; hit|=(keys[j]==q)
    inenv[sel]=hit
for name,gs in [('games arriving on one of the 16 boards',[g for g in arr if g[3]]),('other games with a chain-9 arrival',[g for g in arr if not g[3]])]:
    print(' ',name,':',len(gs))
    for lo_,hi_ in [(32276,32340),(32340,32404),(32404,32512),(32512,32640),(32640,32768),(32768,33100)]:
        tot=0; hit=0; gin=0
        for g in gs:
            m=(ts[g[0]:g[1]]>=lo_)&(ts[g[0]:g[1]]<hi_); tot+=m.sum(); hit+=inenv[g[0]:g[1]][m].sum(); gin+=int(inenv[g[0]:g[1]][m].any())
        print('    tile sum %d-%d: boards %7d inside the envelope %7d = %.4f | games with at least one board inside: %d'%(lo_,hi_,tot,hit,hit/max(tot,1),gin))
    # first exit: number of moves a game stays inside from its arrival
    if name.startswith('games arr'):
        st=[]
        for g in gs:
            x=inenv[g[0]:g[1]]; k=np.flatnonzero(~x); st.append(int(k[0]) if len(k) else len(x))
        print('    moves inside the envelope before the first exit:',sorted(st))
