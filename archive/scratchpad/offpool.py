import numpy as np
exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/ubgeo.py').read().split("S='")[0])
S='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad'
def enc(cs): return sum(int(v)<<(4*i) for i,v in enumerate(cs))
rng=np.random.default_rng(23); K=16; pool=[]; meta=open(S+'/offpool_meta.txt','w')
for bi,x in enumerate(l.split() for l in open(S+'/offalt.txt')):
    cs=cells(int(x[2],16)); xp=cells(int(x[3],16)); keeps=x[7]
    arms=[('P',xp)]+[(k,move(cs,'LRUD'.index(k))[0]) for k in keeps]
    U=rng.random((K,2))
    for name,aft in arms:
        e=[i for i in range(16) if aft[i]==0]
        for s in range(K):
            b=list(aft); b[e[int(U[s,0]*len(e))]]=2 if U[s,1]<0.1 else 1
            pool.append(enc(b)); meta.write(f'{bi} {name} {s} {int(x[6])} {x[2]} {enc(aft):016x}\n')
np.array(pool,dtype='<u8').tofile(S+'/offpool.bin'); print(len(pool),'games')
