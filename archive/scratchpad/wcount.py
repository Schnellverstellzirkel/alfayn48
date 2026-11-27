import sys, numpy as np
SH=np.arange(16,dtype=np.uint64)*np.uint64(4); allu=[]; tot=0; games=0
for f in sys.argv[1:]:
    d=np.fromfile(f,dtype='<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]; games+=len(z)
    gid=np.repeat(np.arange(len(z)), z-st+1); pos=np.arange(len(d))-st[gid]
    ts=np.zeros(len(d),np.int64)
    for k in range(16): ck=((d>>SH[k])&np.uint64(15)).astype(np.int64); ts+=np.where(ck>0,np.left_shift(1,ck),0)
    m=(pos%2==0)&(d!=0)&(ts>=28672)&(ts<31744); w=d[m]; tot+=len(w); u=np.unique(w); allu.append(u)
    print(f.split('/')[-1], len(z),'games', len(w),'window boards', len(u),'distinct', flush=True)
U=np.unique(np.concatenate(allu)); print(f'all: {games} games, {tot} window boards, {len(U)} distinct, {tot/games:.0f} a game')
